//! Mac에서만 쓰는 기능: 작은 그림, 휴지통, 드라이브, Dock 아이콘

use block2::RcBlock;
use image::{RgbImage, RgbaImage};
use objc2::rc::Retained;
use objc2::{AnyThread, MainThreadMarker};
use objc2_app_kit::{NSApplication, NSImage};
use objc2_core_foundation::{CFURL, CGAffineTransform, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGBitmapContextCreate, CGColorSpace, CGContext, CGImage, CGImageAlphaInfo, CGPDFBox, CGPDFDocument, CGPDFPage, kCGColorSpaceSRGB};
use objc2_foundation::{NSData, NSError, NSFileManager, NSString, NSURL, NSUserDefaults};
use objc2_quick_look_thumbnailing::{QLThumbnailGenerationRequest, QLThumbnailGenerationRequestRepresentationTypes, QLThumbnailGenerator, QLThumbnailRepresentation};
use std::ffi::{CString, c_void};
use std::fs::{self, File, Metadata};
use std::io;
use std::os::macos::fs::MetadataExt;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;

const UF_HIDDEN: u32 = 0x8000;
const SF_DATALESS: u32 = 0x4000_0000;
const RENAME_EXCL: u32 = 4;
const MNT_LOCAL: u32 = 0x1000;
const NO_TRASH: isize = 3328; // NSFeatureUnsupportedError
const NO_FILE: isize = 4; // NSFileNoSuchFileError

pub const NAME: &str = "Mac";
pub const MANAGER: &str = "Finder";

pub fn enter() {}

pub fn hidden(m: &Metadata) -> bool {
    m.st_flags() & UF_HIDDEN != 0
}

/// iCloud Drive나 OneDrive에만 있고 이 Mac에는 내려받지 않은 파일
pub fn online_only(m: &Metadata) -> bool {
    m.st_flags() & SF_DATALESS != 0
}

/// 내려받지 않은 파일은 열기만 해도 받기 시작하므로, 내용을 읽기 전에 확인한다
fn local(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|m| !online_only(&m))
}

fn url(path: &Path) -> Option<Retained<NSURL>> {
    Some(NSURL::fileURLWithPath(&NSString::from_str(path.to_str()?)))
}

/// 흰 종이 위에 그려서 화소를 꺼낸다
fn paint(w: usize, h: usize, draw: impl FnOnce(&CGContext)) -> Option<RgbImage> {
    if w == 0 || h == 0 {
        return None;
    }
    let mut b = vec![255u8; w * h * 4];
    let space = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }))?;
    let c = unsafe { CGBitmapContextCreate(b.as_mut_ptr().cast::<c_void>(), w, h, 8, w * 4, Some(&space), CGImageAlphaInfo::NoneSkipLast.0) }?;
    draw(&c);
    CGContext::flush(Some(&c));
    drop(c);
    Some(image::DynamicImage::ImageRgba8(RgbaImage::from_raw(w as u32, h as u32, b)?).into_rgb8())
}

/// Finder와 같은 작은 그림. HEIC와 동영상도 된다
pub fn thumb(path: &Path, size: u32) -> Option<RgbImage> {
    if !local(path) {
        return None;
    }
    let (tx, rx) = mpsc::channel();
    let done = RcBlock::new(move |r: *mut QLThumbnailRepresentation, _: *mut NSError| {
        let img = unsafe { r.as_ref() }.and_then(|r| {
            let i = unsafe { r.CGImage() };
            let (w, h) = (CGImage::width(Some(&i)), CGImage::height(Some(&i)));
            paint(w, h, |c| CGContext::draw_image(Some(c), CGRect::new(CGPoint::ZERO, CGSize::new(w as f64, h as f64)), Some(&i)))
        });
        let _ = tx.send(img);
    });
    unsafe {
        let ask = QLThumbnailGenerationRequest::initWithFileAtURL_size_scale_representationTypes(QLThumbnailGenerationRequest::alloc(), &*url(path)?, CGSize::new(size as f64, size as f64), 1.0, QLThumbnailGenerationRequestRepresentationTypes::Thumbnail);
        QLThumbnailGenerator::sharedGenerator().generateBestRepresentationForRequest_completionHandler(&ask, &done);
    }
    rx.recv_timeout(Duration::from_secs(20)).ok().flatten()
}

fn pdf(path: &Path) -> Option<objc2_core_foundation::CFRetained<CGPDFDocument>> {
    if !local(path) {
        return None;
    }
    let url = CFURL::from_file_path(path)?;
    CGPDFDocument::with_url(Some(&url))
}

pub fn pages(path: &Path) -> Option<u32> {
    Some(CGPDFDocument::number_of_pages(Some(&*pdf(path)?)) as u32)
}

/// PDF의 한 쪽을 그린다. 쪽은 0부터 센다
pub fn page(path: &Path, n: u32, size: u32) -> Option<RgbImage> {
    let doc = pdf(path)?;
    let page = CGPDFDocument::page(Some(&doc), n as usize + 1)?;
    let s = CGPDFPage::box_rect(Some(&page), CGPDFBox::CropBox).size;
    let (w, h) = if CGPDFPage::rotation_angle(Some(&page)).rem_euclid(180) == 90 { (s.height, s.width) } else { (s.width, s.height) };
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    let k = size as f64 / w.max(h);
    paint((w * k).round().max(1.0) as usize, (h * k).round().max(1.0) as usize, |c| {
        // 쪽을 상자에 맞추는 변환은 키우지는 않으므로 먼저 확대한다
        CGContext::scale_ctm(Some(c), k, k);
        let fit: CGAffineTransform = CGPDFPage::drawing_transform(Some(&page), CGPDFBox::CropBox, CGRect::new(CGPoint::ZERO, CGSize::new(w, h)), 0, true);
        CGContext::concat_ctm(Some(c), fit);
        CGContext::draw_pdf_page(Some(c), Some(&page));
    })
}

/// 휴지통으로 보낸다. 휴지통이 없는 곳의 파일은 지우지 않고 "nobin"을 돌려준다
pub fn trash(path: &Path) -> Result<Option<PathBuf>, &'static str> {
    let mut to: Option<Retained<NSURL>> = None;
    let mut go = |p: &Path| Ok::<_, &'static str>(NSFileManager::defaultManager().trashItemAtURL_resultingItemURL_error(&*url(p).ok_or("busy")?, Some(&mut to)));
    let mut res = go(path)?;
    // FAT32에서는 자모를 합친 이름으로 먼저 연 파일을 휴지통이 찾지 못한다. 합친 이름에서 드라이브가 보여 주는 이름으로 바꿔 부르면 된다. 저장된 이름은 그대로다
    if res.as_ref().is_err_and(|e| e.code() == NO_FILE) && apart(path) && fs::symlink_metadata(path).is_ok() {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let (one, own) = (path.with_file_name(crate::scan::joined(&name)), path.with_file_name(crate::scan::split(&name)));
        if fs::rename(&one, &own).is_ok() {
            res = go(&own)?;
        }
    }
    match res {
        Ok(()) => Ok(to.and_then(|u| u.path()).map(|p| PathBuf::from(p.to_string()))),
        Err(e) if e.code() == NO_TRASH => Err("nobin"),
        Err(e) => {
            if cfg!(debug_assertions) {
                eprintln!("휴지통 {} {e:?}", path.display());
            }
            Err("busy")
        }
    }
}

fn bytes(p: &Path) -> io::Result<CString> {
    Ok(CString::new(p.as_os_str().as_bytes())?)
}

fn volume(p: &Path) -> Option<libc::statfs> {
    let c = bytes(p).ok()?;
    let mut s = std::mem::MaybeUninit::<libc::statfs>::zeroed();
    unsafe { (libc::statfs(c.as_ptr(), s.as_mut_ptr()) == 0).then(|| s.assume_init()) }
}

fn near(p: &Path) -> bool {
    volume(p).is_some_and(|v| v.f_flags & MNT_LOCAL != 0)
}

/// 한글 이름의 자모를 풀어서 보여 주는 드라이브인지. 여기에는 이름을 풀어서 만들어야, 나중에 읽은 이름과 같다
pub fn apart(p: &Path) -> bool {
    volume(p).is_some_and(|v| ["msdos", "exfat", "hfs"].contains(&unsafe { std::ffi::CStr::from_ptr(v.f_fstypename.as_ptr()) }.to_str().unwrap_or("")))
}

/// 이 파일이 있는 드라이브에 휴지통이 있는지. 네트워크 드라이브에는 없다
pub fn has_bin(p: &Path) -> bool {
    near(p)
}

/// 이름을 바꾸듯 옮긴다. 같은 이름이 있으면 덮어쓰지 않고 실패한다
pub fn rename_new(from: &Path, to: &Path) -> io::Result<()> {
    let (a, b) = (bytes(from)?, bytes(to)?);
    if unsafe { libc::renamex_np(a.as_ptr(), b.as_ptr(), RENAME_EXCL) } == 0 {
        return Ok(());
    }
    let e = io::Error::last_os_error();
    if e.raw_os_error() != Some(libc::ENOTSUP) {
        return Err(e);
    }
    // exFAT 같은 드라이브에서는 빈 파일로 자리를 먼저 잡고 그 위에 옮긴다
    File::create_new(to)?;
    fs::rename(from, to).inspect_err(|_| {
        let _ = fs::remove_file(to);
    })
}

/// 스크린샷을 저장하는 폴더를 따로 정했으면 그 폴더
pub fn screenshots() -> Option<PathBuf> {
    let set = NSUserDefaults::standardUserDefaults().persistentDomainForName(&NSString::from_str("com.apple.screencapture"))?;
    let p = set.objectForKey(&NSString::from_str("location"))?.downcast::<NSString>().ok()?.to_string();
    Some(match p.strip_prefix("~/") {
        Some(rest) => home()?.join(rest),
        None => PathBuf::from(p),
    })
}

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

fn inside(dir: &Path) -> Vec<(PathBuf, String)> {
    let Ok(l) = fs::read_dir(dir) else { return Vec::new() };
    l.flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(|e| (e.path(), crate::scan::joined(&e.file_name().to_string_lossy()))).filter(|(_, n)| !n.starts_with('.')).collect()
}

/// 연결한 드라이브. 시스템이 깔린 드라이브는 /Volumes 안에 링크로 있어서 빠진다
pub fn drives() -> Vec<(PathBuf, String)> {
    inside(Path::new("/Volumes")).into_iter().map(|(p, n)| if near(&p) { (p, n) } else { (p, format!("{n} (네트워크)")) }).collect()
}

/// 파일이 다른 기기와 맞춰지는 클라우드 폴더 안에 있으면 그 이름과 폴더
pub fn clouds() -> Vec<(&'static str, PathBuf)> {
    let Some(h) = home() else { return Vec::new() };
    let mut l = vec![("iCloud Drive", h.join("Library/Mobile Documents/com~apple~CloudDocs"))];
    for (p, n) in inside(&h.join("Library/CloudStorage")) {
        let name = [("OneDrive", "OneDrive"), ("GoogleDrive", "Google Drive"), ("Dropbox", "Dropbox"), ("Box", "Box")].into_iter().find(|(k, _)| n.starts_with(k)).map_or("클라우드 폴더", |k| k.1);
        l.push((name, p));
    }
    l
}

/// Mac에서는 사용자 폴더 안만 더 찾는다
pub fn fixed() -> Vec<PathBuf> {
    Vec::new()
}

pub fn steam() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").filter(|_| std::env::var_os("KEEPSKIP_HOME").is_none())?;
    Some(PathBuf::from(home).join("Library/Application Support/Steam"))
}

/// 이 컴퓨터가 쓰는 프로그램으로 연다
pub fn open(path: &Path) -> bool {
    Command::new("/usr/bin/open").arg("--").arg(path).status().is_ok_and(|s| s.success())
}

pub fn has_notes() -> bool {
    Path::new("/System/Applications/Notes.app").is_dir()
}

pub fn notes_open() -> bool {
    Command::new("/usr/bin/pgrep").args(["-x", "Notes"]).output().is_ok_and(|o| o.status.success())
}

/// 잠근 메모와 최근 삭제된 메모는 빼고, 메모 앱에 있는 글을 받는다. 붙은 그림과 파일은 받지 않는다
const NOTES: &str = r#"(() => {
  const app = Application('Notes'), gone = new Set();
  const trash = ['Recently Deleted', '최근 삭제된 항목', '最近削除した項目', '最近删除', '最近刪除', 'Zuletzt gelöscht', 'Eliminados', 'Supprimées récemment'];
  for (const f of app.folders()) if (trash.includes(f.name())) for (const id of f.notes.id()) gone.add(id);
  const all = app.notes, id = all.id(), name = all.name(), made = all.creationDate(), edit = all.modificationDate(), lock = all.passwordProtected();
  let text = null; try { text = all.plaintext(); } catch (e) {}
  const one = i => { try { return app.notes.byId(id[i]).plaintext(); } catch (e) { return ''; } };
  return JSON.stringify(id.map((k, i) => gone.has(k) || lock[i] ? null : [k, name[i] || '', +made[i], +edit[i], (text && text.length === id.length ? text[i] : one(i)) || '']).filter(Boolean));
})()"#;

/// 처음 부르면 macOS가 메모 앱을 써도 되는지 묻고, 답할 때까지 기다린다
pub fn apple_notes(stop: &AtomicBool) -> Result<String, &'static str> {
    let mut run = Command::new("/usr/bin/osascript").args(["-l", "JavaScript", "-e", NOTES]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|_| "off")?;
    // 메모가 많으면 받는 글도 길다. 끝나기를 기다리는 동안 따로 읽는다
    fn all(p: Option<impl io::Read + Send + 'static>) -> std::thread::JoinHandle<String> {
        std::thread::spawn(move || p.map(|mut p| io::read_to_string(&mut p).unwrap_or_default()).unwrap_or_default())
    }
    let (out, err) = (all(run.stdout.take()), all(run.stderr.take()));
    let ok = loop {
        if let Some(s) = run.try_wait().map_err(|_| "off")? {
            break s.success();
        }
        if stop.load(Ordering::Relaxed) {
            let _ = run.kill();
            let _ = run.wait();
            return Err("stop");
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    let (out, err) = (out.join().unwrap_or_default(), err.join().unwrap_or_default());
    if ok {
        return Ok(out);
    }
    eprintln!("Apple 메모를 읽지 못함: {err}");
    Err(if err.contains("-1743") { "auto" } else { "off" })
}

/// iCloud에 데스크탑과 문서 폴더를 맞추고 있는지
pub fn synced() -> Vec<(&'static str, PathBuf)> {
    let Some(h) = home() else { return Vec::new() };
    ["Desktop", "Documents"].iter().map(|d| h.join(d)).filter(|p| url(p).is_some_and(|u| NSFileManager::defaultManager().isUbiquitousItemAtURL(&u))).map(|p| ("iCloud Drive", p)).collect()
}

/// Dock에 보이는 아이콘. 주지 않으면 앱의 원래 아이콘으로 돌아간다. 화면 스레드에서 부른다
pub fn dock(png: Option<&[u8]>) {
    let Some(m) = MainThreadMarker::new() else { return };
    let img = png.and_then(|b| NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(b)));
    unsafe { NSApplication::sharedApplication(m).setApplicationIconImage(img.as_deref()) };
}

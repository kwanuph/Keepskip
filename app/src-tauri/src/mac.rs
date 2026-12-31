//! Mac only: thumbnails, the Trash, drives, the Dock icon

use block2::RcBlock;
use crate::pics::Miss;
use image::{RgbImage, RgbaImage};
use objc2::rc::Retained;
use objc2::{AnyThread, MainThreadMarker};
use objc2_app_kit::{NSApplication, NSImage};
use objc2_core_foundation::{CFBoolean, CFDictionary, CFNumber, CFString, CFType, CFURL, CGAffineTransform, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGBitmapContextCreate, CGColorSpace, CGContext, CGImage, CGImageAlphaInfo, CGPDFBox, CGPDFDocument, CGPDFPage, kCGColorSpaceSRGB};
use objc2_foundation::{NSData, NSError, NSFileManager, NSString, NSURL, NSUserDefaults};
use objc2_image_io::{CGImageSource, kCGImageSourceCreateThumbnailFromImageAlways, kCGImageSourceCreateThumbnailWithTransform, kCGImageSourceThumbnailMaxPixelSize};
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

pub fn enter() {}

pub fn hidden(m: &Metadata) -> bool {
    m.st_flags() & UF_HIDDEN != 0
}

/// A file that lives in iCloud Drive or OneDrive and hasn't been downloaded to this Mac
pub fn online_only(m: &Metadata) -> bool {
    m.st_flags() & SF_DATALESS != 0
}

/// Just opening such a file starts the download, so check before reading it
fn local(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|m| !online_only(&m))
}

fn url(path: &Path) -> Option<Retained<NSURL>> {
    Some(NSURL::fileURLWithPath(&NSString::from_str(path.to_str()?)))
}

/// Draws onto white and takes the pixels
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

fn copy(i: &CGImage) -> Option<RgbImage> {
    let (w, h) = (CGImage::width(Some(i)), CGImage::height(Some(i)));
    paint(w, h, |c| CGContext::draw_image(Some(c), CGRect::new(CGPoint::ZERO, CGSize::new(w as f64, h as f64)), Some(i)))
}

/// The same thumbnail Finder shows. Works for HEIC and video. If Finder's service doesn't answer, pictures are read directly.
pub fn thumb(path: &Path, size: u32) -> Result<RgbImage, Miss> {
    if !local(path) {
        return Err(Miss::Never);
    }
    finder(path, size).or_else(|| still(path, size)).ok_or(Miss::Never)
}

/// Reads a picture without Finder's service
pub fn still(path: &Path, size: u32) -> Option<RgbImage> {
    let src = unsafe { CGImageSource::with_url(&*CFURL::from_file_path(path)?, None) }?;
    let (yes, max) = (CFBoolean::new(true), CFNumber::new_i32(size as i32));
    let keys: [&CFString; 3] = unsafe { [kCGImageSourceCreateThumbnailFromImageAlways, kCGImageSourceCreateThumbnailWithTransform, kCGImageSourceThumbnailMaxPixelSize] };
    let with: [&CFType; 3] = [yes, yes, &max];
    let ask = CFDictionary::from_slices(&keys, &with);
    copy(&*unsafe { src.thumbnail_at_index(src.primary_image_index(), Some(ask.as_opaque())) }?)
}

fn finder(path: &Path, size: u32) -> Option<RgbImage> {
    let (tx, rx) = mpsc::channel();
    let done = RcBlock::new(move |r: *mut QLThumbnailRepresentation, _: *mut NSError| {
        let _ = tx.send(unsafe { r.as_ref() }.and_then(|r| {
            let i = unsafe { r.CGImage() };
            copy(&i)
        }));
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

/// Draws one page of a PDF. Pages count from 0.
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
        // The fit-to-box transform never enlarges, so scale up first
        CGContext::scale_ctm(Some(c), k, k);
        let fit: CGAffineTransform = CGPDFPage::drawing_transform(Some(&page), CGPDFBox::CropBox, CGRect::new(CGPoint::ZERO, CGSize::new(w, h)), 0, true);
        CGContext::concat_ctm(Some(c), fit);
        CGContext::draw_pdf_page(Some(c), Some(&page));
    })
}

/// Moves to the Trash. Where there's no Trash the file is left alone and "nobin" is returned.
pub fn trash(path: &Path) -> Result<Option<PathBuf>, &'static str> {
    let mut to: Option<Retained<NSURL>> = None;
    let mut go = |p: &Path| Ok::<_, &'static str>(NSFileManager::defaultManager().trashItemAtURL_resultingItemURL_error(&*url(p).ok_or("busy")?, Some(&mut to)));
    let mut res = go(path)?;
    // On FAT32, the Trash can't find a file that was first opened under its composed name. Renaming from the composed form to the one the drive reports fixes that; the name on disk doesn't change.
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
                eprintln!("Trash {} {e:?}", path.display());
            }
            Err("busy")
        }
    }
}

pub fn trash_all(paths: &[&Path]) -> Vec<Result<Option<PathBuf>, &'static str>> {
    paths.iter().map(|p| trash(p)).collect()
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

/// Whether the drive reports Hangul names in decomposed form. Files have to be created that way there so they match when read back.
pub fn apart(p: &Path) -> bool {
    volume(p).is_some_and(|v| ["msdos", "exfat", "hfs"].contains(&unsafe { std::ffi::CStr::from_ptr(v.f_fstypename.as_ptr()) }.to_str().unwrap_or("")))
}

/// Whether the drive holding this file has a Trash. Network drives don't.
pub fn has_bin(p: &Path) -> bool {
    near(p)
}

/// Moves by renaming. Fails instead of overwriting.
pub fn rename_new(from: &Path, to: &Path) -> io::Result<()> {
    let (a, b) = (bytes(from)?, bytes(to)?);
    if unsafe { libc::renamex_np(a.as_ptr(), b.as_ptr(), RENAME_EXCL) } == 0 {
        return Ok(());
    }
    let e = io::Error::last_os_error();
    if e.raw_os_error() != Some(libc::ENOTSUP) {
        return Err(e);
    }
    // On drives like exFAT, claim the name with an empty file and move onto it
    File::create_new(to)?;
    fs::rename(from, to).inspect_err(|_| {
        let _ = fs::remove_file(to);
    })
}

/// The folder screenshots are saved to, if it was changed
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

/// Connected drives. The system drive is only a link inside /Volumes, so it's left out.
pub fn drives() -> Vec<(PathBuf, String)> {
    inside(Path::new("/Volumes")).into_iter().map(|(p, n)| if near(&p) { (p, n) } else { (p, format!("{n} (Network)")) }).collect()
}

/// If the file is in a cloud folder that syncs with other devices, that folder and its name
pub fn clouds() -> Vec<(&'static str, PathBuf)> {
    let Some(h) = home() else { return Vec::new() };
    let mut l = vec![("iCloud Drive", h.join("Library/Mobile Documents/com~apple~CloudDocs"))];
    for (p, n) in inside(&h.join("Library/CloudStorage")) {
        let name = [("OneDrive", "OneDrive"), ("GoogleDrive", "Google Drive"), ("Dropbox", "Dropbox"), ("Box", "Box")].into_iter().find(|(k, _)| n.starts_with(k)).map_or("Cloud folders", |k| k.1);
        l.push((name, p));
    }
    l
}

/// On a Mac, only the home folder is searched
pub fn fixed() -> Vec<PathBuf> {
    Vec::new()
}

pub fn steam() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").filter(|_| std::env::var_os("KEEPSKIP_HOME").is_none())?;
    Some(PathBuf::from(home).join("Library/Application Support/Steam"))
}

/// Opens in the computer's default program
pub fn open(path: &Path) -> bool {
    Command::new("/usr/bin/open").arg("--").arg(path).status().is_ok_and(|s| s.success())
}

/// Shows the file in Finder
pub fn reveal(path: &Path) -> bool {
    Command::new("/usr/bin/open").arg("-R").arg("--").arg(path).status().is_ok_and(|s| s.success())
}

/// Whether a file exists at this path
#[cfg(test)]
pub fn found(path: &Path) -> bool {
    path.exists()
}

pub fn has_notes() -> bool {
    Path::new("/System/Applications/Notes.app").is_dir()
}

pub fn notes_open() -> bool {
    Command::new("/usr/bin/pgrep").args(["-x", "Notes"]).output().is_ok_and(|o| o.status.success())
}

/// Gets the text of every note except locked and recently deleted ones. Attachments are left out.
const NOTES: &str = r#"(() => {
  const app = Application('Notes'), gone = new Set();
  const trash = ['Recently Deleted', '최근 삭제된 항목', '最近削除した項目', '最近删除', '最近刪除', 'Zuletzt gelöscht', 'Eliminados', 'Supprimées récemment'];
  for (const f of app.folders()) if (trash.includes(f.name())) for (const id of f.notes.id()) gone.add(id);
  const all = app.notes, id = all.id(), name = all.name(), made = all.creationDate(), edit = all.modificationDate(), lock = all.passwordProtected();
  let text = null; try { text = all.plaintext(); } catch (e) {}
  const one = i => { try { return app.notes.byId(id[i]).plaintext(); } catch (e) { return ''; } };
  return JSON.stringify(id.map((k, i) => gone.has(k) || lock[i] ? null : [k, name[i] || '', +made[i], +edit[i], (text && text.length === id.length ? text[i] : one(i)) || '']).filter(Boolean));
})()"#;

/// The first time, macOS asks for permission to use Notes and this waits for the answer
pub fn apple_notes(stop: &AtomicBool) -> Result<String, &'static str> {
    let mut run = Command::new("/usr/bin/osascript").args(["-l", "JavaScript", "-e", NOTES]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|_| "off")?;
    // With many notes the reply is long, so read it while waiting for the script to finish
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
    eprintln!("Could not read Apple Notes: {err}");
    Err(if err.contains("-1743") { "auto" } else { "off" })
}

/// Whether Desktop and Documents sync to iCloud
pub fn synced() -> Vec<(&'static str, PathBuf)> {
    let Some(h) = home() else { return Vec::new() };
    ["Desktop", "Documents"].iter().map(|d| h.join(d)).filter(|p| url(p).is_some_and(|u| NSFileManager::defaultManager().isUbiquitousItemAtURL(&u))).map(|p| ("iCloud Drive", p)).collect()
}

/// The Dock icon. Pass none to go back to the original. Call on the main thread.
pub fn dock(png: Option<&[u8]>) {
    let Some(m) = MainThreadMarker::new() else { return };
    let img = png.and_then(|b| NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(b)));
    unsafe { NSApplication::sharedApplication(m).setApplicationIconImage(img.as_deref()) };
}

/// The page already gets the preferred languages from macOS
pub fn languages() -> Vec<String> {
    Vec::new()
}

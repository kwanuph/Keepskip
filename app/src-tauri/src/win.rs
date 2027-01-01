//! Windows only: thumbnails, the Recycle Bin, drives

use crate::files::Fate;
use crate::pics::Miss;
use image::RgbImage;
use std::fs::Metadata;
use std::io;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use windows::Data::Pdf::{PdfDocument, PdfPageRenderOptions};
use windows::Storage::StorageFile;
use windows::Storage::Streams::{DataReader, InMemoryRandomAccessStream};
use windows::Win32::Foundation::{E_ABORT, GENERIC_READ, HWND, LPARAM, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::{CreateIconFromResourceEx, DestroyIcon, HICON, ICON_BIG, ICON_SMALL, LR_DEFAULTCOLOR, SW_SHOWNORMAL, SendMessageW, WM_SETICON};
use windows::core::{HRESULT, Interface, HSTRING, PCWSTR, Ref, Result as Win, implement, w};

const DRIVE_REMOVABLE: u32 = 2;
const DRIVE_FIXED: u32 = 3;
const DRIVE_REMOTE: u32 = 4;

pub const NAME: &str = "Windows PC";

/// Threads that use thumbnails or the Recycle Bin call this first
pub fn enter() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
    }
}

pub fn hidden(m: &Metadata) -> bool {
    m.file_attributes() & (FILE_ATTRIBUTE_HIDDEN.0 | FILE_ATTRIBUTE_SYSTEM.0) != 0
}

/// A file that lives in OneDrive or iCloud and hasn't been downloaded to this PC
pub fn online_only(m: &Metadata) -> bool {
    m.file_attributes() & (FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS.0 | FILE_ATTRIBUTE_RECALL_ON_OPEN.0 | FILE_ATTRIBUTE_OFFLINE.0) != 0
}

/// The cloud provider is still fetching the thumbnail. It's there if we ask again shortly.
const PENDING: [HRESULT; 2] = [HRESULT(0x8004B205_u32 as i32), HRESULT(0x8000000A_u32 as i32)]; // WTS_E_EXTRACTIONPENDING, E_PENDING

/// The thumbnail Windows makes. Works for HEIC and video, and doesn't download the originals of cloud-only files.
pub fn thumb(path: &Path, size: u32) -> Result<RgbImage, Miss> {
    unsafe {
        let item: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(path), None).map_err(|_| Miss::Never)?;
        let bmp = item.GetImage(SIZE { cx: size as i32, cy: size as i32 }, SIIGBF_THUMBNAILONLY).map_err(|e| if PENDING.contains(&e.code()) { Miss::Later } else { Miss::Never })?;
        let img = pixels(bmp);
        let _ = DeleteObject(bmp.into());
        img.ok_or(Miss::Never)
    }
}

/// A JPEG that's made smaller while it's read, which is several times faster than reading all of it first. Not turned upright yet.
pub fn shrink(path: &Path, size: u32) -> Option<RgbImage> {
    unsafe {
        let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        let frame = wic.CreateDecoderFromFilename(&HSTRING::from(path), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand).ok()?.GetFrame(0).ok()?;
        if ![GUID_WICPixelFormat24bppBGR, GUID_WICPixelFormat8bppGray].contains(&frame.GetPixelFormat().ok()?) {
            return None;
        }
        let (mut w, mut h) = (0, 0);
        frame.GetSize(&mut w, &mut h).ok()?;
        let k = (size as f64 / w.max(h).max(1) as f64).min(1.);
        let [w, h] = [w, h].map(|v| ((v as f64 * k).round() as u32).max(1));
        let small = wic.CreateBitmapScaler().ok()?;
        small.Initialize(&frame, w, h, WICBitmapInterpolationModeFant).ok()?;
        let out = wic.CreateFormatConverter().ok()?;
        out.Initialize(&small, &GUID_WICPixelFormat24bppRGB, WICBitmapDitherTypeNone, None, 0., WICBitmapPaletteTypeCustom).ok()?;
        let mut px = vec![0u8; (w * h * 3) as usize];
        out.CopyPixels(std::ptr::null(), w * 3, &mut px).ok()?;
        RgbImage::from_raw(w, h, px)
    }
}

unsafe fn pixels(bmp: HBITMAP) -> Option<RgbImage> {
    unsafe {
        let mut b = BITMAP::default();
        if GetObjectW(bmp.into(), size_of::<BITMAP>() as i32, Some(&mut b as *mut _ as *mut _)) == 0 {
            return None;
        }
        let (w, h) = (b.bmWidth, b.bmHeight.abs());
        let mut info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut px = vec![0u8; (w * h * 4) as usize];
        let dc = GetDC(None);
        let n = GetDIBits(dc, bmp, 0, h as u32, Some(px.as_mut_ptr() as *mut _), &mut info, DIB_RGB_COLORS);
        ReleaseDC(None, dc);
        if n == 0 {
            return None;
        }
        // Fill transparent areas with white. The values are already premultiplied.
        let clear = b.bmBitsPixel == 32 && px.chunks_exact(4).any(|p| p[3] != 0);
        let mut out = Vec::with_capacity((w * h * 3) as usize);
        for p in px.chunks_exact(4) {
            let add = if clear { 255 - p[3] } else { 0 };
            out.extend([p[2].saturating_add(add), p[1].saturating_add(add), p[0].saturating_add(add)]);
        }
        RgbImage::from_raw(w as u32, h as u32, out)
    }
}

fn pdf(path: &Path) -> Win<PdfDocument> {
    let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(path))?.join()?;
    PdfDocument::LoadFromFileAsync(&file)?.join()
}

pub fn pages(path: &Path) -> Option<u32> {
    pdf(path).ok()?.PageCount().ok()
}

/// Draws one page of a PDF. Pages count from 0.
pub fn page(path: &Path, n: u32, size: u32) -> Option<RgbImage> {
    let draw = || -> Win<Vec<u8>> {
        let page = pdf(path)?.GetPage(n)?;
        let (s, o) = (page.Size()?, PdfPageRenderOptions::new()?);
        if s.Width > s.Height { o.SetDestinationWidth(size)? } else { o.SetDestinationHeight(size)? }
        let to = InMemoryRandomAccessStream::new()?;
        page.RenderWithOptionsToStreamAsync(&to, &o)?.join()?;
        let len = to.Size()? as u32;
        let from = DataReader::CreateDataReader(&to.GetInputStreamAt(0)?)?;
        from.LoadAsync(len)?.join()?;
        let mut b = vec![0u8; len as usize];
        from.ReadBytes(&mut b)?;
        Ok(b)
    };
    image::load_from_memory(&draw().ok()?).ok().map(|i| i.into_rgb8())
}

/// Checks right before deleting that the file really goes to the Recycle Bin, and stops if it doesn't
#[implement(IFileOperationProgressSink)]
struct Watch {
    tell: Sender<(usize, Fate)>,
    quit: Arc<AtomicBool>,
    /// The files, in the form Explorer answers with
    names: Vec<String>,
}

impl Watch {
    fn say(&self, p: String, r: Fate) {
        let p = long(Path::new(&p)).to_lowercase();
        if let Some(i) = self.names.iter().position(|n| *n == p) {
            let _ = self.tell.send((i, r));
        }
    }
}

fn full(item: &Ref<IShellItem>) -> Option<String> {
    let item = item.as_ref()?;
    unsafe {
        let p = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const _));
        s
    }
}

#[allow(non_snake_case)]
impl IFileOperationProgressSink_Impl for Watch_Impl {
    fn StartOperations(&self) -> Win<()> { Ok(()) }
    fn FinishOperations(&self, _: HRESULT) -> Win<()> { Ok(()) }
    fn PreRenameItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR) -> Win<()> { Ok(()) }
    fn PostRenameItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR, _: HRESULT, _: Ref<IShellItem>) -> Win<()> { Ok(()) }
    fn PreMoveItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR) -> Win<()> { Ok(()) }
    fn PostMoveItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR, _: HRESULT, _: Ref<IShellItem>) -> Win<()> { Ok(()) }
    fn PreCopyItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR) -> Win<()> { Ok(()) }
    fn PostCopyItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR, _: HRESULT, _: Ref<IShellItem>) -> Win<()> { Ok(()) }
    fn PreDeleteItem(&self, flags: u32, item: Ref<IShellItem>) -> Win<()> {
        if self.quit.load(Ordering::Relaxed) {
            return Err(E_ABORT.into());
        }
        if flags & TSF_DELETE_RECYCLE_IF_POSSIBLE.0 as u32 != 0 {
            return Ok(());
        }
        if let Some(p) = full(&item) {
            self.say(p, Err("nobin"));
        }
        Err(E_ABORT.into())
    }
    fn PostDeleteItem(&self, _: u32, item: Ref<IShellItem>, hr: HRESULT, to: Ref<IShellItem>) -> Win<()> {
        if let Some(p) = full(&item) {
            self.say(p, if hr.is_ok() { Ok(full(&to).map(PathBuf::from)) } else { Err("busy") });
        }
        Ok(())
    }
    fn PreNewItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR) -> Win<()> { Ok(()) }
    fn PostNewItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR, _: &PCWSTR, _: u32, _: HRESULT, _: Ref<IShellItem>) -> Win<()> { Ok(()) }
    fn UpdateProgress(&self, _: u32, _: u32) -> Win<()> { Ok(()) }
    fn ResetTimer(&self) -> Win<()> { Ok(()) }
    fn PauseTimer(&self) -> Win<()> { Ok(()) }
    fn ResumeTimer(&self) -> Win<()> { Ok(()) }
}

unsafe fn operation() -> Win<IFileOperation> {
    unsafe {
        let op: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;
        op.SetOperationFlags(FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI | FOFX_EARLYFAILURE | FOFX_RECYCLEONDELETE)?;
        Ok(op)
    }
}

/// Moves files to the Recycle Bin at once, which takes about a third of the time. A file that wouldn't go there is left alone and "nobin" is said. Runs on a thread of its own (see `files::aside`).
pub fn trash(paths: &[PathBuf], tell: &Sender<(usize, Fate)>, quit: &Arc<AtomicBool>) {
    enter();
    let names = paths.iter().map(|p| long(p).to_lowercase()).collect(); // While they're still there
    let watch: IFileOperationProgressSink = Watch { tell: tell.clone(), quit: quit.clone(), names }.into();
    let run = || -> Win<()> {
        unsafe {
            let op = operation()?;
            for p in paths {
                op.DeleteItem(&SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(&**p), None)?, &watch)?;
            }
            op.PerformOperations()
        }
    };
    let _ = run();
    drop(watch);
    unsafe { CoUninitialize() };
}

fn wide(p: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    p.as_os_str().encode_wide().chain([0]).collect()
}

/// The path with short names like RUNNER~1 written out. Explorer always answers with the full names.
fn long(p: &Path) -> String {
    let mut b = vec![0u16; 1024];
    let n = unsafe { GetLongPathNameW(PCWSTR(wide(p).as_ptr()), Some(&mut b)) } as usize;
    if n == 0 || n > b.len() { p.to_string_lossy().into() } else { String::from_utf16_lossy(&b[..n]) }
}

fn volume(p: &Path) -> Option<Vec<u16>> {
    let mut b = vec![0u16; 600];
    unsafe { GetVolumePathNameW(PCWSTR(wide(p).as_ptr()), &mut b).ok()? };
    Some(b)
}

/// Whether the drive holding this file has a Recycle Bin. USB sticks and network drives don't.
pub fn has_bin(p: &Path) -> bool {
    volume(p).is_some_and(|v| unsafe { GetDriveTypeW(PCWSTR(v.as_ptr())) } == DRIVE_FIXED)
}

/// Whether the drive reports Hangul names in decomposed form. Never on Windows.
pub fn apart(_: &Path) -> bool {
    false
}

/// Moves by renaming. Fails instead of overwriting.
pub fn rename_new(from: &Path, to: &Path) -> io::Result<()> {
    unsafe { MoveFileExW(PCWSTR(wide(from).as_ptr()), PCWSTR(wide(to).as_ptr()), MOVEFILE_WRITE_THROUGH) }.map_err(|e| io::Error::from_raw_os_error(e.code().0 & 0xffff))
}

pub fn screenshots() -> Option<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(&FOLDERID_Screenshots, KF_FLAG_DEFAULT, None).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const _));
        s.map(PathBuf::from)
    }
}

/// Drives on this PC. Network and USB drives are chosen separately in the source list.
pub fn fixed() -> Vec<PathBuf> {
    let set = unsafe { GetLogicalDrives() };
    (0..26u8).filter(|i| set >> i & 1 == 1).map(|i| format!("{}:\\", (b'A' + i) as char)).filter(|r| unsafe { GetDriveTypeW(&HSTRING::from(r)) } == DRIVE_FIXED).map(PathBuf::from).collect()
}

/// Steam keeps screenshots in its own folder
pub fn steam() -> Option<PathBuf> {
    if std::env::var_os("KEEPSKIP_HOME").is_some() {
        return None;
    }
    Some(PathBuf::from(std::env::var_os("ProgramFiles(x86)")?).join("Steam"))
}

/// Opens in the computer's default program
pub fn open(path: &Path) -> bool {
    enter();
    let p = HSTRING::from(path);
    unsafe { ShellExecuteW(None, w!("open"), &p, None, None, SW_SHOWNORMAL) }.0 as isize > 32
}

/// Shows the file in File Explorer
pub fn reveal(path: &Path) -> bool {
    enter();
    let Some(at) = pidl(path) else { return false };
    unsafe {
        let ok = SHOpenFolderAndSelectItems(at, None, 0).is_ok();
        ILFree(Some(at));
        ok
    }
}

fn png(i: &image::DynamicImage, size: u32) -> Option<Vec<u8>> {
    let mut b = io::Cursor::new(Vec::new());
    i.resize_exact(size, size, image::imageops::FilterType::Lanczos3).write_to(&mut b, image::ImageFormat::Png).ok()?;
    Some(b.into_inner())
}

/// Puts a logo on the window. The title bar and Alt+Tab use the small icon and the taskbar the big one, and tao only sets the small one.
pub fn dress(win: isize, logo: &[u8], scale: f64) {
    static OLD: Mutex<[isize; 2]> = Mutex::new([0; 2]);
    let Ok(i) = image::load_from_memory(logo) else { return };
    let mut old = OLD.lock().unwrap();
    for (n, (kind, size)) in [(ICON_SMALL, 16.), (ICON_BIG, 32.)].into_iter().enumerate() {
        let size = (size * scale).round() as u32;
        let Some(b) = png(&i, size) else { continue };
        unsafe {
            let Ok(icon) = CreateIconFromResourceEx(&b, true, 0x0003_0000, size as i32, size as i32, LR_DEFAULTCOLOR) else { continue };
            SendMessageW(HWND(win as _), WM_SETICON, Some(WPARAM(kind as usize)), Some(LPARAM(icon.0 as isize)));
            let was = std::mem::replace(&mut old[n], icon.0 as isize);
            if was != 0 {
                let _ = DestroyIcon(HICON(was as _));
            }
        }
    }
}

/// An .ico file with the logo in the sizes Windows asks for
fn ico(logo: &[u8]) -> Option<Vec<u8>> {
    let i = image::load_from_memory(logo).ok()?;
    let all: Vec<(u32, Vec<u8>)> = [16, 20, 24, 32, 40, 48, 64, 256].into_iter().filter_map(|s| Some((s, png(&i, s)?))).collect();
    let mut b = vec![0, 0, 1, 0, all.len() as u8, 0];
    let mut at = 6 + 16 * all.len();
    for (s, p) in &all {
        b.extend([*s as u8, *s as u8, 0, 0, 1, 0, 32, 0]); // 256 is written as 0
        b.extend((p.len() as u32).to_le_bytes());
        b.extend((at as u32).to_le_bytes());
        at += p.len();
    }
    all.iter().for_each(|(_, p)| b.extend(p));
    Some(b)
}

/// Gives the app's own shortcuts on the desktop, in the Start menu and on the taskbar the chosen logo, or the program's own again if `logo` is none
pub fn relabel(file: &Path, logo: Option<&[u8]>) {
    enter();
    let Ok(exe) = std::env::current_exe() else { return };
    if let Some(l) = logo && !ico(l).is_some_and(|b| std::fs::write(file, b).is_ok()) {
        return;
    }
    let known = |id: &windows::core::GUID| unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const _));
        s.map(PathBuf::from)
    };
    let dirs = [known(&FOLDERID_Desktop), known(&FOLDERID_Programs), known(&FOLDERID_UserPinned).map(|d| d.join("TaskBar")), known(&FOLDERID_UserPinned).map(|d| d.join("StartMenu"))];
    for link in dirs.iter().flatten().filter_map(|d| std::fs::read_dir(d).ok()).flatten().flatten().map(|e| e.path()) {
        if link.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk")) {
            let _ = retouch(&link, &exe, logo.map(|_| file));
        }
    }
}

/// Changes the icon of a shortcut to `exe`. Shortcuts to anything else are left alone.
fn retouch(link: &Path, exe: &Path, icon: Option<&Path>) -> Win<bool> {
    let name = HSTRING::from(link);
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_ALL)?;
        let f: IPersistFile = l.cast()?;
        f.Load(&name, STGM_READWRITE)?;
        let mut b = [0u16; 1024];
        l.GetPath(&mut b, std::ptr::null_mut(), 0)?;
        let to = String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(0)]);
        if long(Path::new(&to)).to_lowercase() != long(exe).to_lowercase() {
            return Ok(false);
        }
        l.SetIconLocation(&HSTRING::from(icon.unwrap_or(exe)), 0)?;
        f.Save(&name, true)?;
        SHChangeNotify(SHCNE_UPDATEITEM, SHCNF_PATHW, Some(name.as_ptr() as *const _), None);
    }
    Ok(true)
}

fn pidl(path: &Path) -> Option<*mut Common::ITEMIDLIST> {
    let p = unsafe { ILCreateFromPathW(&HSTRING::from(path)) };
    (!p.is_null()).then_some(p)
}

/// Whether Explorer recognizes this path
#[cfg(test)]
pub fn found(path: &Path) -> bool {
    enter();
    pidl(path).inspect(|p| unsafe { ILFree(Some(*p)) }).is_some()
}

/// Apple Notes only exists on a Mac
pub fn has_notes() -> bool {
    false
}

pub fn notes_open() -> bool {
    false
}

pub fn apple_notes(_: &std::sync::atomic::AtomicBool) -> Result<String, &'static str> {
    Err("off")
}

/// Every drive except the system one
pub fn drives() -> Vec<(PathBuf, String)> {
    let home = std::env::var("SystemDrive").unwrap_or("C:".into()).to_uppercase();
    let set = unsafe { GetLogicalDrives() };
    (0..26u8).filter(|i| set >> i & 1 == 1).filter_map(|i| {
        let letter = format!("{}:", (b'A' + i) as char);
        let root = HSTRING::from(format!("{letter}\\"));
        let kind = unsafe { GetDriveTypeW(&root) };
        if letter == home || ![DRIVE_FIXED, DRIVE_REMOVABLE, DRIVE_REMOTE].contains(&kind) {
            return None;
        }
        let mut name = [0u16; 261];
        unsafe { GetVolumeInformationW(&root, Some(&mut name), None, None, None, None).ok()? };
        let name = String::from_utf16_lossy(&name[..name.iter().position(|c| *c == 0).unwrap_or(0)]);
        let what = if kind == DRIVE_FIXED { "Drive" } else if kind == DRIVE_REMOTE { "Network drive" } else { "USB drive" };
        Some((PathBuf::from(format!("{letter}\\")), format!("{} ({letter})", if name.is_empty() { what } else { &name })))
    }).collect()
}

/// If the file is in a cloud folder that syncs with other devices, that folder and its name
pub fn clouds() -> Vec<(&'static str, PathBuf)> {
    let mut l: Vec<(&str, PathBuf)> = ["OneDriveConsumer", "OneDriveCommercial", "OneDrive"].iter().filter_map(|k| std::env::var_os(k)).map(|p| ("OneDrive", PathBuf::from(p))).collect();
    if let Some(h) = std::env::var_os("USERPROFILE").map(PathBuf::from) {
        l.extend([("iCloud Drive", h.join("iCloudDrive")), ("iCloud Photos", h.join("Pictures").join("iCloud Photos")), ("iCloud Photos", h.join("iCloudPhotos")), ("Dropbox", h.join("Dropbox"))]);
    }
    l
}

/// On Windows, every synced folder is inside one of `clouds`
pub fn synced() -> Vec<(&'static str, PathBuf)> {
    Vec::new()
}

/// The preferred languages from Windows Settings. The page only knows the display language, which can be different.
pub fn languages() -> Vec<String> {
    windows::System::UserProfile::GlobalizationPreferences::Languages().map(|l| l.into_iter().map(|s| s.to_string()).collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logo_on_shortcuts() {
        enter();
        let dir = std::env::temp_dir().join(format!("keepskip-link-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (exe, other, link, felt) = (dir.join("app.exe"), dir.join("other.exe"), dir.join("app.lnk"), dir.join("felt.ico"));
        std::fs::write(&exe, "x").unwrap();
        std::fs::write(&other, "x").unwrap();
        std::fs::write(&felt, ico(include_bytes!("../icons/felt.png")).unwrap()).unwrap();
        let icon = || unsafe {
            let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_ALL).unwrap();
            l.cast::<IPersistFile>().unwrap().Load(&HSTRING::from(link.as_path()), STGM_READ).unwrap();
            let (mut b, mut n) = ([0u16; 600], 0);
            l.GetIconLocation(&mut b, &mut n).unwrap();
            PathBuf::from(String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap()]))
        };
        unsafe {
            let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_ALL).unwrap();
            l.SetPath(&HSTRING::from(exe.as_path())).unwrap();
            l.cast::<IPersistFile>().unwrap().Save(&HSTRING::from(link.as_path()), true).unwrap();
        }
        assert!(!retouch(&link, &other, Some(&felt)).unwrap());
        assert!(retouch(&link, &exe, Some(&felt)).unwrap());
        assert_eq!(icon().file_name(), felt.file_name());
        assert!(retouch(&link, &exe, None).unwrap());
        assert_eq!(icon().file_name(), exe.file_name());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

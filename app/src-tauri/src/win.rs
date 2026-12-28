//! Windows only: thumbnails, the Recycle Bin, drives

use crate::pics::Miss;
use image::RgbImage;
use std::cell::RefCell;
use std::fs::Metadata;
use std::io;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use windows::Data::Pdf::{PdfDocument, PdfPageRenderOptions};
use windows::Storage::StorageFile;
use windows::Storage::Streams::{DataReader, InMemoryRandomAccessStream};
use windows::Win32::Foundation::{E_ABORT, SIZE};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HRESULT, HSTRING, PCWSTR, Ref, Result as Win, implement, w};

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

type Log = Rc<RefCell<Vec<(String, Result<Option<PathBuf>, &'static str>)>>>;

/// Checks right before deleting that the file really goes to the Recycle Bin, and stops if it doesn't
#[implement(IFileOperationProgressSink)]
struct Watch {
    log: Log,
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
        if flags & TSF_DELETE_RECYCLE_IF_POSSIBLE.0 as u32 != 0 {
            return Ok(());
        }
        if let Some(p) = full(&item) {
            self.log.borrow_mut().push((p, Err("nobin")));
        }
        Err(E_ABORT.into())
    }
    fn PostDeleteItem(&self, _: u32, item: Ref<IShellItem>, hr: HRESULT, to: Ref<IShellItem>) -> Win<()> {
        if let Some(p) = full(&item) {
            self.log.borrow_mut().push((p, if hr.is_ok() { Ok(full(&to).map(PathBuf::from)) } else { Err("busy") }));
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

/// Moves to the Recycle Bin. A file that wouldn't go there is left alone and "nobin" is returned.
pub fn trash(path: &Path) -> Result<Option<PathBuf>, &'static str> {
    let log: Log = Default::default();
    let run = || -> Win<()> {
        unsafe {
            let op: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;
            op.SetOperationFlags(FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI | FOFX_EARLYFAILURE | FOFX_RECYCLEONDELETE)?;
            let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(path), None)?;
            let watch: IFileOperationProgressSink = Watch { log: log.clone() }.into();
            op.DeleteItem(&item, &watch)?;
            op.PerformOperations()
        }
    };
    let done = run();
    let told = log.borrow_mut().pop().map(|(_, r)| r);
    match told {
        Some(r) => r,
        None if done.is_ok() && !path.exists() => Ok(None),
        None => Err("busy"),
    }
}

fn wide(p: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    p.as_os_str().encode_wide().chain([0]).collect()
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

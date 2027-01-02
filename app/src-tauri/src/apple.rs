//! Mac and iPhone: reading pictures and PDFs, and moving files

use image::{RgbImage, RgbaImage};
use objc2::rc::Retained;
use objc2_core_foundation::{CFBoolean, CFDictionary, CFNumber, CFString, CFType, CFURL, CGAffineTransform, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGBitmapContextCreate, CGColorSpace, CGContext, CGImage, CGImageAlphaInfo, CGPDFBox, CGPDFDocument, CGPDFPage, kCGColorSpaceSRGB};
use objc2_foundation::{NSString, NSURL};
use objc2_image_io::{CGImageSource, kCGImageSourceCreateThumbnailFromImageAlways, kCGImageSourceCreateThumbnailWithTransform, kCGImageSourceThumbnailMaxPixelSize};
use std::ffi::{CString, c_void};
use std::fs::{self, File, Metadata};
use std::io;
use std::os::darwin::fs::MetadataExt;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

const UF_HIDDEN: u32 = 0x8000;
const SF_DATALESS: u32 = 0x4000_0000;
const RENAME_EXCL: u32 = 4;

pub fn hidden(m: &Metadata) -> bool {
    m.st_flags() & UF_HIDDEN != 0
}

/// A file that lives in iCloud Drive or OneDrive and hasn't been downloaded to this device
pub fn online_only(m: &Metadata) -> bool {
    m.st_flags() & SF_DATALESS != 0
}

/// Just opening such a file starts the download, so check before reading it
pub fn local(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|m| !online_only(&m))
}

pub fn url(path: &Path) -> Option<Retained<NSURL>> {
    Some(NSURL::fileURLWithPath(&NSString::from_str(path.to_str()?)))
}

/// SQLite calls this instead of the system's `fstatfs` (see .cargo/config.toml) to find out whether its file is on a FAT disk. The app's own folder never is, so the answer is empty.
/// Headers for Intel Macs add `$INODE64` to the name.
#[cfg_attr(all(target_os = "macos", target_arch = "x86_64"), unsafe(export_name = "keepskip_fstatfs$INODE64"))]
#[cfg_attr(not(all(target_os = "macos", target_arch = "x86_64")), unsafe(no_mangle))]
unsafe extern "C" fn keepskip_fstatfs(_: std::ffi::c_int, info: *mut libc::statfs) -> std::ffi::c_int {
    unsafe { info.write_bytes(0, 1) };
    0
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

pub fn copy(i: &CGImage) -> Option<RgbImage> {
    let (w, h) = (CGImage::width(Some(i)), CGImage::height(Some(i)));
    paint(w, h, |c| CGContext::draw_image(Some(c), CGRect::new(CGPoint::ZERO, CGSize::new(w as f64, h as f64)), Some(i)))
}

/// Reads a picture directly
pub fn still(path: &Path, size: u32) -> Option<RgbImage> {
    let src = unsafe { CGImageSource::with_url(&*CFURL::from_file_path(path)?, None) }?;
    let (yes, max) = (CFBoolean::new(true), CFNumber::new_i32(size as i32));
    let keys: [&CFString; 3] = unsafe { [kCGImageSourceCreateThumbnailFromImageAlways, kCGImageSourceCreateThumbnailWithTransform, kCGImageSourceThumbnailMaxPixelSize] };
    let with: [&CFType; 3] = [yes, yes, &max];
    let ask = CFDictionary::from_slices(&keys, &with);
    copy(&*unsafe { src.thumbnail_at_index(src.primary_image_index(), Some(ask.as_opaque())) }?)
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

pub fn bytes(p: &Path) -> io::Result<CString> {
    Ok(CString::new(p.as_os_str().as_bytes())?)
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

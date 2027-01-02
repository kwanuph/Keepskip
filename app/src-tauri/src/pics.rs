//! Makes thumbnails for the page. When requests pile up, the newest goes first.

use crate::{library, os, scan};
use image::codecs::jpeg::JpegEncoder;
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, RgbImage};
use std::fs::{self, File};
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};

/// Longest side of the thumbnails used in piles and lists
pub const SMALL: u32 = 320;

/// Why there's no image
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Miss {
    /// OneDrive, iCloud or similar is still fetching it; ask again in a moment
    Later,
    /// Only in iCloud. It has to be downloaded, which the caller didn't allow for.
    #[cfg_attr(not(target_os = "ios"), allow(dead_code))]
    Far,
    Never,
}

/// Stands in for a folder's path when the source is a phone's photo library. A photo in it is 'photos|id'.
pub const LIBRARY: &str = "photos";

/// How a photo in the library is written down. Ids have slashes in them, which would read as folders.
#[cfg_attr(not(any(target_os = "ios", test)), allow(dead_code))]
pub fn in_library(id: &str) -> String {
    format!("{LIBRARY}|{}", id.replace('/', ":"))
}

/// The library's id for this photo, or nothing if it's a file
pub fn asset(path: &Path) -> Option<String> {
    Some(path.to_str()?.strip_prefix(LIBRARY)?.strip_prefix('|')?.replace(':', "/"))
}

type Job = Box<dyn FnOnce() + Send>;

#[derive(Clone)]
pub struct Pool(Arc<(Mutex<Vec<Job>>, Condvar)>);

impl Pool {
    /// Leaves some of the processor for the page
    pub fn fit() -> Self {
        Self::new(std::thread::available_parallelism().map_or(4, |n| n.get() * 3 / 4).clamp(2, 8))
    }
    pub fn new(n: usize) -> Self {
        let p = Pool(Default::default());
        for _ in 0..n {
            let q = p.0.clone();
            std::thread::spawn(move || {
                os::enter();
                loop {
                    let mut l = q.0.lock().unwrap();
                    while l.is_empty() {
                        l = q.1.wait(l).unwrap();
                    }
                    let job = l.pop().unwrap();
                    drop(l);
                    // One broken file shouldn't take the thread down
                    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(job));
                }
            });
        }
        p
    }
    pub fn run(&self, job: impl FnOnce() + Send + 'static) {
        self.0.0.lock().unwrap().push(Box::new(job));
        self.0.1.notify_one();
    }
}

pub fn jpeg(i: &RgbImage, q: u8) -> Option<Vec<u8>> {
    let mut b = Vec::new();
    JpegEncoder::new_with_quality(&mut b, q).encode_image(i).ok()?;
    Some(b)
}

/// The width and height in four bytes each, then red, green, blue and 255 for every pixel
pub fn bare(i: &RgbImage) -> Vec<u8> {
    let mut b = Vec::with_capacity(8 + i.len() / 3 * 4);
    b.extend(i.width().to_le_bytes());
    b.extend(i.height().to_le_bytes());
    for p in i.as_raw().chunks_exact(3) {
        b.extend([p[0], p[1], p[2], 255]);
    }
    b
}

pub fn open(jpeg: &[u8]) -> Option<RgbImage> {
    Some(image::load_from_memory_with_format(jpeg, ImageFormat::Jpeg).ok()?.into_rgb8())
}

/// Images the app decodes itself
fn decode(path: &Path, size: u32) -> Option<RgbImage> {
    let r = ImageReader::open(path).ok()?.with_guessed_format().ok()?;
    #[cfg(windows)]
    let jpg = r.format() == Some(ImageFormat::Jpeg);
    let mut d = r.into_decoder().ok()?;
    #[cfg(windows)]
    if jpg && d.dimensions().0.max(d.dimensions().1) > size * 3 / 2 && let Some(i) = os::shrink(path, size) {
        let mut i = DynamicImage::ImageRgb8(i);
        i.apply_orientation(d.orientation().ok()?);
        return Some(i.into_rgb8());
    }
    if size <= SMALL && d.dimensions().0 as u64 * d.dimensions().1 as u64 > 50_000_000 {
        return None; // The system reads very large pictures in pieces, which takes far less memory
    }
    let turn = d.orientation().ok()?;
    let mut i = DynamicImage::from_decoder(d).ok()?;
    if i.width().max(i.height()) > size {
        i = i.thumbnail(size, size);
    }
    i.apply_orientation(turn);
    if !i.color().has_alpha() {
        return Some(i.into_rgb8());
    }
    let mut out = RgbImage::from_pixel(i.width(), i.height(), image::Rgb([255; 3]));
    for (p, q) in out.pixels_mut().zip(i.into_rgba8().pixels()) {
        let a = q[3] as u32;
        for k in 0..3 {
            p[k] = ((q[k] as u32 * a + 255 * (255 - a)) / 255) as u8;
        }
    }
    Some(out)
}

/// Formats we read ourselves
fn plain(ext: &str) -> bool {
    ["jpg", "jpeg", "jfif", "png", "webp", "gif", "bmp"].contains(&ext)
}

/// `cloud` means a file is only in the cloud. For a photo in the library it means it may be downloaded from iCloud.
pub fn view(path: &Path, size: u32, cloud: bool) -> Result<RgbImage, Miss> {
    if let Some(id) = asset(path) {
        return library::image(&id, size, cloud);
    }
    let e = scan::ext(path.to_str().ok_or(Miss::Never)?);
    if e == "pdf" {
        return if cloud { os::thumb(path, size) } else { os::page(path, 0, size).ok_or(Miss::Never) };
    }
    let plain = plain(&e);
    // Windows makes thumbnails one at a time however many threads ask, so making them here is several times faster
    if plain && !cloud && (size > SMALL || cfg!(windows)) {
        return decode(path, size).ok_or(Miss::Never).or_else(|_| os::thumb(path, size));
    }
    os::thumb(path, size).or_else(|e| if plain && !cloud { decode(path, size).ok_or(e) } else { Err(e) })
}

/// Thumbnails are cached and reused
pub fn small(dir: &Path, id: i64, stamp: i64, path: &Path, cloud: bool) -> Result<Vec<u8>, Miss> {
    let at = kept(dir, id, stamp);
    if let Ok(b) = fs::read(&at) {
        return Ok(b);
    }
    let b = jpeg(&view(path, SMALL, cloud)?, 82).ok_or(Miss::Never)?;
    let _ = at.parent().map(fs::create_dir_all);
    let tmp = at.with_extension(format!("{:?}", std::thread::current().id()));
    if fs::write(&tmp, &b).is_ok() {
        let _ = fs::rename(&tmp, &at);
    }
    Ok(b)
}

/// The preview a camera or phone puts inside a photo. `real` is the size of the photo: a preview with another shape has bars around it, or is from before the photo was cropped.
fn inside(path: &Path, real: (i64, i64)) -> Option<RgbImage> {
    use exif::{In, Tag};
    let e = exif::Reader::new().read_from_container(&mut BufReader::new(File::open(path).ok()?)).ok()?;
    let num = |t: Tag, at: In| e.get_field(t, at).and_then(|f| f.value.get_uint(0));
    let (from, len) = (num(Tag::JPEGInterchangeFormat, In::THUMBNAIL)? as usize, num(Tag::JPEGInterchangeFormatLength, In::THUMBNAIL)? as usize);
    let mut i = image::load_from_memory_with_format(e.buf().get(from..from.checked_add(len)?)?, ImageFormat::Jpeg).ok()?;
    i.apply_orientation(Orientation::from_exif(num(Tag::Orientation, In::PRIMARY).unwrap_or(1) as u8)?);
    let (w, h) = (i.width() as i64, i.height() as i64);
    (w.max(h) >= 120 && (w * real.1 - h * real.0).abs() * 50 <= w * real.1).then(|| i.into_rgb8())
}

/// A small picture to compare or show as a dot, the fastest way there is. False if it's a preview that says little about sharpness.
/// Nothing is saved for small pictures, or for photos in a phone's library, as it has its own thumbnails.
pub fn glance(dir: &Path, id: i64, stamp: i64, path: &Path, cloud: bool, real: (i64, i64)) -> Option<(RgbImage, bool)> {
    let read = |b: Vec<u8>| Some((image::load_from_memory(&b).ok()?.into_rgb8(), true));
    if let Some(b) = saved(dir, id, stamp) {
        return read(b);
    }
    if asset(path).is_some() {
        return Some((view(path, SMALL, cloud).ok()?, true));
    }
    let e = scan::ext(path.to_str()?);
    if !cloud && ["jpg", "jpeg", "jfif"].contains(&e.as_str()) && let Some(i) = inside(path, real) {
        return Some((i, false));
    }
    // Reading a small picture again is faster than saving a thumbnail of it
    if !cloud && plain(&e) && (1..3_000_000).contains(&(real.0 * real.1)) {
        return Some((view(path, SMALL, cloud).ok()?, true));
    }
    read(small(dir, id, stamp, path, cloud).ok()?)
}

/// A thumbnail that's already saved
pub fn saved(dir: &Path, id: i64, stamp: i64) -> Option<Vec<u8>> {
    fs::read(kept(dir, id, stamp)).ok()
}

/// What a photo looks like in 64 bits: whether each spot is brighter than the one to its right. Similar photos differ in only a few.
pub fn gist(i: &RgbImage) -> i64 {
    let i = image::imageops::grayscale(&image::imageops::resize(i, 9, 8, image::imageops::FilterType::Triangle));
    (0..64).fold(0, |g, n| g << 1 | (i.get_pixel(n % 8, n / 8)[0] > i.get_pixel(n % 8 + 1, n / 8)[0]) as i64)
}

fn kept(dir: &Path, id: i64, stamp: i64) -> PathBuf {
    dir.join(format!("{:02x}", id & 255)).join(format!("{id}-{stamp}.jpg"))
}

pub fn restamp(dir: &Path, id: i64, old: i64, new: i64) {
    let _ = fs::rename(kept(dir, id, old), kept(dir, id, new));
}

pub fn forget(dir: &Path, id: i64, stamp: i64) {
    let _ = fs::remove_file(kept(dir, id, stamp));
}

/// The cached thumbnails. Only looks inside the two-letter folders this app creates.
fn all(dir: &Path) -> impl Iterator<Item = fs::DirEntry> + use<> {
    let ours = |n: &str| n.len() == 2 && n.bytes().all(|b| b.is_ascii_hexdigit());
    fs::read_dir(dir).into_iter().flatten().flatten().filter(move |d| d.file_name().to_str().is_some_and(ours)).filter_map(|d| fs::read_dir(d.path()).ok()).flatten().flatten()
}

pub fn usage(dir: &Path) -> u64 {
    all(dir).filter_map(|f| f.metadata().ok()).map(|m| m.len()).sum()
}

/// Keeps the thumbnails from taking up more and more space: the oldest are deleted once they pass `max` bytes
pub fn trim(dir: &Path, max: u64) {
    let mut l: Vec<_> = all(dir).filter_map(|f| f.metadata().ok().and_then(|m| Some((m.modified().ok()?, m.len(), f.path())))).collect();
    let mut sum: u64 = l.iter().map(|f| f.1).sum();
    if sum <= max {
        return;
    }
    l.sort();
    for (_, n, at) in l {
        if sum <= max / 4 * 3 {
            break;
        }
        let _ = fs::remove_file(at);
        sum -= n;
    }
}

pub fn sweep(dir: &Path) {
    for f in all(dir) {
        let _ = fs::remove_file(f.path());
    }
}

//! Makes thumbnails for the page. When requests pile up, the newest goes first.

use crate::{os, scan};
use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, ImageDecoder, ImageReader, RgbImage};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};

/// Longest side of the thumbnails used in piles and lists
pub const SMALL: u32 = 320;

/// Why there's no image
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Miss {
    /// OneDrive or similar is still fetching it; ask again in a moment
    Later,
    Never,
}

type Job = Box<dyn FnOnce() + Send>;

#[derive(Clone)]
pub struct Pool(Arc<(Mutex<Vec<Job>>, Condvar)>);

impl Pool {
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

/// Images the app decodes itself
fn decode(path: &Path, size: u32) -> Option<RgbImage> {
    let mut d = ImageReader::open(path).ok()?.with_guessed_format().ok()?.into_decoder().ok()?;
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

pub fn view(path: &Path, size: u32, cloud: bool) -> Result<RgbImage, Miss> {
    let e = scan::ext(path.to_str().ok_or(Miss::Never)?);
    if e == "pdf" {
        return if cloud { os::thumb(path, size) } else { os::page(path, 0, size).ok_or(Miss::Never) };
    }
    let plain = ["jpg", "jpeg", "jfif", "png", "webp", "gif", "bmp"].contains(&e.as_str());
    if plain && !cloud && size > SMALL {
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

/// A thumbnail that's already saved
pub fn saved(dir: &Path, id: i64, stamp: i64) -> Option<Vec<u8>> {
    fs::read(kept(dir, id, stamp)).ok()
}

/// What a photo looks like in 64 bits: whether each spot is brighter than the one to its right. Similar photos differ in only a few.
pub fn gist(jpg: &[u8]) -> Option<i64> {
    let i = image::load_from_memory(jpg).ok()?.resize_exact(9, 8, image::imageops::FilterType::Triangle).into_luma8();
    Some((0..64).fold(0, |g, n| g << 1 | (i.get_pixel(n % 8, n / 8)[0] > i.get_pixel(n % 8 + 1, n / 8)[0]) as i64))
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

pub fn sweep(dir: &Path) {
    for f in all(dir) {
        let _ = fs::remove_file(f.path());
    }
}

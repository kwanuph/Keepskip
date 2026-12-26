//! 작은 그림을 만들어 화면에 넘긴다. 요청이 몰리면 가장 나중에 부탁받은 것부터 만든다.

use crate::{os, scan};
use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, ImageDecoder, ImageReader, RgbImage};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};

/// 더미와 목록에 쓰는 작은 그림의 긴 쪽 길이
pub const SMALL: u32 = 320;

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
                    // 깨진 파일 하나 때문에 스레드가 멈추지 않게 한다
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

/// 앱이 직접 여는 그림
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

pub fn view(path: &Path, size: u32, cloud: bool) -> Option<RgbImage> {
    let e = scan::ext(path.to_str()?);
    if e == "pdf" {
        return if cloud { None } else { os::page(path, 0, size) };
    }
    let plain = ["jpg", "jpeg", "jfif", "png", "webp", "gif", "bmp"].contains(&e.as_str());
    if plain && !cloud && size > SMALL {
        return decode(path, size).or_else(|| os::thumb(path, size));
    }
    os::thumb(path, size).or_else(|| if plain && !cloud { decode(path, size) } else { None })
}

/// 한 번 만든 작은 그림은 앱의 보관함에 두고 다시 쓴다
pub fn small(dir: &Path, id: i64, stamp: i64, path: &Path, cloud: bool) -> Option<Vec<u8>> {
    let at = kept(dir, id, stamp);
    if let Ok(b) = fs::read(&at) {
        return Some(b);
    }
    let b = jpeg(&view(path, SMALL, cloud)?, 82)?;
    fs::create_dir_all(at.parent()?).ok()?;
    let tmp = at.with_extension(format!("{:?}", std::thread::current().id()));
    if fs::write(&tmp, &b).is_ok() {
        let _ = fs::rename(&tmp, &at);
    }
    Some(b)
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

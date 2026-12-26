//! 고른 폴더를 훑어 파일의 종류, 날짜, 크기, 위치를 읽는다. 온라인 전용 파일은 열지 않는다.

use crate::os;
use chrono::{DateTime, Local, NaiveDate, NaiveDateTime};
use std::fs::{self, File};
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use unicode_normalization::UnicodeNormalization;

pub struct Found {
    pub path: String,
    pub size: i64,
    pub mtime: i64,
    pub born: i64,
    pub kind: &'static str,
    pub cloud: bool,
}

#[derive(Default, Clone)]
pub struct Meta {
    /// 찍거나 만든 때. 그곳의 시계가 가리키던 시각을 그대로 밀리초로 적는다
    pub t: i64,
    /// 카메라가 적어 둔 시각인지
    pub exact: bool,
    pub w: i64,
    pub h: i64,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub secs: Option<f64>,
    pub body: Option<String>,
}

const PHOTO: &[&str] = &["jpg", "jpeg", "png", "heic", "heif", "webp", "gif", "bmp", "tif", "tiff", "avif", "jfif"];
pub const RAW: &[&str] = &["dng", "cr2", "cr3", "nef", "arw", "raf", "orf", "rw2", "pef", "srw"];
const VIDEO: &[&str] = &["mp4", "mov", "m4v", "avi", "mkv", "webm", "wmv", "3gp", "mts", "m2ts"];
const DOC: &[&str] = &["pdf", "docx", "doc", "hwp", "hwpx", "xlsx", "xls", "csv", "pptx", "ppt", "key", "pages", "numbers", "rtf", "odt"];
const VOICE: &[&str] = &["m4a", "amr", "3ga", "wav", "aac", "ogg", "opus", "mp3", "caf"];
const MEMO: &[&str] = &["txt", "md"];

/// 읽지 않는 폴더. 프로그램이 쓰는 곳이라 파일을 옮기거나 지우면 프로그램이 열리지 않을 수 있다
const SKIP: &[&str] = &["$recycle.bin", "system volume information", "node_modules", "windows", "program files", "program files (x86)", "programdata", "appdata", "library", "recovery"];
const PACKED: &[&str] = &["photoslibrary", "app", "bundle", "lrdata", "lrlibrary", "fcpbundle", "imovielibrary", "aplibrary", "framework"];

/// Mac에서 온 파일은 한글 이름의 자모가 풀려 있기도 하다. 비교하거나 화면에 보일 때는 합친다. 파일을 여는 경로는 그대로 쓴다
pub fn joined(s: &str) -> String {
    s.nfc().collect()
}

pub fn split(s: &str) -> String {
    s.nfd().collect()
}

pub fn ext(p: &str) -> String {
    Path::new(p).extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase()
}

/// 확장자와 이름, 놓인 폴더로 종류를 가른다
pub fn kind(path: &str) -> Option<&'static str> {
    let e = ext(path);
    let e = e.as_str();
    if PHOTO.contains(&e) || RAW.contains(&e) {
        return Some(if shot(path) { "shot" } else { "photo" });
    }
    let list = [(VIDEO, "video"), (DOC, "doc"), (VOICE, "voice"), (MEMO, "memo")];
    list.iter().find(|(l, _)| l.contains(&e)).map(|(_, k)| *k)
}

fn shot(path: &str) -> bool {
    let path = joined(path);
    let p = Path::new(&path);
    let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_lowercase();
    let by_name = ["screenshot", "screen shot", "screencapture", "스크린샷", "화면 캡처", "화면캡처", "캡처"];
    let by_dir = ["screenshots", "스크린샷", "screen shots"];
    by_name.iter().any(|s| name.starts_with(s))
        || p.parent().is_some_and(|d| d.components().any(|c| by_dir.contains(&c.as_os_str().to_string_lossy().to_lowercase().as_str())))
}

pub fn millis(t: SystemTime) -> i64 {
    t.duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

/// 절대 시각을 이 컴퓨터의 시계가 가리킨 시각으로 바꾼다
fn wall(ms: i64) -> i64 {
    DateTime::from_timestamp_millis(ms).map(|d| d.with_timezone(&Local).naive_local().and_utc().timestamp_millis()).unwrap_or(ms)
}

/// `root` 아래의 파일을 찾는다. `other`는 따로 고른 폴더라 여기서는 읽지 않는다
pub fn walk(root: &Path, other: &[PathBuf], want: &dyn Fn(&str) -> bool, go: &mut dyn FnMut(usize) -> bool) -> std::io::Result<Vec<Found>> {
    let mut out = Vec::new();
    let mut dirs = vec![root.to_path_buf()];
    let first = fs::read_dir(root)?; // 허용받지 못한 폴더는 여기서 알 수 있다
    drop(first);
    while let Some(dir) = dirs.pop() {
        if !go(out.len()) {
            return Err(std::io::ErrorKind::Interrupted.into());
        }
        let Ok(list) = fs::read_dir(&dir) else { continue };
        let list: Vec<_> = list.flatten().collect();
        // 개발 폴더는 통째로 건너뛴다
        if dir != root && list.iter().any(|e| matches!(e.file_name().to_str(), Some(".git" | "node_modules"))) {
            continue;
        }
        let (mut films, from) = (Vec::new(), out.len());
        for e in list {
            let name = e.file_name();
            let Some(name) = name.to_str() else { continue };
            if name.starts_with('.') || name.starts_with("~$") {
                continue;
            }
            let Ok(m) = e.metadata() else { continue };
            if m.is_symlink() || os::hidden(&m) {
                continue;
            }
            let path = e.path();
            if m.is_dir() {
                let low = name.to_lowercase();
                if !SKIP.contains(&low.as_str()) && !PACKED.contains(&ext(&low).as_str()) && !other.contains(&path) {
                    dirs.push(path);
                }
                continue;
            }
            let Some(path) = path.to_str() else { continue };
            let Some(k) = kind(path) else { continue };
            let film = k == "video" && !want(k) && want("photo") && ext(path) == "mov"; // 라이브 포토의 동영상일 수 있다
            if !want(k) && !film || m.len() < 64 {
                continue;
            }
            let f = Found {
                path: path.into(),
                size: m.len() as i64,
                mtime: m.modified().map(millis).unwrap_or(0),
                born: m.created().map(millis).unwrap_or(0),
                kind: k,
                cloud: os::online_only(&m),
            };
            if film { films.push(f) } else { out.push(f) }
        }
        // 동영상을 고르지 않았어도 사진과 이름이 같은 것은 함께 읽는다. 지우거나 옮길 때 혼자 남지 않게 한다
        if !films.is_empty() {
            let stem = |f: &Found| Path::new(&f.path).file_stem().unwrap_or_default().to_string_lossy().to_lowercase();
            let names: std::collections::HashSet<String> = out[from..].iter().filter(|f| f.kind == "photo").map(stem).collect();
            out.extend(films.into_iter().filter(|f| names.contains(&stem(f))));
        }
    }
    go(out.len());
    Ok(out)
}

pub fn meta(f: &Found) -> Meta {
    let mut m = Meta::default();
    if !f.cloud {
        match f.kind {
            "photo" | "shot" => picture(&f.path, &mut m),
            "video" | "voice" => film(&f.path, &mut m),
            "memo" => m.body = text(&f.path),
            _ => {}
        }
    }
    if m.t == 0 {
        let file = if f.born > 0 { f.mtime.min(f.born) } else { f.mtime };
        let name = Path::new(&f.path).file_stem().and_then(|s| s.to_str()).unwrap_or("");
        m.t = match dated(&joined(name)) {
            Some((t, true)) => t,
            // 이름에 날짜만 있으면, 같은 날 저장된 파일은 저장한 시각을 쓴다
            Some((t, false)) => [wall(file), wall(f.mtime)].into_iter().find(|w| w.div_euclid(86_400_000) == t.div_euclid(86_400_000)).unwrap_or(t + 43_200_000),
            None => wall(file),
        };
    }
    m
}

fn picture(path: &str, m: &mut Meta) {
    use exif::{In, Tag, Value};
    let raw = RAW.contains(&ext(path).as_str());
    let Ok(file) = File::open(path) else { return };
    let mut turn = 1;
    let read = if raw {
        let mut head = Vec::new();
        file.take(512 << 10).read_to_end(&mut head).ok();
        exif::Reader::new().read_raw(head).ok()
    } else {
        exif::Reader::new().read_from_container(&mut BufReader::new(file)).ok()
    };
    if let Some(e) = read {
        let text = |t: Tag| match e.get_field(t, In::PRIMARY).map(|f| &f.value) {
            Some(Value::Ascii(v)) => v.first().cloned(),
            _ => None,
        };
        let num = |t: Tag| e.get_field(t, In::PRIMARY).and_then(|f| f.value.get_uint(0));
        for tag in [Tag::DateTimeOriginal, Tag::DateTimeDigitized, Tag::DateTime] {
            let Some(d) = text(tag).and_then(|v| exif::DateTime::from_ascii(&v).ok()) else { continue };
            let Some(t) = at(d.year as i32, d.month as u32, d.day as u32, d.hour as u32, d.minute as u32, d.second as u32) else { continue };
            let sub = text(Tag::SubSecTimeOriginal).and_then(|v| String::from_utf8(v).ok()).and_then(|s| format!("0.{}", s.trim()).parse::<f64>().ok()).unwrap_or(0.);
            m.t = t + (sub * 1000.) as i64;
            m.exact = tag != Tag::DateTime;
            break;
        }
        turn = num(Tag::Orientation).unwrap_or(1);
        if let (Some(w), Some(h)) = (num(Tag::PixelXDimension), num(Tag::PixelYDimension)) {
            (m.w, m.h) = (w as i64, h as i64);
        }
        let deg = |t: Tag, r: Tag, neg: u8| match e.get_field(t, In::PRIMARY).map(|f| &f.value) {
            Some(Value::Rational(v)) if v.len() == 3 => {
                let d = v[0].to_f64() + v[1].to_f64() / 60. + v[2].to_f64() / 3600.;
                let back = text(r).is_some_and(|s| s.first() == Some(&neg));
                d.is_finite().then_some(if back { -d } else { d })
            }
            _ => None,
        };
        m.lat = deg(Tag::GPSLatitude, Tag::GPSLatitudeRef, b'S');
        m.lon = deg(Tag::GPSLongitude, Tag::GPSLongitudeRef, b'W');
        if m.lat == Some(0.) && m.lon == Some(0.) {
            (m.lat, m.lon) = (None, None);
        }
    }
    if !raw && let Some((w, h)) = image::ImageReader::open(path).ok().and_then(|r| r.with_guessed_format().ok()).and_then(|r| r.into_dimensions().ok()) {
        (m.w, m.h) = (w as i64, h as i64);
    }
    if turn >= 5 {
        (m.w, m.h) = (m.h, m.w);
    }
}

/// MP4, MOV, M4A 안에 적힌 만든 때, 길이, 화면 크기
fn film(path: &str, m: &mut Meta) {
    if !["mp4", "mov", "m4v", "3gp", "m4a", "3ga"].contains(&ext(path).as_str()) {
        return;
    }
    let Ok(mut f) = File::open(path) else { return };
    let Ok(end) = f.metadata().map(|m| m.len()) else { return };
    boxes(&mut f, 0, end, 0, m);
}

fn boxes(f: &mut File, mut at: u64, end: u64, depth: u8, m: &mut Meta) -> Option<()> {
    while at + 8 <= end {
        f.seek(SeekFrom::Start(at)).ok()?;
        let mut h = [0u8; 8];
        f.read_exact(&mut h).ok()?;
        let (mut size, mut head) = (u32::from_be_bytes(h[..4].try_into().ok()?) as u64, 8);
        if size == 1 {
            let mut big = [0u8; 8];
            f.read_exact(&mut big).ok()?;
            (size, head) = (u64::from_be_bytes(big), 16);
        } else if size == 0 {
            size = end - at;
        }
        if size < head || at + size > end {
            return None;
        }
        match &h[4..] {
            b"moov" | b"trak" if depth < 2 => {
                boxes(f, at + head, at + size, depth + 1, m);
                if &h[4..] == b"moov" {
                    return Some(());
                }
            }
            b"mvhd" | b"tkhd" if size < 4096 => {
                let mut b = vec![0u8; (size - head) as usize];
                f.read_exact(&mut b).ok()?;
                let long = b[0] == 1;
                let u32_at = |i: usize| b.get(i..i + 4).map(|v| u32::from_be_bytes(v.try_into().unwrap()));
                let u64_at = |i: usize| b.get(i..i + 8).map(|v| u64::from_be_bytes(v.try_into().unwrap()));
                if &h[4..] == b"mvhd" {
                    let (made, scale, len) = if long { (u64_at(4)?, u32_at(20)?, u64_at(24)?) } else { (u32_at(4)? as u64, u32_at(12)?, u32_at(16)? as u64) };
                    if scale > 0 {
                        m.secs = Some(len as f64 / scale as f64);
                    }
                    // 1904년부터 센 초. 1990년보다 앞이면 적지 않은 것으로 본다
                    if let Some(s) = made.checked_sub(2_082_844_800).filter(|s| *s > 631_152_000) {
                        m.t = wall(s as i64 * 1000);
                        m.exact = true;
                    }
                } else {
                    let n = b.len();
                    let (w, h) = (u32_at(n.checked_sub(8)?)? >> 16, u32_at(n - 4)? >> 16);
                    let turned = u32_at(n.checked_sub(44)?)? == 0; // 세로로 찍은 동영상
                    if w > 0 && h > 0 && m.w == 0 {
                        (m.w, m.h) = if turned { (h as i64, w as i64) } else { (w as i64, h as i64) };
                    }
                }
            }
            _ => {}
        }
        at += size;
    }
    Some(())
}

/// 메모 파일의 앞부분
fn text(path: &str) -> Option<String> {
    let mut b = Vec::new();
    File::open(path).ok()?.take(6000).read_to_end(&mut b).ok()?;
    let s = match b.as_slice() {
        [0xff, 0xfe, r @ ..] => encoding_rs::UTF_16LE.decode(r).0.into_owned(),
        [0xfe, 0xff, r @ ..] => encoding_rs::UTF_16BE.decode(r).0.into_owned(),
        r => {
            let r = r.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(r);
            match std::str::from_utf8(r) {
                Ok(s) => s.to_string(),
                // 앞부분만 읽어 마지막 글자가 잘린 경우
                Err(e) if e.valid_up_to() + 4 > r.len() => String::from_utf8_lossy(&r[..e.valid_up_to()]).into_owned(),
                Err(_) => encoding_rs::EUC_KR.decode(r).0.into_owned(),
            }
        }
    };
    let s = s.replace('\r', "");
    let s = s.strip_prefix("---\n").and_then(|r| r.split_once("\n---\n")).map(|(_, r)| r.to_string()).unwrap_or(s);
    let s: String = s.trim().nfc().take(700).collect();
    (!s.is_empty()).then_some(s)
}

fn at(y: i32, mo: u32, d: u32, h: u32, mi: u32, s: u32) -> Option<i64> {
    let day = NaiveDate::from_ymd_opt(y, mo, d).filter(|_| (1990..=2100).contains(&y))?;
    day.and_hms_opt(h, mi, s.min(59)).map(|t: NaiveDateTime| t.and_utc().timestamp_millis())
}

/// 파일 이름에 적힌 날짜. IMG_20250719_123456, 2025-07-19 12.34.56, 20250719 같은 모양을 읽는다. 뒤의 값은 시각까지 적혀 있는지
fn dated(name: &str) -> Option<(i64, bool)> {
    let c: Vec<char> = name.chars().collect();
    let digits = |i: usize, n: usize| -> Option<u32> {
        let s = c.get(i..i + n)?;
        s.iter().all(char::is_ascii_digit).then(|| s.iter().collect::<String>().parse().ok())?
    };
    for i in 0..c.len() {
        if i > 0 && c[i - 1].is_ascii_digit() {
            continue;
        }
        let Some(y) = digits(i, 4) else { continue };
        let split = c.get(i + 4).is_some_and(|k| "-._".contains(*k));
        let (mo, d, mut j) = if split { (digits(i + 5, 2), digits(i + 8, 2), i + 10) } else { (digits(i + 4, 2), digits(i + 6, 2), i + 8) };
        let (Some(mo), Some(d)) = (mo, d) else { continue };
        let Some(day) = at(y as i32, mo, d, 0, 0, 0) else { continue };
        while c.get(j).is_some_and(|k| " _-T".contains(*k)) {
            j += 1;
        }
        let noon = c.get(j..j + 2).map(|s| s.iter().collect::<String>());
        let after = noon.as_deref() == Some("오후");
        if after || noon.as_deref() == Some("오전") {
            j += 3;
        }
        // 시각은 두 자리씩 붙어 있거나, 점이나 줄로 나뉘어 있다
        let mut hms = [None; 3];
        for v in &mut hms {
            let n = if c.get(j + 1).is_some_and(char::is_ascii_digit) { 2 } else { 1 };
            *v = digits(j, n);
            j += n;
            if c.get(j).is_some_and(|k| ".-_:".contains(*k)) {
                j += 1;
            }
        }
        if let [Some(h), Some(mi), s] = hms {
            let h = if after || noon.as_deref() == Some("오전") { h % 12 + if after { 12 } else { 0 } } else { h };
            if let Some(t) = at(y as i32, mo, d, h, mi, s.unwrap_or(0)).filter(|_| h < 24 && mi < 60) {
                return Some((t, true));
            }
        }
        return Some((day, false));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn show(name: &str) -> Option<(String, bool)> {
        dated(name).map(|(t, x)| (DateTime::from_timestamp_millis(t).unwrap().format("%Y-%m-%d %H:%M:%S").to_string(), x))
    }

    #[test]
    fn dates_in_names() {
        assert_eq!(show("IMG_20250719_123456"), Some(("2025-07-19 12:34:56".into(), true)));
        assert_eq!(show("Screenshot 2025-07-19 081205"), Some(("2025-07-19 08:12:05".into(), true)));
        assert_eq!(show("스크린샷 2025-07-19 오후 3.12.45"), Some(("2025-07-19 15:12:45".into(), true)));
        assert_eq!(show("KakaoTalk_20251103_104412345_01"), Some(("2025-11-03 10:44:12".into(), true)));
        assert_eq!(show("20240229 회의"), Some(("2024-02-29 00:00:00".into(), false)));
        assert_eq!(show("20250230"), None);
        assert_eq!(show("DSC01234"), None);
        assert_eq!(show("견적서 1234567890"), None);
    }

    #[test]
    fn kinds_by_name() {
        assert_eq!(kind("C:/a/IMG_1.HEIC"), Some("photo"));
        assert_eq!(kind("C:/a/Screenshot 2025.png"), Some("shot"));
        assert_eq!(kind("C:/a/Screenshots/a.png"), Some("shot"));
        let apart: String = "C:/a/스크린샷 2025-07-19 오후 3.12.45.png".nfd().collect();
        assert_ne!(apart, joined(&apart));
        assert_eq!(kind(&apart), Some("shot"));
        assert_eq!(kind("C:/a/계약.hwpx"), Some("doc"));
        assert_eq!(kind("C:/a/setup.exe"), None);
    }
}

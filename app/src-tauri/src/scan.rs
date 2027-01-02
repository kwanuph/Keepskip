//! Walks a chosen folder and reads each file's kind, date, size and location. Cloud-only files are never opened.

use crate::notes::{self, Note};
use crate::{guard, library, os, pics};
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
    /// Set when this is one of several notes from the same place
    pub note: Option<Note>,
}

/// What was found in one folder
#[derive(Default)]
pub struct Walk {
    pub files: Vec<Found>,
    /// Files that hold several notes (.enex)
    pub packs: Vec<Found>,
    /// Obsidian vaults inside it
    pub vaults: Vec<PathBuf>,
    /// Folders left out because a program or project uses them, and why
    pub aside: Vec<(PathBuf, guard::Why)>,
}

#[derive(Default, Clone)]
pub struct Meta {
    /// When it was taken or made, as local clock time in milliseconds
    pub t: i64,
    /// Whether the camera recorded the time
    pub exact: bool,
    pub w: i64,
    pub h: i64,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub secs: Option<f64>,
    pub body: Option<String>,
    /// When the note was last edited. Left out if it's the same as when it was written.
    pub edit: Option<i64>,
    /// The note's title, shown instead of a file name
    pub title: Option<String>,
    /// Not something to sort, like the settings files mixed into an export
    pub skip: bool,
}

const PHOTO: &[&str] = &["jpg", "jpeg", "png", "heic", "heif", "webp", "gif", "bmp", "tif", "tiff", "avif", "jfif"];
pub const RAW: &[&str] = &["dng", "cr2", "cr3", "nef", "arw", "raf", "orf", "rw2", "pef", "srw"];
const VIDEO: &[&str] = &["mp4", "mov", "m4v", "avi", "mkv", "webm", "wmv", "3gp", "mts", "m2ts"];
const DOC: &[&str] = &["pdf", "docx", "doc", "hwp", "hwpx", "xlsx", "xls", "csv", "pptx", "ppt", "key", "pages", "numbers", "rtf", "odt"];
const VOICE: &[&str] = &["m4a", "amr", "3ga", "wav", "aac", "ogg", "opus", "mp3", "caf"];
const MEMO: &[&str] = &["txt", "md", "markdown"];

/// Files from a Mac can have decomposed Hangul names. Compose them for comparing and display, and leave the path as is.
pub fn joined(s: &str) -> String {
    s.nfc().collect()
}

pub fn split(s: &str) -> String {
    s.nfd().collect()
}

pub fn ext(p: &str) -> String {
    Path::new(p).extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase()
}

/// Works out the kind from the extension, name and folder
pub fn kind(path: &str) -> Option<&'static str> {
    let e = ext(path);
    let e = e.as_str();
    if PHOTO.contains(&e) {
        return Some(if shot(path) { "shot" } else { "photo" });
    }
    if e == "json" {
        return notes::in_keep(path).then_some("memo");
    }
    let list = [(RAW, "photo"), (VIDEO, "video"), (DOC, "doc"), (VOICE, "voice"), (MEMO, "memo")];
    list.iter().find(|(l, _)| l.contains(&e)).map(|(_, k)| *k)
}

/// Screen capture programs. In a folder with one of these names, images count as screenshots and videos as screen recordings.
const TOOLS: &[&str] = &["sharex", "lightshot", "picpick", "픽픽", "알캡처", "alcapture", "칼무리", "kalmuri", "greenshot", "snipaste", "flameshot", "gyazo", "bandicam", "반디캠", "fraps", "radeon relive"];

/// Whether the name starts with this word followed only by digits or symbols
fn only(name: &str, word: &str) -> bool {
    name.strip_prefix(word).is_some_and(|r| !r.contains(char::is_alphabetic))
}

fn parts(path: &str) -> (String, Vec<String>) {
    let path = joined(path).to_lowercase();
    let p = Path::new(&path);
    let dirs = p.parent().map(|d| d.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    (p.file_stem().and_then(|n| n.to_str()).unwrap_or("").to_string(), dirs)
}

fn shot(path: &str) -> bool {
    let (name, dirs) = parts(path);
    let by_name = ["screenshot", "screen shot", "screen_shot", "screencapture", "screen capture", "스크린샷", "화면 캡처", "화면캡처", "화면 캡쳐", "화면캡쳐", "캡처", "캡쳐", "snipaste", "bandicam 20"];
    let by_dir = ["screenshots", "스크린샷", "screen shots", "화면 캡처", "화면 캡쳐"];
    by_name.iter().any(|s| name.starts_with(s)) || only(&name, "capture") || dirs.iter().any(|d| {
        // Xbox Game Bar saves screenshots as PNG in Captures
        by_dir.contains(&d.as_str()) || TOOLS.contains(&d.as_str()) || d == "captures" && ext(path) == "png"
    })
}

/// Whether this is a screen or game recording
pub fn recorded(path: &str) -> bool {
    let (name, dirs) = parts(path);
    let by_name = ["screen recording", "screen_recording", "screenrecord", "screen-20", "화면 녹화", "화면녹화", "화면 기록", "rpreplay", "bandicam 20"];
    let by_dir = ["screen recordings", "화면 녹화", "captures"];
    // OBS names recordings by start time only: 2025-07-19 08-12-05
    let clock = name.strip_prefix("replay ").unwrap_or(&name);
    let obs = clock.len() == 19 && clock.bytes().enumerate().all(|(i, b)| match i { 4 | 7 | 13 | 16 => b == b'-', 10 => b == b' ' || b == b'_', _ => b.is_ascii_digit() });
    by_name.iter().any(|s| name.starts_with(s)) || name.ends_with(".dvr") || obs || dirs.iter().any(|d| by_dir.contains(&d.as_str()) || TOOLS.contains(&d.as_str()))
}

/// Phone screen sizes, used to spot renamed screenshots
const SCREENS: &[(u32, u32)] = &[(640, 1136), (750, 1334), (828, 1792), (1080, 2316), (1080, 2340), (1080, 2400), (1125, 2436), (1170, 2532), (1179, 2556), (1206, 2622), (1242, 2208), (1242, 2688), (1260, 2736), (1284, 2778), (1290, 2796), (1320, 2868), (1440, 3088), (1440, 3120), (1440, 3200)];

/// Whether a PNG with an unhelpful name is a screenshot. Checks the description inside the file first, then the size and name.
pub fn screen(path: &str) -> bool {
    let read = || -> Option<bool> {
        let mut f = BufReader::new(File::open(path).ok()?);
        let mut h = [0u8; 33];
        f.read_exact(&mut h).ok()?;
        if &h[..8] != b"\x89PNG\r\n\x1a\n" {
            return None;
        }
        let num = |b: &[u8]| u32::from_be_bytes(b.try_into().unwrap());
        let (w, t) = (num(&h[16..20]), num(&h[20..24]));
        loop {
            let mut c = [0u8; 8];
            f.read_exact(&mut c).ok()?;
            let (n, k) = (num(&c[..4]), &c[4..]);
            if k == b"IDAT" || k == b"IEND" {
                break;
            }
            // iPhone, iPad and Mac write "Screenshot" here
            if [b"eXIf", b"iTXt", b"tEXt"].contains(&&c[4..8].try_into().unwrap()) && n < 1 << 16 {
                let mut b = vec![0u8; n as usize];
                f.read_exact(&mut b).ok()?;
                if b.windows(10).any(|w| w.eq_ignore_ascii_case(b"screenshot")) {
                    return Some(true);
                }
                f.seek_relative(4).ok()?;
            } else {
                f.seek_relative(n as i64 + 4).ok()?;
            }
        }
        Some(SCREENS.contains(&(w.min(t), w.max(t))) && plain_name(path))
    };
    read().unwrap_or(false)
}

/// Whether a camera or messenger made up this name. If a person named it, it may be a drawing.
fn plain_name(path: &str) -> bool {
    let (name, _) = parts(path);
    let word: String = name.chars().filter(|c| c.is_alphabetic()).collect();
    ["", "img", "image", "photo", "kakaotalk", "file", "picture", "사진", "이미지"].contains(&word.as_str()) || name.len() >= 16 && name.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
}

pub fn millis(t: SystemTime) -> i64 {
    t.duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

/// Converts absolute time to this computer's local clock time
pub fn wall(ms: i64) -> i64 {
    DateTime::from_timestamp_millis(ms).map(|d| d.with_timezone(&Local).naive_local().and_utc().timestamp_millis()).unwrap_or(ms)
}

/// Finds files under `root`. `other` holds folders chosen separately, which aren't read here.
pub fn walk(root: &Path, other: &[PathBuf], want: &dyn Fn(&str) -> bool, go: &mut dyn FnMut(usize, f64) -> bool) -> std::io::Result<Walk> {
    let mut out = Vec::new();
    let mut all = Walk::default();
    let mut dirs = vec![(root.to_path_buf(), false, 1.)]; // true: a program's folder, where only screenshots and recordings are read. Then its part of the whole, as in look.rs.
    let mut done = 0.;
    let first = fs::read_dir(root)?; // This is where we find out a folder isn't permitted
    drop(first);
    while let Some((dir, mixed, part)) = dirs.pop() {
        if !go(out.len(), done) {
            return Err(std::io::ErrorKind::Interrupted.into());
        }
        done += part;
        let below = dirs.len();
        let Ok(list) = fs::read_dir(&dir) else { continue };
        let list: Vec<_> = list.flatten().collect();
        let names: Vec<String> = list.iter().filter_map(|e| Some(e.file_name().to_str()?.to_lowercase())).collect();
        // Leave out folders that belong to a program or project, with everything in them
        if dir != root && let Some(why) = guard::owner(&dir, names.iter().map(String::as_str)) {
            all.aside.push((dir, why));
            continue;
        }
        if dir != root && list.iter().any(|e| e.file_name() == ".obsidian") {
            all.vaults.push(dir.clone());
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
                let low = joined(name).to_lowercase();
                let small = low == "thumbnails" && dir.file_name().is_some_and(|n| n.eq_ignore_ascii_case("screenshots")); // The small copy Steam makes of every screenshot
                if other.contains(&path) || small {
                    continue;
                }
                match guard::closed(&low).or_else(|| guard::saved_page(&low, names.iter().map(String::as_str)).then_some("page")) {
                    Some(why) => all.aside.push((path, why)),
                    None => dirs.push((path, mixed || guard::mixed(&low), 0.)),
                }
                continue;
            }
            let Some(path) = path.to_str() else { continue };
            let pack = ext(path) == "enex" && want("memo");
            let Some(k) = (if pack { Some("memo") } else { kind(path) }) else { continue };
            if guard::supplied(name) || mixed && !guard::captured(path, k) {
                continue;
            }
            let film = k == "video" && !want(k) && want("photo") && ext(path) == "mov"; // May be the video half of a Live Photo
            let maybe = k == "photo" && !want(k) && want("shot") && ext(path) == "png"; // May be a renamed screenshot
            // A note can be just a word or two
            if !want(k) && !film && !maybe || m.len() < if k == "memo" { 1 } else { 64 } {
                continue;
            }
            let f = Found {
                path: path.into(),
                size: m.len() as i64,
                mtime: m.modified().map(millis).unwrap_or(0),
                born: m.created().map(millis).unwrap_or(0),
                kind: k,
                cloud: os::online_only(&m),
                note: None,
            };
            if film { films.push(f) } else if pack { all.packs.push(f) } else { out.push(f) }
        }
        let inner = dirs.len() - below;
        if inner > 0 {
            done -= part * inner as f64 / (inner + 1) as f64;
            dirs[below..].iter_mut().for_each(|d| d.2 = part / (inner + 1) as f64);
        }
        // Videos that share a photo's name are read even if videos weren't chosen, so they aren't left behind when the photo is moved or deleted
        if !films.is_empty() {
            let stem = |f: &Found| Path::new(&f.path).file_stem().unwrap_or_default().to_string_lossy().to_lowercase();
            let names: std::collections::HashSet<String> = out[from..].iter().filter(|f| f.kind == "photo").map(stem).collect();
            out.extend(films.into_iter().filter(|f| names.contains(&stem(f))));
        }
    }
    go(out.len(), 1.);
    all.files = out;
    Ok(all)
}

pub fn meta(f: &Found) -> Meta {
    if let Some(id) = pics::asset(Path::new(&f.path)) {
        return library::facts(&[id]).pop().unwrap_or_default();
    }
    let mut m = Meta::default();
    let mut note = f.note.clone();
    let mut page = notes::Page::default();
    if !f.cloud && note.is_none() {
        match f.kind {
            "photo" | "shot" => picture(&f.path, &mut m),
            "video" | "voice" => film(&f.path, &mut m),
            "memo" if ext(&f.path) == "json" => {
                note = notes::keep(&f.path);
                m.skip = note.is_none();
            }
            "memo" => page = notes::page(&f.path).unwrap_or_default(),
            _ => {}
        }
    }
    if let Some(n) = note {
        return Meta { t: n.made, exact: true, body: Some(n.body), edit: later(n.edit, n.made), title: Some(n.title).filter(|t| !t.is_empty()), ..m };
    }
    let name = Path::new(&f.path).file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let file = wall(if f.born > 0 { f.mtime.min(f.born) } else { f.mtime });
    // If only the date is known and the file was saved that day, use the time it was saved
    let day = |t: i64| [file, wall(f.mtime)].into_iter().find(|w| w.div_euclid(86_400_000) == t.div_euclid(86_400_000)).unwrap_or(t + 43_200_000);
    if let Some((t, x)) = page.made {
        (m.t, m.exact) = (if x { t } else { day(t) }, true);
    }
    if m.t == 0 {
        m.t = match dated(&joined(name)) {
            Some((t, true)) => t,
            Some((t, false)) => day(t),
            None => file,
        };
    }
    if f.kind == "memo" {
        m.body = Some(page.body).filter(|b| !b.is_empty());
        // The modified time of an exported or downloaded file isn't when the text was edited
        let export = notes::notion(&f.path);
        m.edit = page.edit.or((!export).then(|| wall(f.mtime))).and_then(|e| later(e, m.t));
        if export {
            m.title = Some(joined(name.rsplit_once(' ').map(|x| x.0).unwrap_or(name)));
        }
    }
    m
}

/// Records the edit time only if it's more than a minute after writing
fn later(edit: i64, made: i64) -> Option<i64> {
    (edit - made >= 60_000).then_some(edit)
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
        if let (Some(w), Some(h)) = (num(Tag::PixelXDimension).or_else(|| num(Tag::ImageWidth)), num(Tag::PixelYDimension).or_else(|| num(Tag::ImageLength))) {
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

/// Creation time, duration and frame size inside MP4, MOV and M4A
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
                    // Seconds since 1904. Anything before 1990 counts as not set.
                    if let Some(s) = made.checked_sub(2_082_844_800).filter(|s| *s > 631_152_000) {
                        m.t = wall(s as i64 * 1000);
                        m.exact = true;
                    }
                } else {
                    let n = b.len();
                    let (w, h) = (u32_at(n.checked_sub(8)?)? >> 16, u32_at(n - 4)? >> 16);
                    let turned = u32_at(n.checked_sub(44)?)? == 0; // Filmed in portrait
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

fn at(y: i32, mo: u32, d: u32, h: u32, mi: u32, s: u32) -> Option<i64> {
    let day = NaiveDate::from_ymd_opt(y, mo, d).filter(|_| (1990..=2100).contains(&y))?;
    day.and_hms_opt(h, mi, s.min(59)).map(|t: NaiveDateTime| t.and_utc().timestamp_millis())
}

/// A date in the file name, such as IMG_20250719_123456, 2025-07-19 12.34.56 or 20250719. The second value says whether it includes a time.
pub fn dated(name: &str) -> Option<(i64, bool)> {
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
        // The time is either pairs of digits run together, or split by dots or dashes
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
        assert_eq!(show("20240229 meeting"), Some(("2024-02-29 00:00:00".into(), false)));
        assert_eq!(show("20250230"), None);
        assert_eq!(show("DSC01234"), None);
        assert_eq!(show("quote 1234567890"), None);
    }

    #[test]
    fn kinds_by_name() {
        assert_eq!(kind("C:/a/IMG_1.HEIC"), Some("photo"));
        assert_eq!(kind("C:/a/Screenshot 2025.png"), Some("shot"));
        assert_eq!(kind("C:/a/Screenshots/a.png"), Some("shot"));
        let apart: String = "C:/a/스크린샷 2025-07-19 오후 3.12.45.png".nfd().collect();
        assert_ne!(apart, joined(&apart));
        assert_eq!(kind(&apart), Some("shot"));
        assert_eq!(kind("C:/a/contract.hwpx"), Some("doc"));
        assert_eq!(kind("C:/a/setup.exe"), None);
        assert_eq!(kind("C:/a/Keep/Groceries.json"), Some("memo"));
        assert_eq!(kind("C:/a/package.json"), None);
        for p in ["Videos/Captures/Game 2025-07-19 08-12-05.png", "Documents/ShareX/Screenshots/2025-07/chrome_a1.png", "Documents/Lightshot/a.png", "Desktop/캡쳐2.png", "Desktop/Capture.PNG", "Steam/userdata/1/760/remote/620/screenshots/20250719081205_1.jpg", "Bandicam/bandicam 2025-07-19 08-12-05-123.jpg"] {
            assert_eq!(kind(p), Some("shot"), "{p}");
        }
        for p in ["Pictures/captured moment.jpg", "Videos/Captures/IMG_1.jpg", "Pictures/Capture One/a.jpg"] {
            assert_eq!(kind(p), Some("photo"), "{p}");
        }
    }

    #[test]
    fn recordings() {
        for p in ["Videos/Screen Recordings/a.mp4", "Videos/2025-07-19 08-12-05.mkv", "Videos/Replay 2025-07-19 08-12-05.mkv", "Desktop/Game 2025.07.19 - 08.12.05.03.DVR.mp4", "Downloads/Screen_Recording_20250719_081205_Chrome.mp4", "DCIM/RPReplay_Final1752912725.MP4", "Desktop/화면 기록 2025-07-19 오전 8.12.05.mov"] {
            assert!(recorded(p), "{p}");
        }
        for p in ["Videos/IMG_1.mov", "Videos/20250719_081205.mp4", "Videos/Trip/clip.mp4"] {
            assert!(!recorded(p), "{p}");
        }
        assert_eq!(show("Game 2025.07.19 - 08.12.05.03.DVR"), Some(("2025-07-19 08:12:05".into(), true)));
        assert_eq!(show("bandicam 2025-07-19 08-12-05-123"), Some(("2025-07-19 08:12:05".into(), true)));
    }

    #[test]
    fn renamed_screens() {
        let dir = std::env::temp_dir().join(format!("keepskip-screen-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let put = |n: &str, w: u32, h: u32| {
            let p = dir.join(n);
            image::RgbImage::new(w, h).save(&p).unwrap();
            p.to_str().unwrap().to_string()
        };
        assert!(screen(&put("IMG_1234.PNG", 1179, 2556)));
        assert!(screen(&put("KakaoTalk_20250719_081205123.png", 1080, 2340)));
        assert!(!screen(&put("elevation draft.png", 1179, 2556)));
        let p = put("IMG_1.png", 1920, 1080);
        assert!(!screen(&p));
        // With the Mac's own description it's a screenshot, whatever its size or name
        let mut b = fs::read(&p).unwrap();
        let note = b"UserComment\0Screenshot";
        let mut c = (note.len() as u32).to_be_bytes().to_vec();
        c.extend(b"tEXt");
        c.extend(note);
        c.extend([0; 4]);
        b.splice(33..33, c);
        fs::write(&p, b).unwrap();
        assert!(screen(&p));
        fs::remove_dir_all(&dir).unwrap();
    }
}

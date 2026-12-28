//! 고른 폴더를 훑어 파일의 종류, 날짜, 크기, 위치를 읽는다. 온라인 전용 파일은 열지 않는다.

use crate::notes::{self, Note};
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
    /// 한곳에서 꺼낸 여러 메모 가운데 하나면 그 메모
    pub note: Option<Note>,
}

/// 폴더 하나를 훑어 찾은 것
#[derive(Default)]
pub struct Walk {
    pub files: Vec<Found>,
    /// 메모 여러 개가 든 파일(.enex)
    pub packs: Vec<Found>,
    /// 안에 있는 Obsidian 보관함
    pub vaults: Vec<PathBuf>,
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
    /// 메모를 마지막으로 고친 때. 쓴 때와 같으면 적지 않는다
    pub edit: Option<i64>,
    /// 파일 이름 대신 보일 메모의 제목
    pub title: Option<String>,
    /// 정리할 것이 아닌 파일. 내보낸 폴더에 섞인 설정 파일 같은 것
    pub skip: bool,
}

const PHOTO: &[&str] = &["jpg", "jpeg", "png", "heic", "heif", "webp", "gif", "bmp", "tif", "tiff", "avif", "jfif"];
pub const RAW: &[&str] = &["dng", "cr2", "cr3", "nef", "arw", "raf", "orf", "rw2", "pef", "srw"];
const VIDEO: &[&str] = &["mp4", "mov", "m4v", "avi", "mkv", "webm", "wmv", "3gp", "mts", "m2ts"];
const DOC: &[&str] = &["pdf", "docx", "doc", "hwp", "hwpx", "xlsx", "xls", "csv", "pptx", "ppt", "key", "pages", "numbers", "rtf", "odt"];
const VOICE: &[&str] = &["m4a", "amr", "3ga", "wav", "aac", "ogg", "opus", "mp3", "caf"];
const MEMO: &[&str] = &["txt", "md", "markdown"];

/// 읽지 않는 폴더. 프로그램이 쓰는 곳이라 파일을 옮기거나 지우면 프로그램이 열리지 않을 수 있다
const SKIP: &[&str] = &["$recycle.bin", "system volume information", "node_modules", "windows", "program files", "program files (x86)", "programdata", "appdata", "library", "recovery"];
const PACKED: &[&str] = &["photoslibrary", "app", "bundle", "lrdata", "lrlibrary", "fcpbundle", "imovielibrary", "aplibrary", "framework"];

/// 읽지 않는 폴더의 이름인지. 소문자로 받는다
pub fn closed(name: &str) -> bool {
    SKIP.contains(&name) || PACKED.contains(&ext(name).as_str())
}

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
    if PHOTO.contains(&e) {
        return Some(if shot(path) { "shot" } else { "photo" });
    }
    if e == "json" {
        return notes::in_keep(path).then_some("memo");
    }
    let list = [(RAW, "photo"), (VIDEO, "video"), (DOC, "doc"), (VOICE, "voice"), (MEMO, "memo")];
    list.iter().find(|(l, _)| l.contains(&e)).map(|(_, k)| *k)
}

/// 화면을 찍는 프로그램들의 이름. 폴더 이름이 이와 같으면 그 안의 그림은 스크린샷으로, 동영상은 화면 녹화로 본다
const TOOLS: &[&str] = &["sharex", "lightshot", "picpick", "픽픽", "알캡처", "alcapture", "칼무리", "kalmuri", "greenshot", "snipaste", "flameshot", "gyazo", "bandicam", "반디캠", "fraps", "radeon relive"];

/// 이름이 그 말로 시작하고 뒤에 숫자나 기호만 이어지는지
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
        // Xbox Game Bar는 찍은 화면을 Captures 폴더에 PNG로 둔다
        by_dir.contains(&d.as_str()) || TOOLS.contains(&d.as_str()) || d == "captures" && ext(path) == "png"
    })
}

/// 화면이나 게임을 녹화한 동영상인지
pub fn recorded(path: &str) -> bool {
    let (name, dirs) = parts(path);
    let by_name = ["screen recording", "screen_recording", "screenrecord", "screen-20", "화면 녹화", "화면녹화", "화면 기록", "rpreplay", "bandicam 20"];
    let by_dir = ["screen recordings", "화면 녹화", "captures"];
    // OBS는 녹화를 시작한 때만 이름으로 쓴다. 2025-07-19 08-12-05
    let clock = name.strip_prefix("replay ").unwrap_or(&name);
    let obs = clock.len() == 19 && clock.bytes().enumerate().all(|(i, b)| match i { 4 | 7 | 13 | 16 => b == b'-', 10 => b == b' ' || b == b'_', _ => b.is_ascii_digit() });
    by_name.iter().any(|s| name.starts_with(s)) || name.ends_with(".dvr") || obs || dirs.iter().any(|d| by_dir.contains(&d.as_str()) || TOOLS.contains(&d.as_str()))
}

/// 휴대폰 화면의 크기. 이름이 바뀐 스크린샷을 알아보는 데 쓴다
const SCREENS: &[(u32, u32)] = &[(640, 1136), (750, 1334), (828, 1792), (1080, 2316), (1080, 2340), (1080, 2400), (1125, 2436), (1170, 2532), (1179, 2556), (1206, 2622), (1242, 2208), (1242, 2688), (1260, 2736), (1284, 2778), (1290, 2796), (1320, 2868), (1440, 3088), (1440, 3120), (1440, 3200)];

/// 이름으로는 모르는 PNG가 스크린샷인지. 파일 앞에 적힌 설명을 먼저 보고, 없으면 크기와 이름을 함께 본다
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
            // iPhone, iPad, Mac은 여기에 Screenshot이라고 적는다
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

/// 카메라나 메신저가 붙인 이름인지. 사람이 지은 이름이면 그린 그림일 수 있다
fn plain_name(path: &str) -> bool {
    let (name, _) = parts(path);
    let word: String = name.chars().filter(|c| c.is_alphabetic()).collect();
    ["", "img", "image", "photo", "kakaotalk", "file", "picture", "사진", "이미지"].contains(&word.as_str()) || name.len() >= 16 && name.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
}

pub fn millis(t: SystemTime) -> i64 {
    t.duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

/// 절대 시각을 이 컴퓨터의 시계가 가리킨 시각으로 바꾼다
pub fn wall(ms: i64) -> i64 {
    DateTime::from_timestamp_millis(ms).map(|d| d.with_timezone(&Local).naive_local().and_utc().timestamp_millis()).unwrap_or(ms)
}

/// `root` 아래의 파일을 찾는다. `other`는 따로 고른 폴더라 여기서는 읽지 않는다
pub fn walk(root: &Path, other: &[PathBuf], want: &dyn Fn(&str) -> bool, go: &mut dyn FnMut(usize) -> bool) -> std::io::Result<Walk> {
    let mut out = Vec::new();
    let mut all = Walk::default();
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
                let low = name.to_lowercase();
                let small = low == "thumbnails" && dir.file_name().is_some_and(|n| n.eq_ignore_ascii_case("screenshots")); // Steam이 스크린샷마다 하나씩 만드는 작은 그림
                if !closed(&low) && !other.contains(&path) && !small {
                    dirs.push(path);
                }
                continue;
            }
            let Some(path) = path.to_str() else { continue };
            let pack = ext(path) == "enex" && want("memo");
            let Some(k) = (if pack { Some("memo") } else { kind(path) }) else { continue };
            let film = k == "video" && !want(k) && want("photo") && ext(path) == "mov"; // 라이브 포토의 동영상일 수 있다
            let maybe = k == "photo" && !want(k) && want("shot") && ext(path) == "png"; // 이름이 바뀐 스크린샷일 수 있다
            // 메모는 한두 낱말일 때도 있다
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
        // 동영상을 고르지 않았어도 사진과 이름이 같은 것은 함께 읽는다. 지우거나 옮길 때 혼자 남지 않게 한다
        if !films.is_empty() {
            let stem = |f: &Found| Path::new(&f.path).file_stem().unwrap_or_default().to_string_lossy().to_lowercase();
            let names: std::collections::HashSet<String> = out[from..].iter().filter(|f| f.kind == "photo").map(stem).collect();
            out.extend(films.into_iter().filter(|f| names.contains(&stem(f))));
        }
    }
    go(out.len());
    all.files = out;
    Ok(all)
}

pub fn meta(f: &Found) -> Meta {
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
    // 날짜만 적혀 있으면, 같은 날 저장된 파일은 저장한 시각을 쓴다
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
        // 내보내거나 받은 파일의 고친 때는 글을 고친 때가 아니다
        let export = notes::notion(&f.path);
        m.edit = page.edit.or((!export).then(|| wall(f.mtime))).and_then(|e| later(e, m.t));
        if export {
            m.title = Some(joined(name.rsplit_once(' ').map(|x| x.0).unwrap_or(name)));
        }
    }
    m
}

/// 쓴 때보다 1분 넘게 지나서 고쳤을 때만 고친 때를 적는다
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

fn at(y: i32, mo: u32, d: u32, h: u32, mi: u32, s: u32) -> Option<i64> {
    let day = NaiveDate::from_ymd_opt(y, mo, d).filter(|_| (1990..=2100).contains(&y))?;
    day.and_hms_opt(h, mi, s.min(59)).map(|t: NaiveDateTime| t.and_utc().timestamp_millis())
}

/// 파일 이름에 적힌 날짜. IMG_20250719_123456, 2025-07-19 12.34.56, 20250719 같은 모양을 읽는다. 뒤의 값은 시각까지 적혀 있는지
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
        assert_eq!(kind("C:/a/Keep/장보기.json"), Some("memo"));
        assert_eq!(kind("C:/a/package.json"), None);
        for p in ["Videos/Captures/게임 2025-07-19 08-12-05.png", "Documents/ShareX/Screenshots/2025-07/chrome_a1.png", "Documents/Lightshot/a.png", "Desktop/캡쳐2.png", "Desktop/Capture.PNG", "Steam/userdata/1/760/remote/620/screenshots/20250719081205_1.jpg", "Bandicam/bandicam 2025-07-19 08-12-05-123.jpg"] {
            assert_eq!(kind(p), Some("shot"), "{p}");
        }
        for p in ["Pictures/captured moment.jpg", "Videos/Captures/IMG_1.jpg", "Pictures/Capture One/a.jpg"] {
            assert_eq!(kind(p), Some("photo"), "{p}");
        }
    }

    #[test]
    fn recordings() {
        for p in ["Videos/Screen Recordings/a.mp4", "Videos/2025-07-19 08-12-05.mkv", "Videos/Replay 2025-07-19 08-12-05.mkv", "Desktop/게임 2025.07.19 - 08.12.05.03.DVR.mp4", "Downloads/Screen_Recording_20250719_081205_Chrome.mp4", "DCIM/RPReplay_Final1752912725.MP4", "Desktop/화면 기록 2025-07-19 오전 8.12.05.mov"] {
            assert!(recorded(p), "{p}");
        }
        for p in ["Videos/IMG_1.mov", "Videos/20250719_081205.mp4", "Videos/여행/클립.mp4"] {
            assert!(!recorded(p), "{p}");
        }
        assert_eq!(show("게임 2025.07.19 - 08.12.05.03.DVR"), Some(("2025-07-19 08:12:05".into(), true)));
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
        assert!(!screen(&put("입면 시안.png", 1179, 2556)));
        let p = put("IMG_1.png", 1920, 1080);
        assert!(!screen(&p));
        // Mac이 적는 설명이 들어 있으면 크기와 이름에 상관없이 스크린샷이다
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

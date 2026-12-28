//! Reads notes from notes apps. Never writes anything back.
//! Folder-based notes (Obsidian, Notion exports, Evernote, Google Keep) and notes read straight from an app (Apple Notes, Sticky Notes) end up in the same shape.

use crate::scan;
use chrono::{DateTime, NaiveDate, NaiveDateTime};
use quick_xml::Reader;
use quick_xml::events::Event;
use rusqlite::{Connection, OpenFlags};
use serde_json::Value;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};

/// One note. Times are local clock time in milliseconds, or 0 if unknown.
#[derive(Default, Debug, Clone, PartialEq)]
pub struct Note {
    /// Tells apart several notes from one place
    pub key: String,
    pub title: String,
    pub body: String,
    pub made: i64,
    pub edit: i64,
}

/// Stands in for a folder path when notes are read straight from an app
pub const APPLE: &str = "app:apple-notes";
pub const STICKY: &str = "app:sticky-notes";

pub fn app_of(path: &str) -> Option<&'static str> {
    match path {
        APPLE => Some("Apple Notes"),
        STICKY => Some("Sticky Notes"),
        _ => None,
    }
}

/// How many characters to read from one note
const LONG: usize = 100_000;

/* ---------- Decoding text ---------- */

/// Decodes text, including the various encodings Notepad has used
pub fn decode(b: &[u8]) -> String {
    let s = match b {
        [0xff, 0xfe, r @ ..] => encoding_rs::UTF_16LE.decode(r).0.into_owned(),
        [0xfe, 0xff, r @ ..] => encoding_rs::UTF_16BE.decode(r).0.into_owned(),
        r => {
            let r = r.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(r);
            match std::str::from_utf8(r) {
                Ok(s) => s.to_string(),
                // Only the start was read, so the last character may be cut in half
                Err(e) if e.valid_up_to() + 4 > r.len() => String::from_utf8_lossy(&r[..e.valid_up_to()]).into_owned(),
                Err(_) => encoding_rs::EUC_KR.decode(r).0.into_owned(),
            }
        }
    };
    s.replace("\r\n", "\n").replace('\r', "\n")
}

fn tidy(s: &str) -> String {
    let mut o = String::new();
    let mut empty = 0;
    for l in scan::joined(s).lines() {
        let l = l.trim_end();
        empty = if l.is_empty() { empty + 1 } else { 0 };
        if empty < 2 {
            o.push_str(l);
            o.push('\n');
        }
    }
    o.trim().chars().take(LONG).collect()
}

/// Puts the title on top unless the text already starts with it
fn headed(title: &str, body: &str) -> String {
    let (title, body) = (scan::joined(title.trim()), tidy(body));
    let first = body.lines().next().unwrap_or("").trim_start_matches('#').trim();
    if title.is_empty() || first == title { body } else if body.is_empty() { title } else { format!("{title}\n\n{body}") }
}

fn entity(name: &str) -> Option<char> {
    Some(match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => ' ',
        n => {
            let n = n.strip_prefix('#')?;
            char::from_u32(match n.strip_prefix(['x', 'X']) { Some(h) => u32::from_str_radix(h, 16).ok()?, None => n.parse().ok()? })?
        }
    })
}

/// Pulls the text out of ENML or HTML. Checkboxes become "- [x] " and list items "- ".
fn plain(html: &str) -> String {
    const BLOCK: &[&str] = &["div", "p", "li", "ul", "ol", "tr", "table", "h1", "h2", "h3", "h4", "h5", "h6", "blockquote", "pre", "hr"];
    let mut o = String::new();
    let fresh = |o: &mut String| if !o.is_empty() && !["\n", "- ", "] "].iter().any(|e| o.ends_with(e)) { o.push('\n') };
    let mut rest = html;
    while !rest.is_empty() {
        let cut = rest.find(['<', '&']).unwrap_or(rest.len());
        for c in rest[..cut].chars() {
            let c = if c.is_whitespace() { ' ' } else { c };
            if c != ' ' || !(o.is_empty() || o.ends_with([' ', '\n'])) {
                o.push(c);
            }
        }
        rest = &rest[cut..];
        if let Some(r) = rest.strip_prefix('&') {
            let end = r.find(';').filter(|n| *n < 10);
            match end.and_then(|n| entity(&r[..n]).map(|c| (c, n))) {
                Some((c, n)) => {
                    o.push(c);
                    rest = &r[n + 1..];
                }
                None => {
                    o.push('&');
                    rest = r;
                }
            }
            continue;
        }
        let Some(r) = rest.strip_prefix('<') else { break };
        if let Some(r) = r.strip_prefix("!--") {
            rest = r.split_once("-->").map(|x| x.1).unwrap_or("");
            continue;
        }
        let Some(end) = r.find('>') else { break };
        let (tag, after) = (&r[..end], &r[end + 1..]);
        rest = after;
        let close = tag.starts_with('/');
        let name = tag.trim_start_matches('/').split(|c: char| c.is_whitespace() || c == '/').next().unwrap_or("").to_lowercase();
        match name.as_str() {
            "style" | "script" | "title" if !close && !tag.ends_with('/') => {
                rest = after.to_ascii_lowercase().find(&format!("</{name}")).map(|n| &after[n..]).unwrap_or("");
            }
            "br" => o.push('\n'),
            "en-todo" => {
                fresh(&mut o);
                o.push_str(if tag.contains("checked=\"true\"") { "- [x] " } else { "- [ ] " });
            }
            "li" if !close => {
                fresh(&mut o);
                o.push_str(if tag.contains("--en-checked:true") { "- [x] " } else if tag.contains("--en-checked:false") { "- [ ] " } else { "- " });
            }
            "td" | "th" if close => o.push(' '),
            n if BLOCK.contains(&n) => fresh(&mut o),
            _ => {}
        }
    }
    o
}

/* ---------- Dates ---------- */

/// A date written inside a note. The second value says whether it includes a time.
fn when(s: &str) -> Option<(i64, bool)> {
    let s = s.trim().trim_matches(['"', '\'', '[', ']']).trim();
    if let Ok(d) = DateTime::parse_from_rfc3339(s) {
        return Some((scan::wall(d.timestamp_millis()), true));
    }
    for f in ["%B %d, %Y %I:%M %p", "%b %d, %Y %I:%M %p", "%B %d, %Y %H:%M"] {
        if let Ok(d) = NaiveDateTime::parse_from_str(s, f) {
            return Some((d.and_utc().timestamp_millis(), true));
        }
    }
    for f in ["%B %d, %Y", "%b %d, %Y"] {
        if let Ok(d) = NaiveDate::parse_from_str(s, f) {
            return Some((d.and_hms_opt(0, 0, 0)?.and_utc().timestamp_millis(), false));
        }
    }
    // 2025년 7월 19일 오전 8:12 (July 19, 2025, 8:12 AM)
    if let Some((y, r)) = s.split_once('년') {
        let ((mo, r), y) = (r.split_once('월')?, y.trim().parse::<u32>().ok()?);
        let (d, r) = r.split_once('일')?;
        return scan::dated(&format!("{y:04}-{:02}-{:02} {}", mo.trim().parse::<u32>().ok()?, d.trim().parse::<u32>().ok()?, r.trim()));
    }
    s.starts_with(|c: char| c.is_ascii_digit()).then(|| scan::dated(&s.replace('/', "-")))?
}

/// 20250719T081205Z
fn stamp(s: &str) -> i64 {
    NaiveDateTime::parse_from_str(s.trim(), "%Y%m%dT%H%M%SZ").map(|d| scan::wall(d.and_utc().timestamp_millis())).unwrap_or(0)
}

/* ---------- Notes in folders ---------- */

/// One file, one note: the text, and the created and edited dates written in it
#[derive(Default)]
pub struct Page {
    pub body: String,
    pub made: Option<(i64, bool)>,
    pub edit: Option<i64>,
}

const MADE: &[&str] = &["created", "created at", "created time", "creation date", "date created", "date", "만든 날짜", "만든 날", "생성일", "생성 일시", "작성일", "작성 일시"];
const EDIT: &[&str] = &["updated", "updated at", "modified", "last modified", "date modified", "last edited", "last edited time", "수정일", "최종 편집 일시"];

fn known(line: &str, p: &mut Page) -> bool {
    let Some((k, v)) = line.split_once(':') else { return false };
    let k = k.trim().to_lowercase().replace(['_', '-'], " ");
    let (made, edit) = (MADE.contains(&k.as_str()), EDIT.contains(&k.as_str()));
    let Some(t) = (made || edit).then(|| when(v)).flatten() else { return false };
    if edit {
        p.edit = Some(t.0);
    } else if p.made.is_none() {
        p.made = Some(t);
    }
    true
}

/// Text and Markdown files. Dates come from the front matter, which is then dropped from the text.
pub fn page(path: &str) -> Option<Page> {
    let mut b = Vec::new();
    File::open(path).ok()?.take(2 << 20).read_to_end(&mut b).ok()?;
    let s = decode(&b);
    let mut p = Page::default();
    let s = match s.strip_prefix("---\n").and_then(|r| r.split_once("\n---\n").or_else(|| r.strip_suffix("\n---").map(|h| (h, "")))) {
        Some((head, body)) => {
            head.lines().for_each(|l| {
                known(l, &mut p);
            });
            body.to_string()
        }
        None => s,
    };
    // Notion exports list the properties under the title, one per line
    let s = if notion(path) {
        let (mut top, mut out) = (true, Vec::new());
        for (i, l) in s.lines().enumerate() {
            top &= i == 0 || l.is_empty() || l.split_once(": ").is_some_and(|(k, _)| k.chars().count() < 24);
            if !(top && known(l, &mut p)) {
                out.push(l);
            }
        }
        out.join("\n")
    } else {
        s
    };
    p.body = tidy(&s);
    (!p.body.is_empty()).then_some(p)
}

/// Files exported from Notion end in a 32-digit id
pub fn notion(path: &str) -> bool {
    let e = scan::ext(path);
    e == "md" && Path::new(path).file_stem().and_then(|s| s.to_str()).and_then(|s| s.rsplit_once(' ')).is_some_and(|(_, n)| n.len() == 32 && n.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// Google Keep exports one JSON file per note inside a Keep folder
pub fn in_keep(path: &str) -> bool {
    Path::new(path).parent().and_then(|d| d.file_name()).is_some_and(|n| n.eq_ignore_ascii_case("Keep"))
}

/// None if this isn't a note, or was in the trash
pub fn keep(path: &str) -> Option<Note> {
    let f = File::open(path).ok()?;
    if f.metadata().ok()?.len() > 4 << 20 {
        return None;
    }
    let v: Value = serde_json::from_reader(BufReader::new(f)).ok()?;
    let time = |k: &str| v[k].as_i64().or_else(|| v[k].as_str()?.parse().ok()).filter(|t| *t > 0).map(|t| scan::wall(t / 1000)).unwrap_or(0);
    let edit = time("userEditedTimestampUsec");
    if edit == 0 || v["isTrashed"] == true {
        return None;
    }
    let title = v["title"].as_str().unwrap_or("");
    let body = match v["listContent"].as_array() {
        Some(l) => l.iter().map(|i| format!("- [{}] {}", if i["isChecked"] == true { 'x' } else { ' ' }, i["text"].as_str().unwrap_or(""))).collect::<Vec<_>>().join("\n"),
        None => v["textContent"].as_str().unwrap_or("").to_string(),
    };
    let made = Some(time("createdTimestampUsec")).filter(|t| *t > 0).unwrap_or(edit);
    let body = headed(title, &body);
    (!body.is_empty()).then(|| Note { key: String::new(), title: title.trim().to_string(), body, made, edit })
}

/// An Evernote .enex export. Holds many notes; attachments are skipped.
pub fn enex(path: &Path) -> Vec<Note> {
    let Ok(f) = File::open(path) else { return Vec::new() };
    let mut r = Reader::from_reader(BufReader::with_capacity(1 << 16, f));
    r.config_mut().check_end_names = false;
    let (mut out, mut buf) = (Vec::<Note>::new(), Vec::new());
    let mut same: HashMap<String, usize> = HashMap::new();
    let mut deep: Vec<String> = Vec::new();
    let mut n = Note::default();
    loop {
        buf.clear();
        let Ok(e) = r.read_event_into(&mut buf) else { break };
        // Read only the note's direct children. Attachments and tasks have titles and dates too.
        let spot = if deep.len() > 1 && deep[deep.len() - 2] == "note" { deep.last().map(String::as_str) } else { None };
        let mut text = |s: &str| match spot {
            Some("title") => n.title.push_str(s),
            Some("content") => n.body.push_str(s),
            Some("created") => n.made = stamp(s),
            Some("updated") => n.edit = stamp(s),
            _ => {}
        };
        match e {
            Event::Start(t) => {
                deep.push(t.name().as_ref().to_string());
                if deep.last().is_some_and(|t| t == "note") {
                    n = Note::default();
                }
            }
            Event::Text(t) => text(&t.into_inner()),
            Event::CData(t) => text(&t.into_inner()),
            Event::GeneralRef(t) => text(&entity(&t.into_inner()).map(String::from).unwrap_or_default()),
            Event::End(_) => {
                if deep.pop().is_some_and(|t| t == "note") {
                    let mut m = std::mem::take(&mut n);
                    m.title = m.title.trim().to_string();
                    m.body = headed(&m.title, &plain(&m.body));
                    m.made = if m.made > 0 { m.made } else { m.edit };
                    // Named by date and title, so a later export matches the same note
                    let key = format!("{} {}", m.made, m.title);
                    let k = same.entry(key.clone()).or_default();
                    *k += 1;
                    m.key = if *k > 1 { format!("{key} {k}") } else { key };
                    if !m.body.is_empty() && m.made > 0 {
                        out.push(m);
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    out
}

/* ---------- Notes read straight from an app ---------- */

/// The file Windows Sticky Notes keeps its text in
pub fn sticky_at() -> Option<PathBuf> {
    let local = match std::env::var_os("KEEPSKIP_HOME") {
        Some(h) => PathBuf::from(h).join("AppData").join("Local"),
        None => PathBuf::from(std::env::var_os("LOCALAPPDATA")?),
    };
    Some(local.join("Packages/Microsoft.MicrosoftStickyNotes_8wekyb3d8bbwe/LocalState/plum.sqlite")).filter(|p| p.is_file())
}

/// Reads a temporary copy and deletes it, so the running app isn't disturbed
pub fn sticky(at: &Path, tmp: &Path) -> Option<Vec<Note>> {
    let copy = tmp.join(format!("sticky-{}.sqlite", std::process::id()));
    let side = |p: &Path, s: &str| PathBuf::from(format!("{}{s}", p.display()));
    fs::create_dir_all(tmp).ok()?;
    fs::copy(at, &copy).ok()?;
    if side(at, "-wal").is_file() {
        fs::copy(side(at, "-wal"), side(&copy, "-wal")).ok()?;
    }
    let read = || -> rusqlite::Result<Vec<Note>> {
        let db = Connection::open_with_flags(&copy, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        let mut q = db.prepare("select * from Note")?;
        let at = |n: &str| q.column_names().position(|c| c.eq_ignore_ascii_case(n));
        let (id, text, made, edit, gone) = (at("Id"), at("Text"), at("CreatedAt"), at("UpdatedAt"), at("DeletedAt"));
        let (Some(id), Some(text), Some(made)) = (id, text, made) else { return Ok(Vec::new()) };
        // 100-nanosecond ticks since year 1
        let time = |r: &rusqlite::Row, i: Option<usize>| i.and_then(|i| r.get::<_, Option<i64>>(i).ok().flatten()).filter(|t| *t > 0).map(|t| scan::wall((t - 621_355_968_000_000_000) / 10_000)).unwrap_or(0);
        let mut out = Vec::new();
        let mut rows = q.query([])?;
        while let Some(r) = rows.next()? {
            if time(r, gone) != 0 {
                continue;
            }
            let body = tidy(&stuck(&r.get::<_, Option<String>>(text)?.unwrap_or_default()));
            let made = time(r, Some(made));
            if !body.is_empty() && made > 0 {
                out.push(Note { key: r.get::<_, String>(id)?, title: String::new(), body, made, edit: time(r, edit) });
            }
        }
        Ok(out)
    };
    let out = read().ok();
    for f in [copy.clone(), side(&copy, "-wal"), side(&copy, "-shm")] {
        let _ = fs::remove_file(f);
    }
    out
}

/// Strips the per-line ids and the bold and italic marks
fn stuck(s: &str) -> String {
    const MARK: &[&str] = &["ulnone", "strike0", "strike", "ul0", "ul", "b0", "b", "i0", "i"];
    let mut o = String::new();
    for l in s.lines() {
        let mut l = match l.strip_prefix("\\id=") { Some(r) => r.split_once(' ').map(|x| x.1).unwrap_or(""), None => l };
        while let Some((a, r)) = l.split_once('\\') {
            o.push_str(a);
            l = match MARK.iter().find_map(|m| r.strip_prefix(m).filter(|r| !r.starts_with(|c: char| c.is_ascii_alphanumeric()))) {
                Some(r) => r.strip_prefix(' ').unwrap_or(r),
                None => {
                    o.push('\\');
                    r
                }
            };
        }
        o.push_str(l);
        o.push('\n');
    }
    o
}

/// Takes the list from Apple Notes: [id, title, created, edited, text]
#[cfg_attr(windows, allow(dead_code))]
pub fn apple(json: &str) -> Option<Vec<Note>> {
    let l: Vec<(String, String, i64, i64, String)> = serde_json::from_str(json).ok()?;
    Some(l.into_iter().filter_map(|(key, title, made, edit, body)| {
        let body = headed(&title, &body.replace('\u{fffc}', "")); // Where an attached image was
        (!body.is_empty() && made > 0).then(|| Note { key, title: title.trim().to_string(), body, made: scan::wall(made), edit: scan::wall(edit) })
    }).collect())
}

/// Vaults registered with Obsidian
pub fn vaults() -> Vec<PathBuf> {
    let base = match std::env::var_os("KEEPSKIP_HOME") {
        Some(h) => Some(PathBuf::from(h).join(if cfg!(windows) { "AppData/Roaming" } else { "Library/Application Support" })),
        None if cfg!(windows) => std::env::var_os("APPDATA").map(PathBuf::from),
        None => std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support")),
    };
    let list = || -> Option<Value> { serde_json::from_reader(File::open(base?.join("obsidian").join("obsidian.json")).ok()?).ok() };
    let mut l: Vec<PathBuf> = list().and_then(|v| Some(v["vaults"].as_object()?.values().filter_map(|v| v["path"].as_str().map(PathBuf::from)).collect())).unwrap_or_default();
    l.retain(|p| p.is_dir());
    l.sort();
    l
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(t: i64) -> String {
        DateTime::from_timestamp_millis(t).unwrap().format("%Y-%m-%d %H:%M:%S").to_string()
    }

    fn utc(s: &str) -> i64 {
        scan::wall(DateTime::parse_from_rfc3339(s).unwrap().timestamp_millis())
    }

    #[test]
    fn dates_in_notes() {
        let show = |s: &str| when(s).map(|(t, x)| (day(t), x));
        assert_eq!(show("2025-07-19 08:12"), Some(("2025-07-19 08:12:00".into(), true)));
        assert_eq!(show("\"2025/07/19\""), Some(("2025-07-19 00:00:00".into(), false)));
        assert_eq!(show("July 19, 2025 8:12 PM"), Some(("2025-07-19 20:12:00".into(), true)));
        assert_eq!(show("2025년 7월 19일 오후 8:12"), Some(("2025-07-19 20:12:00".into(), true)));
        assert_eq!(show("[[2025-07-19]]"), Some(("2025-07-19 00:00:00".into(), false)));
        assert_eq!(when("2025-07-19T08:12:05.000Z"), Some((utc("2025-07-19T08:12:05Z"), true)));
        assert_eq!(show("Lisbon"), None);
    }

    #[test]
    fn plain_text() {
        assert_eq!(tidy(&plain("<en-note><div>Milk &amp; eggs</div><div><br/></div><div><b>Bread</b> &#49;</div></en-note>")), "Milk & eggs\n\nBread 1");
        assert_eq!(tidy(&plain("<div><en-todo checked=\"true\"/>Buy tickets</div><div><en-todo/>Pack</div>")), "- [x] Buy tickets\n- [ ] Pack");
        assert_eq!(tidy(&plain("<ul style=\"--en-todo:true;\"><li style=\"--en-checked:true;\"><div>One</div></li><li><div>Two</div></li></ul>End")), "- [x] One\n- Two\nEnd");
        assert_eq!(tidy(&plain("a <b & c")), "a");
        assert_eq!(stuck("\\id=0a1b-2c First line\n\\id=33 \\b bold\\b0  next C:\\tools"), "First line\nbold next C:\\tools\n");
    }

    #[test]
    fn exported_files() {
        let dir = std::env::temp_dir().join(format!("keepskip-notes-{}", std::process::id()));
        fs::create_dir_all(dir.join("Keep")).unwrap();
        let put = |n: &str, s: &str| {
            fs::write(dir.join(n), s).unwrap();
            dir.join(n).to_str().unwrap().to_string()
        };

        let e = put("a.enex", r#"<?xml version="1.0" encoding="UTF-8"?><!DOCTYPE en-export SYSTEM "http://xml.evernote.com/pub/evernote-export4.dtd">
<en-export><note><title>Lisbon &amp; Sintra</title><created>20250719T081205Z</created><updated>20250813T010000Z</updated><note-attributes><source>x</source></note-attributes>
<content><![CDATA[<?xml version="1.0"?><!DOCTYPE en-note SYSTEM "enml2.dtd"><en-note><div>Tram at 9</div><en-media type="image/png" hash="a"/></en-note>]]></content>
<resource><data encoding="base64">QUJD</data><resource-attributes><title>picture</title></resource-attributes></resource></note>
<note><title>Empty note</title><created>20250101T000000Z</created><content><![CDATA[<en-note/>]]></content></note></en-export>"#);
        let l = enex(Path::new(&e));
        assert_eq!(l.len(), 2);
        assert_eq!((l[0].title.as_str(), l[0].body.as_str()), ("Lisbon & Sintra", "Lisbon & Sintra\n\nTram at 9"));
        assert_eq!((l[0].made, l[0].edit), (utc("2025-07-19T08:12:05Z"), utc("2025-08-13T01:00:00Z")));
        assert_eq!(l[1].body, "Empty note");

        let k = put("Keep/Groceries.json", r#"{"title":"Groceries","listContent":[{"text":"Milk","isChecked":true},{"text":"Eggs","isChecked":false}],"isTrashed":false,"createdTimestampUsec":1752912725000000,"userEditedTimestampUsec":1752912825000000}"#);
        assert!(in_keep(&k));
        let n = keep(&k).unwrap();
        assert_eq!((n.body.as_str(), n.made), ("Groceries\n\n- [x] Milk\n- [ ] Eggs", utc("2025-07-19T08:12:05Z")));
        assert!(keep(&put("Keep/deleted.json", r#"{"title":"a","textContent":"b","isTrashed":true,"userEditedTimestampUsec":1752912825000000}"#)).is_none());
        assert!(keep(&put("Keep/other.json", r#"{"a":1}"#)).is_none());

        let m = put("Meeting 0123456789abcdef0123456789abcdef.md", "# Meeting\n\nCreated: July 19, 2025 8:12 AM\nTags: work\n\nBy next week: draft");
        assert!(notion(&m) && !notion("a/Meeting.md"));
        let p = page(&m).unwrap();
        assert_eq!((day(p.made.unwrap().0).as_str(), p.body.as_str()), ("2025-07-19 08:12:00", "# Meeting\n\nTags: work\n\nBy next week: draft"));

        let long = "가".repeat(5000);
        let p = page(&put("a.md", &format!("---\r\ntitle: a\r\ncreated: 2024-02-29\r\nupdated: 2024-03-01T10:00\r\n---\r\n# Title\r\n{long}"))).unwrap();
        assert_eq!((day(p.made.unwrap().0).as_str(), day(p.edit.unwrap()).as_str()), ("2024-02-29 00:00:00", "2024-03-01 10:00:00"));
        assert_eq!(p.body, format!("# Title\n{long}"));

        let at = dir.join("plum.sqlite");
        let db = Connection::open(&at).unwrap();
        db.execute_batch("create table Note (Text varchar, Id varchar primary key, CreatedAt bigint, UpdatedAt bigint, DeletedAt bigint);
            insert into Note values ('\\id=1 Call back', 'n1', 638885095250000000, 638885095260000000, null), ('\\id=2 deleted', 'n2', 638885095250000000, 0, 638885095250000000);").unwrap();
        let l = sticky(&at, &dir.join("tmp")).unwrap();
        assert_eq!((l.len(), l[0].body.as_str(), l[0].made), (1, "Call back", utc("2025-07-19T08:12:05Z")));
        assert_eq!(fs::read_dir(dir.join("tmp")).unwrap().count(), 0);
        drop(db);

        let l = apple(r#"[["x-coredata://1","Lisbon",1752912725000,1752912825000,"Lisbon\nTram\n"],["x-coredata://2","",0,0,""]]"#).unwrap();
        assert_eq!((l.len(), l[0].body.as_str()), (1, "Lisbon\nTram"));
        fs::remove_dir_all(&dir).unwrap();
    }
}

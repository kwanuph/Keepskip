//! The index. Nothing is ever written to the originals, only to this one file.

use crate::scan::{self, Found, Meta, Walk};
use crate::{Keep, albums, files, guard, library, look, notes, os, pics};
use rayon::prelude::*;
use rusqlite::{Connection, OptionalExtension, Result as Sql, params};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

pub const TABLES: &str = "
create table if not exists source (id integer primary key, path text not null unique, name text not null, root integer not null default 0);
create table if not exists file (
  id integer primary key, source integer not null, path text not null unique, size integer not null, mtime integer not null,
  kind text not null, t integer not null, exact integer not null, w integer not null, h integer not null, lat real, lon real, secs real, body text,
  cloud integer not null default 0, hash text, lost integer not null default 0,
  twin integer, mate integer, lead integer,
  bin integer not null default 0, later integer not null default 0, hide integer not null default 0);
create index if not exists file_size on file (size);
create index if not exists file_hash on file (hash) where hash is not null;
create index if not exists file_twin on file (twin) where twin is not null;
create index if not exists file_mate on file (mate) where mate is not null;
create index if not exists file_lead on file (lead) where lead is not null;
create table if not exists folder (id integer primary key, name text not null);
create table if not exists member (file integer not null, folder integer not null, seq integer not null, primary key (file, folder));
create table if not exists job (id integer primary key, batch integer not null, kind text not null, file integer not null, src text not null, dst text, state text not null, made text, at integer not null);
create table if not exists setting (key text primary key, value text not null);
create table if not exists seen (file integer primary key, stamp integer not null, gist integer not null, sharp real not null, gray blob not null);
create table if not exists album (folder integer primary key, lib text not null unique, name text not null);
create table if not exists placed (folder integer not null, file integer not null, primary key (folder, file));
create table if not exists via (file integer primary key, lib text not null, name text not null);
create table if not exists pass (path text primary key, data blob not null);
";
const MORE: &str = "
alter table file add column edit integer;
alter table file add column title text;
alter table file add column part text;
alter table file add column rule integer not null default 1;
create table vault (path text primary key, source integer not null);
";
const ASIDE: &str = "
create table aside (path text primary key, source integer not null, why text not null);
update file set hide = 2 where hide = 0 and kind in ('photo', 'shot') and w between 1 and 128 and h between 1 and 128 and id not in (select file from member);
";
const REAL: &str = "
alter table folder add column path text;
alter table folder add column made integer not null default 0;
alter table folder add column own integer not null default 0;
alter table file add column home text;
";
// folder: path is the real folder on disk, made says Keepskip created it, own says every file found inside counts as sorted into it. Folders from before version 5 have no path until the user moves their files.
// home: where a file was before Keepskip moved it, so it can go back
// edit: when a note was edited, title: shown instead of the file name, part: which of several notes in one place, rule: the rules it was read with, vault: an Obsidian vault inside the source, aside: a folder left out because a program or project uses it, look: what a photo looks like in 64 bits, for finding similar shots, hide: 1 if removed from Keepskip by hand, 2 if it's only an icon
// member: folder 0 holds files the user chose to leave as they are
// seen: what a photo looks like, for automatic sorting. It can always be made again.
// album, placed, via: iPhone only, see albums.rs
// pass: iPhone only, what opens a folder from the Files app again
// twin: the lead of identical files, mate: the lead of files that travel together (Live Photo video, RAW), lead: the lead of a burst

/// Raise this when we start reading something new from files. Files already indexed are read again next time.
const RULE: i64 = 2;
/// Layout of the index file
const VERSION: i64 = 5;

pub fn open(path: &Path) -> Sql<Connection> {
    let mut db = Connection::open(path)?;
    db.pragma_update(None, "journal_mode", "WAL")?;
    let tx = db.transaction()?;
    tx.execute_batch(TABLES)?;
    let was = tx.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))?;
    if was < VERSION {
        if was < 2 {
            tx.execute_batch(MORE)?;
        }
        if was < 3 {
            tx.execute_batch(ASIDE)?;
        }
        if was < 4 {
            tx.execute_batch("alter table file add column look integer")?;
        }
        tx.execute_batch(REAL)?;
        adopt(&tx)?;
        tx.pragma_update(None, "user_version", VERSION)?;
    }
    tx.commit()?;
    Ok(db)
}

pub fn get(db: &Connection, key: &str) -> Option<String> {
    db.query_row("select value from setting where key = ?", [key], |r| r.get(0)).optional().ok().flatten()
}

pub fn set(db: &Connection, key: &str, value: &str) -> Sql<usize> {
    db.execute("insert into setting values (?, ?) on conflict (key) do update set value = excluded.value", [key, value])
}

pub fn settings(db: &Connection) -> Sql<std::collections::BTreeMap<String, String>> {
    db.prepare("select key, value from setting")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect()
}

/* ---------- Backup ---------- */

const KEPT: [&str; 8] = ["source", "file", "folder", "member", "job", "setting", "vault", "aside"];

/// Copies the index into one file. It's named only once complete, so stopping halfway leaves the previous backup intact.
pub fn backup(keep: &Keep, to: &Path) -> Result<(), String> {
    let _one = keep.turn();
    let tmp = to.with_extension("keepskip-part");
    let _ = fs::remove_file(&tmp);
    let made = keep.db.lock().unwrap().execute("vacuum into ?", [tmp.to_str().ok_or("off")?]).map_err(|e| e.to_string()).and_then(|_| fs::rename(&tmp, to).map_err(|e| e.to_string()));
    if made.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    made
}

/// Restores a backup. Works from a copy and keeps settings that only suit this computer, like the window size.
pub fn restore(keep: &Keep, from: &Path) -> Result<(), String> {
    let _one = keep.turn();
    let text = |e: rusqlite::Error| e.to_string();
    let mut db = keep.db.lock().unwrap();
    let tmp = PathBuf::from(db.path().ok_or("off")?).with_extension("restore");
    fs::copy(from, &tmp).map_err(|e| e.to_string())?;
    let done = (|| {
        {
            let old = Connection::open_with_flags(&tmp, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(text)?;
            let n: i64 = old.query_row("select count(*) from sqlite_master where type = 'table' and name in ('source', 'file', 'folder', 'member', 'job', 'setting')", [], |r| r.get(0)).map_err(text)?;
            let ver: i64 = old.pragma_query_value(None, "user_version", |r| r.get(0)).map_err(text)?;
            let fine: String = old.query_row("pragma quick_check(1)", [], |r| r.get(0)).map_err(text)?;
            if n < 6 || ver > VERSION || fine != "ok" {
                return Err("bad".to_string());
            }
        }
        open(&tmp).map_err(text)?.pragma_update(None, "journal_mode", "DELETE").map_err(text)?;
        db.execute("attach ? as old", [tmp.to_str().ok_or("off")?]).map_err(text)?;
        let swap = (|| {
            let tx = db.transaction()?;
            for t in KEPT {
                let cols = tx.prepare(&format!("select name from pragma_table_info('{t}')"))?.query_map([], |r| r.get::<_, String>(0))?.collect::<Sql<Vec<_>>>()?.join(", ");
                let (gone, come) = if t == "setting" { ("where key not in ('window', 'web')", "where key not in ('window', 'web')") } else { ("", "") };
                tx.execute(&format!("delete from main.{t} {gone}"), [])?;
                tx.execute(&format!("insert into main.{t} ({cols}) select {cols} from old.{t} {come}"), [])?;
            }
            tx.execute("delete from main.seen", [])?;
            tx.commit()
        })();
        let _ = db.execute("detach old", []);
        swap.map_err(text)
    })();
    for end in ["restore", "restore-wal", "restore-shm"] {
        let _ = fs::remove_file(tmp.with_extension(end));
    }
    if done.is_ok() {
        // File ids now point to different files, so the thumbnails have to be rebuilt
        pics::sweep(&keep.cache);
        keep.nobin.lock().unwrap().clear();
    }
    done
}

/* ---------- Reading ---------- */

#[derive(Serialize)]
pub struct Source {
    pub id: i64,
    pub name: String,
    pub path: String,
    /// Whether this is the folder sorted files are moved into
    pub root: bool,
    pub online: bool,
    /// Whether this drive has a Recycle Bin
    pub bin: bool,
    pub cloud: Option<&'static str>,
    /// For a photo library, whether the user allowed all of it
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all: Option<bool>,
    /// The app's name if the folder belongs to a notes app. Deleting leaves the original in that app.
    pub app: Option<&'static str>,
}

pub fn cloud_of(path: &Path) -> Option<&'static str> {
    os::clouds().into_iter().chain(os::synced()).find(|(_, d)| path.starts_with(d)).map(|(n, _)| n)
}

pub fn sources(db: &Connection) -> Sql<Vec<Source>> {
    db.prepare("select id, name, path, root from source order by id")?.query_map([], |r| {
        let path: String = r.get(2)?;
        let p = Path::new(&path);
        let app = notes::app_of(&path);
        let photos = path == pics::LIBRARY;
        let online = if app.is_some() { path == notes::APPLE || notes::sticky_at().is_some() } else if photos { library::allowed() } else { p.is_dir() };
        Ok(Source { id: r.get(0)?, name: r.get(1)?, root: r.get(3)?, online, bin: photos || app.is_none() && os::has_bin(p), cloud: cloud_of(p), all: photos.then(library::full), app: app.or_else(|| p.join(".obsidian").is_dir().then_some("Obsidian")), path })
    })?.collect()
}

#[derive(Serialize)]
pub struct Spot {
    f: i64,
    s: i64,
    n: String,
    d: String,
    c: bool,
    /// The app this note came from. Deleting leaves it there.
    #[serde(skip_serializing_if = "Option::is_none")]
    a: Option<&'static str>,
    /// The folder it's in on disk, if that's one of the user's folders
    #[serde(skip_serializing_if = "Option::is_none")]
    g: Option<i64>,
    /// Where it was before Keepskip moved it
    #[serde(skip_serializing_if = "Option::is_none")]
    h: Option<String>,
}

/// What it takes to describe where files are
pub struct Spots {
    src: HashMap<i64, String>,
    vaults: Vec<PathBuf>,
    at: Where,
    /// Photos an app saved to its own album, with the name of that album
    via: HashMap<i64, String>,
}

impl Spots {
    pub fn new(db: &Connection) -> Sql<Self> {
        let src = db.prepare("select id, path from source")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Sql<_>>()?;
        let vaults = db.prepare("select path from vault")?.query_map([], |r| Ok(PathBuf::from(r.get::<_, String>(0)?)))?.collect::<Sql<_>>()?;
        let via = db.prepare("select file, name from via")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Sql<_>>()?;
        Ok(Self { src, vaults, at: Where::new(db)?, via })
    }

    /// Reads one row of `COLS`, starting at column `i`
    fn row(&self, r: &rusqlite::Row, i: usize) -> Sql<Spot> {
        let (f, s, path, c, title, part, h): (i64, i64, String, bool, Option<String>, Option<String>, Option<String>) = (r.get(i)?, r.get(i + 1)?, r.get(i + 2)?, r.get(i + 3)?, r.get(i + 4)?, r.get(i + 5)?, r.get(i + 6)?);
        let root = self.src.get(&s).map(String::as_str).unwrap_or("");
        let from = notes::app_of(root);
        let whole = part.as_ref().and_then(|k| path.strip_suffix(k.as_str())?.strip_suffix('|')).unwrap_or(&path);
        let p = Path::new(whole);
        let a = if from.is_some() { from } else if part.is_some() { Some("Evernote") } else if scan::ext(whole) == "json" { Some("Google Keep") } else if notes::notion(whole) { Some("Notion") } else { self.vaults.iter().any(|v| p.starts_with(v)).then_some("Obsidian") };
        // A file with several notes appears as a folder
        let photo = pics::asset(p).is_some(); // In the photo library, which has no folders or paths. The album of the app that saved it says where it came from.
        let d = if photo { Path::new(self.via.get(&f).map_or("", String::as_str)) } else if from.is_some() { Path::new("") } else if part.is_some() { p } else { p.parent().unwrap_or(p) };
        let d = d.strip_prefix(root).unwrap_or(d);
        let n = title.or_else(|| (part.is_some() || photo).then(String::new)).unwrap_or_else(|| scan::joined(&p.file_name().unwrap_or_default().to_string_lossy()));
        Ok(Spot { f, s, n, d: scan::joined(&d.to_string_lossy()), c, a, g: self.at.of(whole).map(|g| g.0), h })
    }

    pub fn of(&self, db: &Connection, id: i64) -> Sql<Option<Spot>> {
        db.query_row(&format!("select {COLS} from file where id = ?"), [id], |r| self.row(r, 0)).optional()
    }
}

const COLS: &str = "id, source, path, cloud, title, part, home";

#[derive(Serialize)]
struct Item {
    id: i64,
    k: String,
    t: i64,
    x: bool,
    z: i64,
    w: i64,
    h: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    g: Option<(f64, f64)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sec: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    b: Option<String>,
    /// Whether there's more text. body() reads the rest.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    l: bool,
    /// When the note was edited
    #[serde(skip_serializing_if = "Option::is_none")]
    e: Option<i64>,
    /// Whether this is a screen recording
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    r: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    lost: bool,
    /// When a photo in the library was last edited. Its picture may be another one since then.
    #[serde(skip_serializing_if = "is0")]
    v: i64,
    #[serde(skip_serializing_if = "is0")]
    m: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    lead: Option<i64>,
    #[serde(skip_serializing_if = "is0")]
    bin: i64,
    #[serde(skip_serializing_if = "is0")]
    later: i64,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    fo: Vec<(i64, i64)>,
    sp: Vec<Spot>,
}

fn is0(n: &i64) -> bool {
    *n == 0
}

/// How many characters are sent to the page up front
const HEAD: usize = 2000;

/// Every item, for the page
pub fn items(db: &Connection) -> Sql<String> {
    let spots = Spots::new(db)?;
    let mut fo: HashMap<i64, Vec<(i64, i64)>> = HashMap::new();
    for r in db.prepare("select file, folder, seq from member order by file, seq")?.query_map([], |r| Ok((r.get(0)?, (r.get(1)?, r.get(2)?))))? {
        let (f, m) = r?;
        fo.entry(f).or_default().push(m);
    }
    let mut twins: HashMap<i64, Vec<Spot>> = HashMap::new();
    for r in db.prepare(&format!("select twin, {COLS} from file where twin is not null and lost = 0 order by id"))?.query_map([], |r| Ok((r.get::<_, i64>(0)?, spots.row(r, 1)?)))? {
        let (t, s) = r?;
        twins.entry(t).or_default().push(s);
    }
    let mates: HashMap<i64, i64> = db.prepare("select mate, count(*) from file where mate is not null group by mate")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Sql<_>>()?;
    let list: Vec<Item> = db.prepare(&format!("select id, kind, t, exact, size, w, h, lat, lon, secs, body, lost, lead, bin, later, edit, path, {COLS}, iif(path like 'photos|%', mtime, 0) as ver from file where twin is null and mate is null and hide = 0
        and not (lost = 1 and path like 'photos|%' and (bin > 0 or not exists (select 1 from member where file = file.id and folder <> 0))) order by id"))?.query_map([], |r| {
        let (id, k, path): (i64, String, String) = (r.get(0)?, r.get(1)?, r.get(16)?);
        let title: Option<String> = r.get(21)?;
        let recorded = k == "video" && scan::recorded(title.as_deref().unwrap_or(&path));
        let mut sp = vec![spots.row(r, 17)?];
        sp.extend(twins.remove(&id).unwrap_or_default());
        let g = r.get::<_, Option<f64>>(7)?.zip(r.get(8)?);
        let mut b: Option<String> = r.get(10)?;
        let cut = b.as_ref().and_then(|b| b.char_indices().nth(HEAD)).map(|c| c.0);
        if let (Some(b), Some(n)) = (&mut b, cut) {
            b.truncate(n);
        }
        Ok(Item { id, k, t: r.get(2)?, x: r.get(3)?, z: r.get(4)?, w: r.get(5)?, h: r.get(6)?, g, sec: r.get(9)?, b, l: cut.is_some(), e: r.get(15)?, r: recorded, lost: r.get(11)?, v: r.get("ver")?, m: mates.get(&id).copied().unwrap_or(0), lead: r.get(12)?, bin: r.get(13)?, later: r.get(14)?, fo: fo.remove(&id).unwrap_or_default(), sp })
    })?.collect::<Sql<_>>()?;
    Ok(serde_json::to_string(&list).unwrap_or("[]".into()))
}

/// The full text of one note
pub fn body(db: &Connection, id: i64) -> Sql<Option<String>> {
    db.query_row("select body from file where id = ?", [id], |r| r.get(0)).optional().map(Option::flatten)
}

/// Long notes the page only has part of that contain every search term
pub fn grep(db: &Connection, words: &[String]) -> Sql<Vec<i64>> {
    let mut out = Vec::new();
    for r in db.prepare("select id, body from file where length(body) > ?")?.query_map([HEAD as i64], |r| Ok((r.get(0)?, r.get::<_, String>(1)?)))? {
        let (id, b) = r?;
        let b = b.to_lowercase();
        if words.iter().all(|w| b.contains(w)) {
            out.push(id);
        }
    }
    Ok(out)
}

/// Folders that were left out, with the path inside the source
pub fn aside(db: &Connection) -> Sql<Vec<(i64, String, String)>> {
    db.prepare("select a.source, a.path, a.why, s.path from aside a join source s on s.id = a.source order by a.path")?.query_map([], |r| {
        let (p, root): (String, String) = (r.get(1)?, r.get(3)?);
        Ok((r.get(0)?, scan::joined(&Path::new(&p).strip_prefix(&root).unwrap_or(Path::new(&p)).to_string_lossy()), r.get(2)?))
    })?.collect()
}

/* ---------- Folders ---------- */

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Folder {
    pub id: i64,
    pub name: String,
    /// The real folder. Folders from before version 5 don't have one yet.
    #[serde(default)]
    pub path: Option<String>,
    /// Whether Keepskip created it, so it can be removed again once it's empty
    #[serde(default)]
    pub made: bool,
    /// Whether every file found inside counts as sorted into it
    #[serde(default)]
    pub own: bool,
}

pub fn folders(db: &Connection) -> Sql<Vec<Folder>> {
    db.prepare("select id, name, path, made, own from folder order by id")?.query_map([], |r| Ok(Folder { id: r.get(0)?, name: r.get(1)?, path: r.get(2)?, made: r.get(3)?, own: r.get(4)? }))?.collect()
}

pub fn keep_folder(db: &Connection, f: &Folder) -> Sql<usize> {
    db.execute("insert into folder (id, name, path, made, own) values (?, ?, ?, ?, ?) on conflict (id) do update set name = excluded.name, path = excluded.path, made = excluded.made, own = excluded.own", params![f.id, f.name, f.path, f.made, f.own])
}

/// A path written one way, for comparing. A Mac can store the same name in two forms, and Windows ignores case.
pub fn key(path: &str) -> String {
    let s = scan::joined(path);
    if cfg!(windows) { s.to_lowercase() } else { s }
}

/// Whether `path` is inside `dir`, both written by `key`
fn within(path: &str, dir: &str) -> bool {
    path.len() > dir.len() && path.starts_with(dir) && (dir.ends_with(['/', '\\']) || path[dir.len()..].starts_with(['/', '\\']))
}

/// The real folders, innermost first, to look up which one a file is in
pub struct Where(Vec<(i64, String, bool)>);

impl Where {
    pub fn new(db: &Connection) -> Sql<Self> {
        let mut l: Vec<_> = folders(db)?.into_iter().filter_map(|f| Some((f.id, key(&f.path?), f.own))).collect();
        l.sort_by_key(|f| std::cmp::Reverse(f.1.len()));
        Ok(Self(l))
    }

    /// The folder and whether everything in it counts as sorted
    pub fn of(&self, path: &str) -> Option<(i64, bool)> {
        if self.0.is_empty() {
            return None;
        }
        let p = key(path);
        self.0.iter().find(|f| within(&p, &f.1)).map(|f| (f.0, f.2))
    }
}

/// Files the index knows inside a folder
pub fn inside(db: &Connection, dir: &str) -> Sql<Vec<i64>> {
    let dir = key(dir);
    let mut out = Vec::new();
    for r in db.prepare("select id, path from file where part is null and hide = 0")?.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))? {
        let (id, p) = r?;
        if within(&key(&p), &dir) {
            out.push(id);
        }
    }
    Ok(out)
}

/// A folder now has another path. Updates everything recorded inside it.
pub fn repath(db: &Connection, was: &str, now: &str) -> Sql<()> {
    let dir = key(was);
    for (table, col) in [("file", "path"), ("file", "home"), ("folder", "path"), ("source", "path")] {
        let l: Vec<(i64, String)> = db.prepare(&format!("select rowid, {col} from {table} where {col} is not null"))?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Sql<_>>()?;
        for (id, p) in l {
            let k = key(&p);
            if k != dir && !within(&k, &dir) {
                continue;
            }
            // Count names rather than letters, since the two forms of a path can differ in length
            let rest: PathBuf = Path::new(&p).components().skip(Path::new(was).components().count()).collect();
            let to = if rest.as_os_str().is_empty() { PathBuf::from(now) } else { Path::new(now).join(rest) };
            db.execute(&format!("update {table} set {col} = ? where rowid = ?"), params![to.to_string_lossy(), id])?;
        }
    }
    Ok(())
}

/// Before version 5 a folder was only a name. If everything in one already sits in a real folder with that name, it becomes that folder. The rest wait for the user, because their files would have to move.
fn adopt(db: &Connection) -> Sql<()> {
    let roots: Vec<String> = db.prepare("select path from source where root = 1")?.query_map([], |r| r.get::<_, String>(0))?.map(|p| p.map(|p| key(&p))).collect::<Sql<_>>()?;
    let mut used = HashSet::new();
    for f in folders(db)? {
        let name = key(&files::dir_name(&f.name));
        // Every place each item is in
        let mut l: HashMap<i64, Vec<String>> = HashMap::new();
        for q in ["select m.file, f.path, s.path from member m join file f on f.id = m.file join source s on s.id = f.source where m.folder = ? and f.lost = 0 and f.part is null", "select m.file, f.path, s.path from member m join file f on f.twin = m.file join source s on s.id = f.source where m.folder = ? and f.lost = 0 and f.part is null"] {
            for r in db.prepare(q)?.query_map([f.id], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))? {
                let (id, path, src) = r?;
                if notes::app_of(&src).is_none() {
                    l.entry(id).or_default().push(path);
                }
            }
        }
        let mut dirs: Option<Vec<PathBuf>> = None;
        for paths in l.values() {
            let of: Vec<PathBuf> = paths.iter().flat_map(|p| Path::new(p).ancestors().skip(1).filter(|d| d.file_name().is_some_and(|n| key(&n.to_string_lossy()) == name)).map(Path::to_path_buf).collect::<Vec<_>>()).collect();
            dirs = Some(match dirs {
                None => of,
                Some(d) => d.into_iter().filter(|d| of.contains(d)).collect(),
            });
        }
        let Some(dir) = dirs.unwrap_or_default().into_iter().filter(|d| d.is_dir()).max_by_key(|d| d.as_os_str().len()) else { continue };
        let path = dir.to_string_lossy().into_owned();
        if used.insert(key(&path)) {
            let ours = roots.iter().any(|r| within(&key(&path), r));
            db.execute("update folder set path = ?, made = ?, own = ? where id = ?", params![path, ours, ours, f.id])?;
        }
    }
    Ok(())
}

/// A number later than every choice made so far
fn latest(db: &Connection) -> Sql<i64> {
    db.query_row("select max(coalesce((select max(seq) from member), 0), coalesce((select max(max(bin, abs(later))) from file), 0))", [], |r| r.get(0))
}

/// A file that turned up in another place outside Keepskip belongs to the folder it's in now
fn follow(db: &Connection, at: &Where, id: i64, path: &str) -> Sql<()> {
    let Some((alone, lead, bin)) = db.query_row("select twin is null and mate is null, lead, bin > 0 from file where id = ?", [id], |r| Ok((r.get::<_, bool>(0)?, r.get::<_, Option<i64>>(1)?, r.get::<_, bool>(2)?))).optional()? else { return Ok(()) };
    if !alone || bin {
        return Ok(()); // It goes along with another file, or it's about to be deleted
    }
    let now = at.of(path);
    let was: Option<i64> = db.query_row("select m.folder from member m join folder d on d.id = m.folder where m.file = ? and d.path is not null", [lead.unwrap_or(id)], |r| r.get(0)).optional()?;
    if was == now.map(|n| n.0) || was.is_none() && (lead.is_some() || !now.is_some_and(|n| n.1)) {
        return Ok(());
    }
    db.execute("delete from member where file = ?", [id])?;
    db.execute("update file set lead = null, home = null where id = ?", [id])?;
    if let Some((g, _)) = now {
        db.execute("insert into member values (?, ?, ?)", [id, g, latest(db)? + 1])?;
    }
    Ok(())
}

/* ---------- Saving choices ---------- */

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Change {
    add: Vec<Folder>,
    /// Where files were before they were moved. Empty means they stay where they are now.
    #[serde(default)]
    home: Vec<(i64, String)>,
    drop: Vec<i64>,
    items: Vec<State>,
    set: HashMap<String, String>,
}

#[derive(Deserialize)]
struct State {
    id: i64,
    bin: i64,
    later: i64,
    lead: Option<i64>,
    fo: Vec<(i64, i64)>,
}

pub fn save(db: &mut Connection, c: Change) -> Sql<()> {
    let tx = db.transaction()?;
    for (id, path) in c.home {
        tx.execute("update file set home = nullif(?, '') where id = ?", params![path, id])?;
    }
    for f in &c.add {
        keep_folder(&tx, f)?;
    }
    for mut i in c.items {
        // If it was merged with an identical file in the meantime, write to that one. Skip files that are gone.
        if let Some(main) = tx.query_row("select twin from file where id = ?", [i.id], |r| r.get::<_, Option<i64>>(0)).optional()?.flatten() {
            i.id = main;
        }
        if tx.execute("update file set bin = ?, later = ?, lead = ? where id = ?", params![i.bin, i.later, i.lead, i.id])? == 0 {
            continue;
        }
        tx.execute("delete from member where file = ?", [i.id])?;
        for (f, seq) in i.fo {
            tx.execute("insert or replace into member values (?, ?, ?)", [i.id, f, seq])?;
        }
    }
    for id in c.drop {
        tx.execute("delete from member where folder = ?", [id])?;
        tx.execute("delete from folder where id = ?", [id])?;
    }
    for (k, v) in c.set {
        set(&tx, &k, &v)?;
    }
    tx.commit()
}

/* ---------- Reading folders ---------- */

struct Row {
    id: i64,
    source: i64,
    size: i64,
    mtime: i64,
    cloud: bool,
    lost: bool,
    part: Option<String>,
    rule: i64,
}

/// A source is at another path now. Its files keep what was chosen for them.
#[cfg_attr(not(any(target_os = "ios", test)), allow(dead_code))]
pub fn moved(db: &mut Connection, from: &str, to: &str) -> Sql<()> {
    let tx = db.transaction()?;
    tx.execute("update or replace source set path = ?2 where path = ?1", [from, to])?;
    for t in ["file", "vault", "aside"] {
        tx.execute(&format!("update or replace {t} set path = ?2 || substr(path, length(?1) + 1) where path = ?1 or substr(path, 1, length(?1) + 1) = ?1 || '/'"), [from, to])?;
    }
    tx.commit()
}

/// Whether a file, or a photo in the library, still exists
pub fn there(path: &Path) -> bool {
    pics::asset(path).map_or_else(|| fs::symlink_metadata(path).is_ok(), |id| library::there(&id))
}

pub struct Read {
    pub fresh: usize,
    pub gone: usize,
    /// Whether folders changed because albums did in the Photos app
    pub albums: bool,
}

/// A note read straight from an app
fn entries(keep: &Keep, app: &str) -> Result<Vec<Found>, String> {
    let list = if app == notes::STICKY { notes::sticky(&notes::sticky_at().ok_or("off")?, &keep.cache).ok_or("off")? } else { notes::apple(&os::apple_notes(&keep.stop)?).ok_or("off")? };
    Ok(list.into_iter().map(|n| Found { path: format!("{app}|{}", n.key), size: n.body.len() as i64, mtime: n.edit, born: n.made, kind: "memo", cloud: false, note: Some(n) }).collect())
}

/// Reads one source and brings the index up to date with new, changed and missing files. `tell` gets the step (0 looking through folders, 1 reading new files, 2 comparing files of the same size), how many so far, out of how many if known, and how much of the step is done.
/// Step 3 isn't a step: a few times a second it names a picture that was just read, so it can be shown. It gets the number to ask for the picture by (see `find` in lib.rs) and the kind, in KINDS order.
/// A `quiet` read returns "later" as soon as a delete or move is waiting.
pub fn read(keep: &Keep, source: i64, quiet: bool, tell: &(dyn Fn(u8, usize, usize, f64) + Sync)) -> Result<Read, String> {
    let _one = keep.reading.lock().unwrap(); // Don't read two folders at once
    let fail = |e: rusqlite::Error| e.to_string();
    let (root, other, known, want) = {
        let db = keep.db.lock().unwrap();
        let all: Vec<(i64, String, bool)> = db.prepare("select id, path, root from source").map_err(fail)?.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).map_err(fail)?.collect::<Sql<_>>().map_err(fail)?;
        let (_, root, keepdir) = all.iter().find(|s| s.0 == source).cloned().ok_or("off")?;
        let other: Vec<PathBuf> = all.iter().filter(|s| s.0 != source).map(|s| PathBuf::from(&s.1)).collect();
        let known: HashMap<String, Row> = db.prepare("select path, id, source, size, mtime, cloud, lost, part, rule from file").map_err(fail)?
            .query_map([], |r| Ok((r.get(0)?, Row { id: r.get(1)?, source: r.get(2)?, size: r.get(3)?, mtime: r.get(4)?, cloud: r.get(5)?, lost: r.get(6)?, part: r.get(7)?, rule: r.get(8)? }))).map_err(fail)?.collect::<Sql<_>>().map_err(fail)?;
        // In a folder that was only added to put files in, don't look for new ones, only check that the known ones are intact. Folders Keepskip made are the exception: whatever is in them belongs there.
        let ours = Where::new(&db).map_err(fail)?.0.iter().any(|f| f.2 && f.1 == key(&root));
        let want: HashSet<String> = if keepdir && !ours { HashSet::new() } else { get(&db, "picks").unwrap_or_default().split(' ').map(String::from).collect() };
        (PathBuf::from(root), other, known, want)
    };
    let app = root.to_str().filter(|p| notes::app_of(p).is_some());
    let photos = root.as_os_str() == pics::LIBRARY;
    if app.is_none() && !photos && !root.is_dir() {
        return Err("off".into());
    }
    if app.is_none() && !photos && guard::taken(&root) {
        return Err("app".into());
    }
    keep.stop.store(false, Ordering::Relaxed);
    let yields = || quiet && keep.wait.load(Ordering::SeqCst) > 0;
    let stop = || keep.stop.load(Ordering::Relaxed) || yields();
    let ended = || if yields() { "later" } else { "stop" };
    let told = Mutex::new(Instant::now());
    let due = || told.try_lock().is_ok_and(|mut t| t.elapsed().as_millis() > 80 && { *t = Instant::now(); true });
    let mut go = |n, done| {
        if due() {
            tell(0, n, 0, done);
        }
        !stop()
    };
    let walk = if let Some(a) = app { Walk { files: entries(keep, a)?, ..Default::default() } } else if photos { Walk { files: library::list(&|k| want.contains(k), &mut go).map_err(|e| if e == "stop" { ended() } else { e })?, ..Default::default() } } else { scan::walk(&root, &other, &|k| want.contains(k), &mut go).map_err(|e| match e.kind() {
        std::io::ErrorKind::PermissionDenied => "denied",
        std::io::ErrorKind::Interrupted => ended(),
        _ => "off",
    })? };

    let mut seen = HashSet::new();
    let (mut same, mut new) = (Vec::new(), Vec::new());
    let mut found = walk.files;
    for p in walk.packs {
        let head = format!("{}|", p.path);
        let mine: Vec<_> = known.iter().filter(|(k, _)| k.starts_with(&head)).collect();
        // Unchanged files aren't opened again. Files that have become cloud-only keep what was read before.
        if p.cloud || !mine.is_empty() && mine.iter().all(|(_, r)| r.size == p.size && r.mtime == p.mtime && r.rule == RULE) {
            for (k, r) in mine {
                seen.insert(k.clone());
                same.push((r, false));
            }
            continue;
        }
        found.extend(notes::enex(Path::new(&p.path)).into_iter().map(|n| Found { path: format!("{head}{}", n.key), size: p.size, mtime: p.mtime, born: p.born, kind: "memo", cloud: false, note: Some(n) }));
    }
    for f in found {
        seen.insert(f.path.clone());
        match known.get(&f.path) {
            Some(r) if r.size == f.size && r.mtime == f.mtime && r.rule == RULE && !(r.cloud && !f.cloud) => same.push((r, f.cloud)),
            _ => new.push(f),
        }
    }
    // In the index but not seen this time. Check each one before believing it's gone.
    let mut gone: Vec<(&String, &Row)> = known.iter().filter(|(p, r)| r.source == source && !seen.contains(*p)).collect();
    if photos {
        let ids: Vec<String> = gone.iter().filter_map(|(p, _)| pics::asset(Path::new(p))).collect();
        let here = library::here(&ids.iter().map(|i| &i[..]).collect::<Vec<_>>())?;
        gone.retain(|(p, _)| !pics::asset(Path::new(p)).is_some_and(|i| here.contains(&i)));
    } else {
        gone.retain(|(p, _)| !there(Path::new(p)));
    }
    // A photo deleted in the Photos app is gone for good. If the user only stopped allowing it, or the whole library looks empty, it may come back.
    let sure = photos && library::full() && !seen.is_empty();
    // Files indexed before that turn out to belong to a program
    let shut: HashSet<&Path> = walk.aside.iter().map(|(p, _)| p.as_path()).collect();
    let owned: Vec<&Row> = known.iter().filter(|(p, r)| {
        let at = Path::new(p.as_str());
        r.source == source && !seen.contains(*p) && r.part.is_none() && (at.ancestors().skip(1).any(|d| shut.contains(d)) || at.file_name().and_then(|n| n.to_str()).is_some_and(guard::supplied))
    }).map(|x| x.1).collect();
    // Match files that were moved or renamed by size and modified time
    let mut moved = Vec::new();
    new.retain(|f| {
        if known.contains_key(&f.path) || photos {
            return true;
        }
        let part = f.note.as_ref().map(|n| &n.key);
        let Some(i) = gone.iter().position(|(p, r)| r.size == f.size && r.mtime == f.mtime && r.part.as_ref() == part && (part.is_some() || scan::ext(p) == scan::ext(&f.path))) else { return true };
        let (old, r) = gone.swap_remove(i);
        moved.push((r.id, old.clone(), f.path.clone()));
        false
    });

    // Drop the kinds that weren't chosen, after picking out renamed screenshots
    new.par_iter_mut().filter(|f| f.kind == "photo" && !f.cloud && scan::ext(&f.path) == "png").for_each(|f| if scan::screen(&f.path) { f.kind = "shot" });
    new.retain(|f| !matches!(f.kind, "photo" | "shot") || want.contains(f.kind) || known.contains_key(&f.path));

    let shown = Mutex::new((0, Instant::now()));
    let show = |f: &Found, m: &Meta| {
        let Some(kind) = look::KINDS.iter().position(|k| *k == f.kind && !matches!(*k, "memo" | "voice")) else { return };
        if quiet || m.skip || f.cloud || f.note.is_some() || !shown.try_lock().is_ok_and(|mut s| (s.0 < 6 || s.1.elapsed().as_millis() > 280) && { *s = (s.0 + 1, Instant::now()); true }) {
            return;
        }
        let mut list = keep.glance.lock().unwrap();
        list.push((PathBuf::from(&f.path), f.mtime));
        tell(3, list.len(), kind, 0.);
    };
    let (all, n) = (new.len(), AtomicUsize::new(0));
    let one = |f: &Found, m: Meta| {
        show(f, &m);
        let k = n.fetch_add(1, Ordering::Relaxed) + 1;
        if k == all || due() {
            tell(1, k, all, k as f64 / all as f64);
        }
        m
    };
    let metas: Vec<Meta> = if photos {
        new.par_chunks(200).flat_map_iter(|c| {
            let ids: Vec<String> = c.iter().filter_map(|f| pics::asset(Path::new(&f.path))).collect();
            let l = if stop() { Vec::new() } else { library::facts(&ids) };
            c.iter().zip(l.into_iter().chain(std::iter::repeat_with(Meta::default))).map(|(f, m)| one(f, m)).collect::<Vec<_>>()
        }).collect()
    } else {
        new.par_iter().map(|f| if stop() { Meta::default() } else { one(f, scan::meta(f)) }).collect()
    };
    if stop() {
        return Err(ended().into());
    }

    let mut db = keep.db.lock().unwrap();
    let mut write = || -> Sql<Read> {
        let tx = db.transaction()?;
        for (r, cloud) in &same {
            if r.source != source || r.lost || r.cloud != *cloud {
                tx.execute("update file set source = ?, lost = 0, cloud = ? where id = ?", params![source, cloud, r.id])?;
            }
        }
        for (id, _, path) in &moved {
            tx.execute("update file set path = ?, source = ?, lost = 0 where id = ?", params![path, source, id])?;
        }
        renamed(&tx, &moved)?;
        tx.execute("delete from vault where source = ?", [source])?;
        for v in &walk.vaults {
            tx.execute("insert or replace into vault values (?, ?)", params![v.to_string_lossy(), source])?;
        }
        tx.execute("delete from aside where source = ?", [source])?;
        for (p, why) in &walk.aside {
            tx.execute("insert or replace into aside values (?, ?, ?)", params![p.to_string_lossy(), source, why])?;
        }
        let mut lost = 0;
        for r in &owned {
            remove(&tx, r.id)?;
            pics::forget(&keep.cache, r.id, r.mtime);
            lost += 1;
        }
        let (mut ids, mut fresh) = (Vec::new(), 0);
        for (f, m) in new.iter().zip(&metas) {
            if m.skip {
                if let Some(r) = known.get(&f.path) {
                    remove(&tx, r.id)?;
                }
                continue;
            }
            let icon = matches!(f.kind, "photo" | "shot") && (1..=guard::ICON).contains(&m.w) && (1..=guard::ICON).contains(&m.h);
            fresh += !icon as usize;
            let id: i64 = tx.query_row(
                "insert into file (source, path, size, mtime, kind, t, exact, w, h, lat, lon, secs, body, cloud, edit, title, part, rule, hide) values (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                 on conflict (path) do update set source = excluded.source, size = excluded.size, mtime = excluded.mtime, kind = excluded.kind, t = excluded.t, exact = excluded.exact, w = excluded.w, h = excluded.h, lat = excluded.lat, lon = excluded.lon, secs = excluded.secs, body = excluded.body, cloud = excluded.cloud, edit = excluded.edit, title = coalesce(excluded.title, iif(excluded.path like 'photos|%', title, null)), part = excluded.part, rule = excluded.rule, hide = max(hide, excluded.hide), hash = null, lost = 0, twin = null returning id",
                params![source, f.path, f.size, f.mtime, f.kind, m.t, m.exact, m.w, m.h, m.lat, m.lon, m.secs, m.body, f.cloud, m.edit, m.title, f.note.as_ref().map(|n| &n.key), RULE, if icon { 2 } else { 0 }], |r| r.get(0))?;
            if !icon && !known.contains_key(&f.path) {
                ids.push(id);
            }
        }
        for (_, r) in &gone {
            let kept: bool = !sure && (photos || tx.query_row("select exists (select 1 from member where file = ?1 and folder <> 0) and not exists (select 1 from file where twin = ?1)", [r.id], |r| r.get(0))?);
            if kept {
                tx.execute("update file set lost = 1 where id = ?", [r.id])?; // Report the ones in folders whose originals are gone
                lost += !(photos && r.lost) as usize;
                continue;
            } else {
                remove(&tx, r.id)?;
                pics::forget(&keep.cache, r.id, r.mtime);
            }
            lost += 1;
        }
        pair(&tx, &ids)?;
        let at = Where::new(&tx)?;
        if !at.0.is_empty() {
            for (id, _, path) in &moved {
                follow(&tx, &at, *id, path)?;
            }
            for (f, _) in new.iter().zip(&metas).filter(|(f, m)| !m.skip && f.note.is_none() && !known.contains_key(&f.path)) {
                if let Some(id) = tx.query_row("select id from file where path = ? and hide = 0", [&f.path], |r| r.get(0)).optional()? {
                    follow(&tx, &at, id, &f.path)?;
                }
            }
        }
        tx.commit()?;
        Ok(Read { fresh, gone: lost, albums: false })
    };
    let mut out = write().map_err(fail)?;
    drop(db);
    if photos {
        out.albums = albums::pull(keep).map_err(fail)?;
    }
    twins(keep, &yields, &|k, all, done| {
        if done >= 1. || due() {
            tell(2, k, all, done);
        }
    }).map_err(fail)?;
    Ok(out)
}

/// Gives the photos read from the photo library their names, a few at a time. Each comes with whether it's the name of a screen recording.
pub fn names(keep: &Keep, tell: &dyn Fn(Vec<(i64, String, bool)>)) -> Sql<()> {
    let (mut last, mut missed, mut twice) = (0, false, false);
    loop {
        let todo: Vec<(i64, String)> = keep.db.lock().unwrap().prepare("select id, path from file where id > ? and title is null and path like 'photos|%' order by id limit 40")?.query_map([last], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Sql<_>>()?;
        let Some(end) = todo.last() else {
            if !missed || twice {
                return Ok(());
            }
            (last, twice) = (0, true); // The library may have been out of reach for a moment
            continue;
        };
        last = end.0;
        let asked = todo.len();
        let named: Vec<_> = todo.into_iter().filter_map(|(id, path)| library::name(&pics::asset(Path::new(&path))?).map(|n| (id, n))).collect();
        missed |= named.len() < asked;
        let mut db = keep.db.lock().unwrap();
        let tx = db.transaction()?;
        for (id, n) in &named {
            tx.execute("update file set title = ? where id = ?", params![n, id])?;
        }
        tx.commit()?;
        drop(db);
        if named.is_empty() {
            continue;
        }
        tell(named.into_iter().map(|(id, n)| { let r = scan::recorded(&n); (id, n, r) }).collect());
    }
}

/// A folder that was renamed or moved outside Keepskip: its files turned up elsewhere with the same path inside it. `moved` holds each file's id, old path and new path.
fn renamed(db: &Connection, moved: &[(i64, String, String)]) -> Sql<()> {
    for f in folders(db)? {
        let Some(was) = f.path.filter(|p| !Path::new(p).is_dir()) else { continue };
        let n = Path::new(&was).components().count();
        let mut to: HashMap<PathBuf, usize> = HashMap::new();
        for (_, old, new) in moved.iter().filter(|m| within(&key(&m.1), &key(&was))) {
            let rest: PathBuf = Path::new(old).components().skip(n).collect();
            if Path::new(new).ends_with(&rest) {
                let up = Path::new(new).components().count() - rest.components().count();
                *to.entry(Path::new(new).components().take(up).collect()).or_default() += 1;
            }
        }
        let Some((dir, _)) = to.into_iter().max_by_key(|t| t.1) else { continue };
        let last = |p: &Path| scan::joined(&p.file_name().unwrap_or_default().to_string_lossy());
        let name = if key(&files::dir_name(&f.name)) == key(&last(Path::new(&was))) { last(&dir) } else { f.name };
        db.execute("update folder set path = ?, name = ? where id = ?", params![dir.to_string_lossy(), name, f.id])?;
    }
    Ok(())
}

/// Removes one file from the index. If an identical file remains, it takes over the choices.
pub fn remove(db: &Connection, id: i64) -> Sql<()> {
    let next: Option<i64> = db.query_row("select min(id) from file where twin = ?", [id], |r| r.get(0))?;
    if let Some(n) = next {
        db.execute("update or replace member set file = ? where file = ?", [n, id])?;
        db.execute("update file set (bin, later, lead) = (select bin, later, lead from file where id = ?2), twin = null where id = ?1", [n, id])?;
        db.execute("update file set twin = ?1 where twin = ?2 and id <> ?1", [n, id])?;
        db.execute("update file set lead = ?1 where lead = ?2", [n, id])?;
        db.execute("update file set mate = ?1 where mate = ?2", [n, id])?;
    } else if let Some(n) = db.query_row("select min(id) from file where lead = ?", [id], |r| r.get::<_, Option<i64>>(0))? {
        db.execute("update file set lead = nullif(?1, id) where lead = ?2", [n, id])?; // If a burst loses its lead, the next shot takes over
        db.execute("update file set lead = null where id = ?", [n])?;
    }
    db.execute("update file set mate = null where mate = ?", [id])?;
    db.execute("delete from member where file = ?", [id])?;
    db.execute("delete from placed where file = ?", [id])?;
    db.execute("delete from via where file = ?", [id])?;
    db.execute("delete from file where id = ?", [id])?;
    Ok(())
}

/// Removes it from Keepskip only and leaves the original. If an identical file remains, it takes over the choices.
pub fn hide(db: &Connection, id: i64) -> Sql<()> {
    db.execute("create temp table if not exists gone as select * from file limit 0", [])?;
    db.execute("insert into gone select * from file where id = ?", [id])?;
    remove(db, id)?;
    db.execute("insert into file select * from gone", [])?;
    db.execute("delete from gone", [])?;
    db.execute("update file set hide = 1, bin = 0, later = 0, twin = null, mate = null, lead = null where id = ?", [id])?;
    Ok(())
}

/// Removes a source and the files found in it from the index. The originals stay.
pub fn disconnect(db: &mut Connection, source: i64) -> Sql<()> {
    let tx = db.transaction()?;
    let ids: Vec<i64> = tx.prepare("select id from file where source = ?")?.query_map([source], |r| r.get(0))?.collect::<Sql<_>>()?;
    for id in ids {
        remove(&tx, id)?;
    }
    tx.execute("delete from vault where source = ?", [source])?;
    tx.execute("delete from aside where source = ?", [source])?;
    tx.execute("delete from source where id = ?", [source])?;
    tx.commit()
}

/// Groups newly found files into companions and bursts
fn pair(db: &Connection, ids: &[i64]) -> Sql<()> {
    struct F { id: i64, path: String, dir: String, stem: String, ext: String, kind: String, t: i64, mtime: i64, size: i64, exact: bool, w: i64, h: i64 }
    let mut l = Vec::new();
    let mut q = db.prepare("select path, kind, t, mtime, size, exact, w, h from file where id = ? and kind in ('photo', 'video') and path not like 'photos|%'")?; // A photo library keeps companions and bursts together itself
    for id in ids {
        let row = q.query_row([id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?, r.get(7)?))).optional()?;
        let Some((path, kind, t, mtime, size, exact, w, h)) = row else { continue };
        let p = Path::new(&path);
        let part = |o: Option<&std::ffi::OsStr>| o.unwrap_or_default().to_string_lossy().to_lowercase();
        l.push(F { id: *id, path: path.clone(), dir: part(p.parent().map(|p| p.as_os_str())), stem: part(p.file_stem()), ext: part(p.extension()), kind, t, mtime, size, exact, w, h });
    }
    let raw = |f: &F| scan::RAW.contains(&f.ext.as_str());
    let mut by: HashMap<(&str, &str), Vec<&F>> = HashMap::new();
    for f in &l {
        by.entry((&f.dir, &f.stem)).or_default().push(f);
    }
    let live = |f: &F| f.ext == "mov" && f.size < 25 << 20; // The short video of a Live Photo
    let near = |f: &F, t: i64, mtime: i64| (f.t - t).abs() < 10_000 || (f.mtime - mtime).abs() < 10_000;
    let mut follow = HashSet::new();
    // If the photo was indexed earlier and the video or RAW arrived later, look the photo up
    let mut old = db.prepare("select id, path, t, mtime from file where path > ?1 and path < ?1 || char(1114111) and kind = 'photo' and mate is null and id <> ?2")?;
    for g in by.values() {
        let main = g.iter().find(|f| f.kind == "photo" && !raw(f)).map(|f| (f.id, f.t, f.mtime));
        for f in g.iter().filter(|f| raw(f) || live(f)) {
            let main = if main.is_some() { main } else {
                let head = f.path[..f.path.len() - f.ext.len()].to_string();
                old.query_map(params![head, f.id], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?, r.get::<_, i64>(3)?)))?.collect::<Sql<Vec<_>>>()?
                    .into_iter().find(|(_, p, ..)| !scan::RAW.contains(&scan::ext(p).as_str()) && !p[head.len()..].contains(['.', '/', '\\'])).map(|(id, _, t, m)| (id, t, m))
            };
            if let Some((id, ..)) = main.filter(|(id, t, m)| *id != f.id && near(f, *t, *m)) {
                db.execute("update file set mate = ? where id = ?", [id, f.id])?;
                follow.insert(f.id);
            }
        }
    }
    // More than three photos of the same size, in one folder, each within a second of the last, make a burst
    let mut shots: Vec<&F> = l.iter().filter(|f| f.kind == "photo" && f.exact && f.w > 0 && !follow.contains(&f.id)).collect();
    shots.sort_by(|a, b| (&a.dir, a.t, &a.stem).cmp(&(&b.dir, b.t, &b.stem)));
    let mut i = 0;
    while i < shots.len() {
        let mut j = i + 1;
        while j < shots.len() && shots[j].dir == shots[i].dir && shots[j].t - shots[j - 1].t <= 1000 && (shots[j].w, shots[j].h) == (shots[i].w, shots[i].h) {
            j += 1;
        }
        if j - i >= 3 {
            for f in &shots[i + 1..j] {
                db.execute("update file set lead = ? where id = ?", [shots[i].id, f.id])?;
            }
        }
        i = j;
    }
    Ok(())
}

/* ---------- Similar shots ---------- */

struct Shot {
    id: i64,
    path: PathBuf,
    mtime: i64,
    t: i64,
    size: (i64, i64),
    look: Option<i64>,
}

/// How far apart two shots can be, in milliseconds
const APART: i64 = 60_000;

/// Finds photos taken one after another in the same folder that look alike and haven't been sorted yet. Returns the ids of each group, first shot first. Nothing is grouped here; the page does that.
/// Each photo is looked at once, so only groups with a newly read photo come back unless `again`.
pub fn alike(keep: &Keep, again: bool) -> Result<Vec<Vec<i64>>, String> {
    let fail = |e: rusqlite::Error| e.to_string();
    let mut runs: Vec<Vec<Shot>> = Vec::new();
    {
        let db = keep.db.lock().unwrap();
        let mut l = db.prepare("select id, path, mtime, t, w, h, look from file f where kind = 'photo' and exact = 1 and w > 0 and cloud = 0 and lost = 0 and hide = 0 and bin = 0 and twin is null and mate is null and lead is null
             and not exists (select 1 from member where file = f.id) and not exists (select 1 from file where lead = f.id)").map_err(fail)?
            .query_map([], |r| Ok(Shot { id: r.get(0)?, path: PathBuf::from(r.get::<_, String>(1)?), mtime: r.get(2)?, t: r.get(3)?, size: (r.get(4)?, r.get(5)?), look: r.get(6)? })).map_err(fail)?.collect::<Sql<Vec<_>>>().map_err(fail)?;
        l.sort_by(|a, b| (a.path.parent(), a.t, &a.path).cmp(&(b.path.parent(), b.t, &b.path)));
        for s in l {
            match runs.last_mut().and_then(|r| r.last()) {
                Some(p) if p.path.parent() == s.path.parent() && s.t - p.t <= APART && p.size == s.size => runs.last_mut().unwrap().push(s),
                _ => runs.push(vec![s]),
            }
        }
    }
    runs.retain(|r| r.len() > 1 && (again || r.iter().any(|s| s.look.is_none())));
    let (tx, rx) = std::sync::mpsc::channel();
    let mut todo = 0;
    for s in runs.iter().flatten().filter(|s| s.look.is_none()) {
        let (tx, cache, id, mtime, path, size) = (tx.clone(), keep.cache.clone(), s.id, s.mtime, s.path.clone(), s.size);
        todo += 1;
        keep.pool.run(move || {
            let _ = tx.send((id, pics::glance(&cache, id, mtime, &path, false, size).map(|i| pics::gist(&i.0))));
        });
    }
    drop(tx);
    let new: HashMap<i64, i64> = rx.iter().take(todo).filter_map(|(id, g)| Some((id, g?))).collect();
    {
        let mut db = keep.db.lock().unwrap();
        let tx = db.transaction().map_err(fail)?;
        for (id, g) in &new {
            tx.execute("update file set look = ? where id = ?", [g, id]).map_err(fail)?;
        }
        tx.commit().map_err(fail)?;
    }
    let mut out = Vec::new();
    for r in runs {
        let l: Vec<(&Shot, i64)> = r.iter().filter_map(|s| Some((s, s.look.or_else(|| new.get(&s.id).copied())?))).collect();
        let far = |a: i64, b: i64| (a ^ b).count_ones();
        for g in l.chunk_by(|(a, x), (b, y)| far(*x, *y) <= if b.t - a.t <= 10_000 { 12 } else { 8 }) {
            // A long run can drift, so everything also has to resemble the first shot
            let g: Vec<_> = g.iter().take_while(|(_, y)| far(g[0].1, *y) <= 16).map(|x| x.0).collect();
            if g.len() > 1 && (again || g.iter().any(|s| s.look.is_none())) {
                out.push(g.iter().map(|s| s.id).collect());
            }
        }
    }
    Ok(out)
}

/// Compares files of equal size and merges the ones that are identical. Whatever is left when `stop` says so is compared at the next read.
fn twins(keep: &Keep, stop: &(dyn Fn() -> bool + Sync), tell: &(dyn Fn(usize, usize, f64) + Sync)) -> Sql<()> {
    let todo: Vec<(i64, String, i64)> = {
        let db = keep.db.lock().unwrap();
        db.prepare("select id, path, size from file where hash is null and cloud = 0 and lost = 0 and hide = 0 and mate is null and part is null and path not like 'photos|%' and size in (select size from file where cloud = 0 and lost = 0 and hide = 0 and mate is null and part is null group by size having count(*) > 1)")?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<Sql<_>>()?
    };
    let (whole, read, n) = (todo.iter().map(|f| f.2).sum::<i64>().max(1), AtomicUsize::new(0), AtomicUsize::new(0));
    let sums: Vec<(i64, String)> = todo.par_iter().filter_map(|(id, p, size)| {
        let sum = sum_until(Path::new(p), stop);
        let so_far = read.fetch_add(*size as usize, Ordering::Relaxed) + *size as usize;
        tell(n.fetch_add(1, Ordering::Relaxed) + 1, todo.len(), so_far as f64 / whole as f64);
        Some((*id, sum?))
    }).collect();
    // A few at a time, so choices made in the meantime can be saved
    for some in sums.chunks(500) {
        join(&mut keep.db.lock().unwrap(), some)?;
    }
    Ok(())
}

fn join(db: &mut Connection, sums: &[(i64, String)]) -> Sql<()> {
    let tx = db.transaction()?;
    for (id, h) in sums {
        tx.execute("update file set hash = ? where id = ?", params![h, id])?;
        let main: Option<i64> = tx.query_row("select min(id) from file where hash = ? and twin is null and mate is null and lost = 0 and hide = 0 and id <> ?", params![h, id], |r| r.get(0))?;
        // The one with choices already made leads. A newly found file has none.
        let Some(main) = main else { continue };
        let used = |i: i64| tx.query_row("select exists (select 1 from member where file = ?1) or exists (select 1 from file where id = ?1 and (bin > 0 or lead is not null)) or exists (select 1 from file where lead = ?1)", [i], |r| r.get::<_, bool>(0));
        let (a, b) = if used(*id)? && !used(main)? { (*id, main) } else { (main, *id) };
        if used(b)? {
            continue; // If both have been sorted, leave them as they are
        }
        tx.execute("update file set twin = ?1 where id = ?2 or twin = ?2", [a, b])?;
    }
    tx.commit()
}

pub fn sum(p: &Path) -> Option<String> {
    sum_until(p, &|| false)
}

fn sum_until(p: &Path, stop: &dyn Fn() -> bool) -> Option<String> {
    let (mut h, mut f, mut b) = (blake3::Hasher::new(), File::open(p).ok()?, vec![0; 1 << 18]);
    loop {
        if stop() {
            return None;
        }
        match f.read(&mut b).ok()? {
            0 => return Some(h.finalize().to_hex().to_string()),
            n => h.update(&b[..n]),
        };
    }
}

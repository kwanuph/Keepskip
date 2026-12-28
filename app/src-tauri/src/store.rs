//! 정리 기록. 원본에는 아무것도 적지 않고, 이 파일 하나에만 적는다.

use crate::scan::{self, Found, Meta, Walk};
use crate::{Keep, notes, os};
use rayon::prelude::*;
use rusqlite::{Connection, OptionalExtension, Result as Sql, params};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

pub const TABLES: &str = "
create table if not exists source (id integer primary key, path text not null unique, name text not null, root integer not null default 0);
create table if not exists file (
  id integer primary key, source integer not null, path text not null unique, size integer not null, mtime integer not null,
  kind text not null, t integer not null, exact integer not null, w integer not null, h integer not null, lat real, lon real, secs real, body text,
  cloud integer not null default 0, hash text, lost integer not null default 0,
  twin integer, mate integer, lead integer,
  bin integer not null default 0, later integer not null default 0, hide integer not null default 0);
create index if not exists file_size on file (size);
create index if not exists file_twin on file (twin) where twin is not null;
create index if not exists file_mate on file (mate) where mate is not null;
create index if not exists file_lead on file (lead) where lead is not null;
create table if not exists folder (id integer primary key, name text not null);
create table if not exists member (file integer not null, folder integer not null, seq integer not null, primary key (file, folder));
create table if not exists job (id integer primary key, batch integer not null, kind text not null, file integer not null, src text not null, dst text, state text not null, made text, at integer not null);
create table if not exists setting (key text primary key, value text not null);
";
const MORE: &str = "
alter table file add column edit integer;
alter table file add column title text;
alter table file add column part text;
alter table file add column rule integer not null default 1;
create table vault (path text primary key, source integer not null);
";
// edit: 메모를 고친 때, title: 파일 이름 대신 보일 제목, part: 한곳에 든 여러 메모 가운데 하나를 가리키는 이름, rule: 이 파일을 읽은 규칙, vault: 저장 위치 안에 있는 Obsidian 보관함
// twin: 내용이 똑같은 파일의 대표, mate: 함께 다니는 파일(라이브 포토의 동영상, RAW)의 대표, lead: 연사의 대표

/// 파일에서 읽는 내용이 달라지면 올린다. 전에 읽은 파일도 다음에 볼 때 다시 읽는다
const RULE: i64 = 2;

pub fn open(path: &Path) -> Sql<Connection> {
    let mut db = Connection::open(path)?;
    db.pragma_update(None, "journal_mode", "WAL")?;
    let tx = db.transaction()?;
    tx.execute_batch(TABLES)?;
    if tx.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))? < 2 {
        tx.execute_batch(MORE)?;
        tx.pragma_update(None, "user_version", 2)?;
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

/* ---------- 읽기 ---------- */

#[derive(Serialize)]
pub struct Source {
    pub id: i64,
    pub name: String,
    pub path: String,
    /// 정리한 파일을 실제로 옮겨 담는 폴더인지
    pub root: bool,
    pub online: bool,
    /// 이 드라이브에 휴지통이 있는지
    pub bin: bool,
    pub cloud: Option<&'static str>,
    /// 메모 앱이 쓰는 폴더면 그 앱의 이름. 지워도 원래 앱에는 남긴다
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
        let online = if app.is_some() { path == notes::APPLE || notes::sticky_at().is_some() } else { p.is_dir() };
        Ok(Source { id: r.get(0)?, name: r.get(1)?, root: r.get(3)?, online, bin: app.is_none() && os::has_bin(p), cloud: cloud_of(p), app: app.or_else(|| p.join(".obsidian").is_dir().then_some("Obsidian")), path })
    })?.collect()
}

#[derive(Serialize)]
struct Spot {
    f: i64,
    s: i64,
    n: String,
    d: String,
    c: bool,
    /// 이 메모가 있던 앱. 지워도 그 앱에는 남긴다
    #[serde(skip_serializing_if = "Option::is_none")]
    a: Option<&'static str>,
}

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
    /// 글이 더 있는지. 나머지는 body()로 읽는다
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    l: bool,
    /// 메모를 고친 때
    #[serde(skip_serializing_if = "Option::is_none")]
    e: Option<i64>,
    /// 화면을 녹화한 동영상인지
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    r: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    lost: bool,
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

/// 화면에 미리 보내는 글자 수
const HEAD: usize = 2000;

/// 화면에 보낼 항목 전체
pub fn items(db: &Connection) -> Sql<String> {
    let src: HashMap<i64, String> = db.prepare("select id, path from source")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Sql<_>>()?;
    let vaults: Vec<PathBuf> = db.prepare("select path from vault")?.query_map([], |r| Ok(PathBuf::from(r.get::<_, String>(0)?)))?.collect::<Sql<_>>()?;
    let spot = |f: i64, s: i64, path: String, c: bool, title: Option<String>, part: Option<String>| {
        let root = src.get(&s).map(String::as_str).unwrap_or("");
        let from = notes::app_of(root);
        let whole = part.as_ref().and_then(|k| path.strip_suffix(k.as_str())?.strip_suffix('|')).unwrap_or(&path);
        let p = Path::new(whole);
        let a = if from.is_some() { from } else if part.is_some() { Some("Evernote") } else if scan::ext(whole) == "json" { Some("Google Keep") } else if notes::notion(whole) { Some("Notion") } else { vaults.iter().any(|v| p.starts_with(v)).then_some("Obsidian") };
        // 여러 메모가 든 파일은 폴더처럼 보여 준다
        let d = if from.is_some() { Path::new("") } else if part.is_some() { p } else { p.parent().unwrap_or(p) };
        let d = d.strip_prefix(root).unwrap_or(d);
        let n = title.or_else(|| part.is_some().then(String::new)).unwrap_or_else(|| scan::joined(&p.file_name().unwrap_or_default().to_string_lossy()));
        Spot { f, s, n, d: scan::joined(&d.to_string_lossy()), c, a }
    };
    let mut fo: HashMap<i64, Vec<(i64, i64)>> = HashMap::new();
    for r in db.prepare("select file, folder, seq from member order by file, seq")?.query_map([], |r| Ok((r.get(0)?, (r.get(1)?, r.get(2)?))))? {
        let (f, m) = r?;
        fo.entry(f).or_default().push(m);
    }
    let mut twins: HashMap<i64, Vec<Spot>> = HashMap::new();
    for r in db.prepare("select twin, id, source, path, cloud, title, part from file where twin is not null and lost = 0 order by id")?.query_map([], |r| Ok((r.get::<_, i64>(0)?, spot(r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?))))? {
        let (t, s) = r?;
        twins.entry(t).or_default().push(s);
    }
    let mates: HashMap<i64, i64> = db.prepare("select mate, count(*) from file where mate is not null group by mate")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Sql<_>>()?;
    let list: Vec<Item> = db.prepare("select id, kind, t, exact, size, w, h, lat, lon, secs, body, lost, lead, bin, later, source, path, cloud, title, part, edit from file where twin is null and mate is null and hide = 0 order by id")?.query_map([], |r| {
        let (id, k, path): (i64, String, String) = (r.get(0)?, r.get(1)?, r.get(16)?);
        let recorded = k == "video" && scan::recorded(&path);
        let mut sp = vec![spot(id, r.get(15)?, path, r.get(17)?, r.get(18)?, r.get(19)?)];
        sp.extend(twins.remove(&id).unwrap_or_default());
        let g = r.get::<_, Option<f64>>(7)?.zip(r.get(8)?);
        let mut b: Option<String> = r.get(10)?;
        let cut = b.as_ref().and_then(|b| b.char_indices().nth(HEAD)).map(|c| c.0);
        if let (Some(b), Some(n)) = (&mut b, cut) {
            b.truncate(n);
        }
        Ok(Item { id, k, t: r.get(2)?, x: r.get(3)?, z: r.get(4)?, w: r.get(5)?, h: r.get(6)?, g, sec: r.get(9)?, b, l: cut.is_some(), e: r.get(20)?, r: recorded, lost: r.get(11)?, m: mates.get(&id).copied().unwrap_or(0), lead: r.get(12)?, bin: r.get(13)?, later: r.get(14)?, fo: fo.remove(&id).unwrap_or_default(), sp })
    })?.collect::<Sql<_>>()?;
    Ok(serde_json::to_string(&list).unwrap_or("[]".into()))
}

/// 메모 하나의 글 전체
pub fn body(db: &Connection, id: i64) -> Sql<Option<String>> {
    db.query_row("select body from file where id = ?", [id], |r| r.get(0)).optional().map(Option::flatten)
}

/// 화면에 다 보내지 않은 긴 메모에서 찾는 말이 모두 든 것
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

pub fn folders(db: &Connection) -> Sql<Vec<(i64, String)>> {
    db.prepare("select id, name from folder order by id")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect()
}

/* ---------- 정리한 것 적기 ---------- */

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Change {
    add: Vec<(i64, String)>,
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
    for (id, name) in c.add {
        tx.execute("insert into folder values (?, ?) on conflict (id) do update set name = excluded.name", params![id, name])?;
    }
    for mut i in c.items {
        // 그사이 같은 내용의 파일과 하나로 묶였으면 그쪽에 적고, 사라진 파일은 건너뛴다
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

/* ---------- 폴더 훑기 ---------- */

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

pub struct Read {
    pub fresh: usize,
    pub gone: usize,
}

/// 앱에서 바로 읽은 메모
fn entries(keep: &Keep, app: &str) -> Result<Vec<Found>, String> {
    let list = if app == notes::STICKY { notes::sticky(&notes::sticky_at().ok_or("off")?, &keep.cache).ok_or("off")? } else { notes::apple(&os::apple_notes(&keep.stop)?).ok_or("off")? };
    Ok(list.into_iter().map(|n| Found { path: format!("{app}|{}", n.key), size: n.body.len() as i64, mtime: n.edit, born: n.made, kind: "memo", cloud: false, note: Some(n) }).collect())
}

/// 고른 폴더 하나를 읽어 새 파일, 바뀐 파일, 사라진 파일을 기록에 맞춘다
pub fn read(keep: &Keep, source: i64, tell: &(dyn Fn(usize, usize) + Sync)) -> Result<Read, String> {
    let _one = keep.reading.lock().unwrap(); // 두 폴더를 한꺼번에 읽지 않는다
    let fail = |e: rusqlite::Error| e.to_string();
    let (root, other, known, want) = {
        let db = keep.db.lock().unwrap();
        let all: Vec<(i64, String, bool)> = db.prepare("select id, path, root from source").map_err(fail)?.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).map_err(fail)?.collect::<Sql<_>>().map_err(fail)?;
        let (_, root, keepdir) = all.iter().find(|s| s.0 == source).cloned().ok_or("off")?;
        let other: Vec<PathBuf> = all.iter().filter(|s| s.0 != source).map(|s| PathBuf::from(&s.1)).collect();
        let known: HashMap<String, Row> = db.prepare("select path, id, source, size, mtime, cloud, lost, part, rule from file").map_err(fail)?
            .query_map([], |r| Ok((r.get(0)?, Row { id: r.get(1)?, source: r.get(2)?, size: r.get(3)?, mtime: r.get(4)?, cloud: r.get(5)?, lost: r.get(6)?, part: r.get(7)?, rule: r.get(8)? }))).map_err(fail)?.collect::<Sql<_>>().map_err(fail)?;
        // 옮겨 담는 폴더에서는 새 파일을 찾지 않는다. 있던 파일이 그대로인지만 본다
        let want: HashSet<String> = if keepdir { HashSet::new() } else { get(&db, "picks").unwrap_or_default().split(' ').map(String::from).collect() };
        (PathBuf::from(root), other, known, want)
    };
    let app = root.to_str().filter(|p| notes::app_of(p).is_some());
    if app.is_none() && !root.is_dir() {
        return Err("off".into());
    }
    keep.stop.store(false, Ordering::Relaxed);
    let stop = || keep.stop.load(Ordering::Relaxed);
    let mut told = 0;
    let walk = if let Some(a) = app { Walk { files: entries(keep, a)?, ..Default::default() } } else { scan::walk(&root, &other, &|k| want.contains(k), &mut |n| {
        if n >= told + 100 {
            told = n;
            tell(n, 0);
        }
        !stop()
    }).map_err(|e| match e.kind() {
        std::io::ErrorKind::PermissionDenied => "denied",
        std::io::ErrorKind::Interrupted => "stop",
        _ => "off",
    })? };

    let mut seen = HashSet::new();
    let (mut same, mut new) = (Vec::new(), Vec::new());
    let mut found = walk.files;
    for p in walk.packs {
        let head = format!("{}|", p.path);
        let mine: Vec<_> = known.iter().filter(|(k, _)| k.starts_with(&head)).collect();
        // 그대로인 파일은 다시 열지 않는다. 온라인 전용이 된 파일은 전에 읽은 것을 그대로 둔다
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
    // 기록에는 있는데 보이지 않는 파일. 정말 없는지 하나씩 확인한다
    let mut gone: Vec<(&String, &Row)> = known.iter().filter(|(p, r)| r.source == source && !seen.contains(*p) && fs::symlink_metadata(p).is_err()).collect();
    // 다른 곳으로 옮겼거나 이름을 바꾼 파일은 크기와 고친 때로 다시 찾는다
    let mut moved = Vec::new();
    new.retain(|f| {
        if known.contains_key(&f.path) {
            return true;
        }
        let part = f.note.as_ref().map(|n| &n.key);
        let Some(i) = gone.iter().position(|(p, r)| r.size == f.size && r.mtime == f.mtime && r.part.as_ref() == part && (part.is_some() || scan::ext(p) == scan::ext(&f.path))) else { return true };
        moved.push((gone.swap_remove(i).1.id, f.path.clone()));
        false
    });

    // 이름이 바뀐 스크린샷을 가려낸 뒤, 고르지 않은 종류는 뺀다
    new.par_iter_mut().filter(|f| f.kind == "photo" && !f.cloud && scan::ext(&f.path) == "png").for_each(|f| if scan::screen(&f.path) { f.kind = "shot" });
    new.retain(|f| !matches!(f.kind, "photo" | "shot") || want.contains(f.kind) || known.contains_key(&f.path));

    let (all, n) = (new.len(), AtomicUsize::new(0));
    let metas: Vec<Meta> = new.par_iter().map(|f| {
        if stop() {
            return Meta::default();
        }
        let m = scan::meta(f);
        let k = n.fetch_add(1, Ordering::Relaxed) + 1;
        if k.is_multiple_of(50) || k == all {
            tell(k, all);
        }
        m
    }).collect();
    if stop() {
        return Err("stop".into());
    }

    let mut db = keep.db.lock().unwrap();
    let mut write = || -> Sql<Read> {
        let tx = db.transaction()?;
        for (r, cloud) in &same {
            if r.source != source || r.lost || r.cloud != *cloud {
                tx.execute("update file set source = ?, lost = 0, cloud = ? where id = ?", params![source, cloud, r.id])?;
            }
        }
        for (id, path) in &moved {
            tx.execute("update file set path = ?, source = ?, lost = 0 where id = ?", params![path, source, id])?;
        }
        tx.execute("delete from vault where source = ?", [source])?;
        for v in &walk.vaults {
            tx.execute("insert or replace into vault values (?, ?)", params![v.to_string_lossy(), source])?;
        }
        let (mut ids, mut fresh) = (Vec::new(), 0);
        for (f, m) in new.iter().zip(&metas) {
            if m.skip {
                if let Some(r) = known.get(&f.path) {
                    remove(&tx, r.id)?;
                }
                continue;
            }
            fresh += 1;
            let id: i64 = tx.query_row(
                "insert into file (source, path, size, mtime, kind, t, exact, w, h, lat, lon, secs, body, cloud, edit, title, part, rule) values (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                 on conflict (path) do update set source = excluded.source, size = excluded.size, mtime = excluded.mtime, kind = excluded.kind, t = excluded.t, exact = excluded.exact, w = excluded.w, h = excluded.h, lat = excluded.lat, lon = excluded.lon, secs = excluded.secs, body = excluded.body, cloud = excluded.cloud, edit = excluded.edit, title = excluded.title, part = excluded.part, rule = excluded.rule, hash = null, lost = 0, twin = null returning id",
                params![source, f.path, f.size, f.mtime, f.kind, m.t, m.exact, m.w, m.h, m.lat, m.lon, m.secs, m.body, f.cloud, m.edit, m.title, f.note.as_ref().map(|n| &n.key), RULE], |r| r.get(0))?;
            if !known.contains_key(&f.path) {
                ids.push(id);
            }
        }
        let mut lost = 0;
        for (_, r) in &gone {
            let kept: bool = tx.query_row("select exists (select 1 from member where file = ?1) and not exists (select 1 from file where twin = ?1)", [r.id], |r| r.get(0))?;
            if kept {
                tx.execute("update file set lost = 1 where id = ?", [r.id])?; // 폴더에 담아 둔 것은 원본이 없어졌다고 알린다
            } else {
                remove(&tx, r.id)?;
                crate::pics::forget(&keep.cache, r.id, r.mtime);
            }
            lost += 1;
        }
        pair(&tx, &ids)?;
        tx.commit()?;
        Ok(Read { fresh, gone: lost })
    };
    let out = write().map_err(fail)?;
    drop(db);
    twins(keep).map_err(fail)?;
    Ok(out)
}

/// 파일 하나를 기록에서 뺀다. 같은 내용의 파일이 남아 있으면 그쪽이 정리한 것을 이어받는다
pub fn remove(db: &Connection, id: i64) -> Sql<()> {
    let next: Option<i64> = db.query_row("select min(id) from file where twin = ?", [id], |r| r.get(0))?;
    if let Some(n) = next {
        db.execute("update or replace member set file = ? where file = ?", [n, id])?;
        db.execute("update file set (bin, later, lead) = (select bin, later, lead from file where id = ?2), twin = null where id = ?1", [n, id])?;
        db.execute("update file set twin = ?1 where twin = ?2 and id <> ?1", [n, id])?;
        db.execute("update file set lead = ?1 where lead = ?2", [n, id])?;
        db.execute("update file set mate = ?1 where mate = ?2", [n, id])?;
    } else if let Some(n) = db.query_row("select min(id) from file where lead = ?", [id], |r| r.get::<_, Option<i64>>(0))? {
        db.execute("update file set lead = nullif(?1, id) where lead = ?2", [n, id])?; // 연사의 대표가 없어지면 다음 장면이 대표가 된다
        db.execute("update file set lead = null where id = ?", [n])?;
    }
    db.execute("update file set mate = null where mate = ?", [id])?;
    db.execute("delete from member where file = ?", [id])?;
    db.execute("delete from file where id = ?", [id])?;
    Ok(())
}

/// 원본을 두고 Keepskip에서만 뺀다. 같은 내용의 파일이 남아 있으면 그쪽이 정리한 것을 이어받는다
pub fn hide(db: &Connection, id: i64) -> Sql<()> {
    db.execute("create temp table if not exists gone as select * from file limit 0", [])?;
    db.execute("insert into gone select * from file where id = ?", [id])?;
    remove(db, id)?;
    db.execute("insert into file select * from gone", [])?;
    db.execute("delete from gone", [])?;
    db.execute("update file set hide = 1, bin = 0, later = 0, twin = null, mate = null, lead = null where id = ?", [id])?;
    Ok(())
}

/// 저장 위치를 빼고, 거기서 찾은 파일을 기록에서 지운다. 원본은 그대로 둔다
pub fn disconnect(db: &mut Connection, source: i64) -> Sql<()> {
    let tx = db.transaction()?;
    let ids: Vec<i64> = tx.prepare("select id from file where source = ?")?.query_map([source], |r| r.get(0))?.collect::<Sql<_>>()?;
    for id in ids {
        remove(&tx, id)?;
    }
    tx.execute("delete from vault where source = ?", [source])?;
    tx.execute("delete from source where id = ?", [source])?;
    tx.commit()
}

/// 새로 찾은 파일 가운데 함께 다니는 파일과 연사를 묶는다
fn pair(db: &Connection, ids: &[i64]) -> Sql<()> {
    struct F { id: i64, path: String, dir: String, stem: String, ext: String, kind: String, t: i64, mtime: i64, size: i64, exact: bool, w: i64, h: i64 }
    let mut l = Vec::new();
    let mut q = db.prepare("select path, kind, t, mtime, size, exact, w, h from file where id = ? and kind in ('photo', 'video')")?;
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
    let live = |f: &F| f.ext == "mov" && f.size < 25 << 20; // 라이브 포토의 짧은 동영상
    let near = |f: &F, t: i64, mtime: i64| (f.t - t).abs() < 10_000 || (f.mtime - mtime).abs() < 10_000;
    let mut follow = HashSet::new();
    // 사진을 먼저 읽고 동영상이나 RAW가 나중에 들어왔을 때는 기록에서 사진을 찾는다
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
    // 같은 폴더에서 1초 안에 이어 찍은 같은 크기의 사진이 세 장 넘으면 연사로 본다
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

/// 크기가 같은 파일끼리 내용을 견주어, 완전히 같은 파일은 하나로 묶는다
fn twins(keep: &Keep) -> Sql<()> {
    let todo: Vec<(i64, String)> = {
        let db = keep.db.lock().unwrap();
        db.prepare("select id, path from file where hash is null and cloud = 0 and lost = 0 and hide = 0 and mate is null and part is null and size in (select size from file where cloud = 0 and lost = 0 and hide = 0 and mate is null and part is null group by size having count(*) > 1)")?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Sql<_>>()?
    };
    let sums: Vec<(i64, String)> = todo.par_iter().filter_map(|(id, p)| Some((*id, sum(Path::new(p))?))).collect();
    let mut db = keep.db.lock().unwrap();
    let tx = db.transaction()?;
    for (id, h) in &sums {
        tx.execute("update file set hash = ? where id = ?", params![h, id])?;
        let main: Option<i64> = tx.query_row("select min(id) from file where hash = ? and twin is null and mate is null and lost = 0 and hide = 0 and id <> ?", params![h, id], |r| r.get(0))?;
        // 이미 정리한 것이 있는 쪽을 대표로 둔다. 새로 찾은 파일에는 정리한 것이 없다
        let Some(main) = main else { continue };
        let used = |i: i64| tx.query_row("select exists (select 1 from member where file = ?1) or exists (select 1 from file where id = ?1 and (bin > 0 or lead is not null)) or exists (select 1 from file where lead = ?1)", [i], |r| r.get::<_, bool>(0));
        let (a, b) = if used(*id)? && !used(main)? { (*id, main) } else { (main, *id) };
        if used(b)? {
            continue; // 둘 다 따로 정리했으면 그대로 둔다
        }
        tx.execute("update file set twin = ?1 where id = ?2 or twin = ?2", [a, b])?;
    }
    tx.commit()
}

pub fn sum(p: &Path) -> Option<String> {
    let mut h = blake3::Hasher::new();
    h.update_reader(File::open(p).ok()?).ok()?;
    Some(h.finalize().to_hex().to_string())
}

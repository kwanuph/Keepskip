//! iPhone: a folder with photos in it is an album in the Photos app, and an album the user made is a folder here.
//! `album` links the two. `placed` holds what was in both when they last matched, which shows the side a change was made on.
//! `via` holds which photos an app saved to its own album. A folder with that name uses the app's album instead of making another, and only ever adds photos to it.

use crate::library::{self, Step};
use crate::{Keep, pics, store};
use rusqlite::{Connection, Result as Sql, params};
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

/// One sync at a time
static ONE: Mutex<()> = Mutex::new(());

/// Albums that apps make for what they save. Nobody sorted those photos, so they stay in the files to sort.
const APPS: [&str; 58] = [
    "adobe express", "b612", "band", "beautycam", "beautyplus", "bereal", "camscanner", "canva", "capcut", "discord", "douyin", "epik", "facebook", "facetune", "foodie", "google photos", "inshot", "instagram", "kakaostory", "kakaotalk", "kakaotalk_photo", "lemon8",
    "lightroom", "line", "line camera", "meitu", "messenger", "naver", "photoroom", "picsart", "pinterest", "pixiv", "reddit", "remini", "restored", "signal", "snapchat", "snapseed", "snow", "soda", "telegram", "threads", "tiktok", "tumblr", "twitter", "ulike",
    "vsco", "wechat", "weibo", "whatsapp", "x", "xiaohongshu", "네이버", "밴드", "카카오스토리", "카카오톡", "微信", "小红书",
];

fn by_app(name: &str) -> bool {
    APPS.contains(&name.trim().to_lowercase().as_str())
}

const IN_LIBRARY: &str = "f.path like 'photos|%' and f.hide = 0";

fn next(db: &Connection) -> Sql<i64> {
    db.query_row("select coalesce(max(seq), 0) + 1 from member", [], |r| r.get(0))
}

fn has(db: &Connection, file: i64, folder: i64) -> Sql<bool> {
    db.query_row("select exists (select 1 from member where file = ? and folder = ?)", [file, folder], |r| r.get(0))
}

fn put(db: &Connection, file: i64, folder: i64, seq: i64) -> Sql<()> {
    db.execute("insert or ignore into member values (?, ?, ?)", [file, folder, seq])?;
    db.execute("delete from member where file = ? and folder = 0", [file])?;
    db.execute("update file set later = 0 where id = ?", [file])?;
    Ok(())
}

/// Taken out of its last folder, a photo becomes one the user chose to leave as it is
fn take(db: &Connection, file: i64, folder: i64, seq: i64) -> Sql<()> {
    db.execute("delete from member where file = ? and folder = ?", [file, folder])?;
    db.execute("insert into member select id, 0, ?2 from file where id = ?1 and bin = 0 and not exists (select 1 from member where file = ?1)", [file, seq])?;
    Ok(())
}

fn unlink(db: &Connection, folder: i64) -> Sql<()> {
    db.execute("delete from placed where folder = ?", [folder])?;
    db.execute("delete from album where folder = ?", [folder])?;
    Ok(())
}

/// Brings in what was changed in the Photos app: new, renamed and deleted albums, and photos added to or removed from one. True if anything here changed.
pub fn pull(keep: &Keep) -> Sql<bool> {
    // With only some photos allowed, iOS shows no albums at all. That doesn't mean they were deleted.
    if !library::full() || library::closed() {
        return Ok(false);
    }
    let _one = ONE.lock().unwrap();
    let live = library::albums();
    let mut db = keep.db.lock().unwrap();
    let tx = db.transaction()?;
    let mut new = false;
    let mut seqs = next(&tx)?..;
    let mut seq = || seqs.next().unwrap();
    let known: HashMap<String, i64> = tx.prepare(&format!("select f.path, f.id from file f where {IN_LIBRARY}"))?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Sql<_>>()?;
    let folders: HashSet<i64> = store::folders(&tx)?.into_iter().map(|f| f.id).collect();
    let mut linked: HashMap<String, (i64, String)> = tx.prepare("select lib, folder, name from album")?.query_map([], |r| Ok((r.get(0)?, (r.get(1)?, r.get(2)?))))?.collect::<Sql<_>>()?;
    let placed = |folder: i64| -> Sql<HashSet<i64>> { tx.prepare("select file from placed where folder = ?")?.query_map([folder], |r| r.get(0))?.collect() };

    let had: HashSet<(i64, String)> = tx.prepare("select file, name from via")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Sql<_>>()?;
    tx.execute("delete from via", [])?;
    for a in live.iter().filter(|a| by_app(&a.name)) {
        for f in a.files.iter().filter_map(|f| known.get(&pics::in_library(f))) {
            tx.execute("insert or ignore into via values (?, ?, ?)", params![f, a.id, a.name.trim()])?;
        }
    }
    new |= had != tx.prepare("select file, name from via")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Sql<HashSet<_>>>()?;

    for a in &live {
        let folder = match linked.remove(&a.id) {
            Some((id, _)) if !folders.contains(&id) => continue, // Deleted here, and `push` hasn't got to it yet
            Some((id, was)) => {
                if was != a.name {
                    tx.execute("update folder set name = ? where id = ?", params![a.name, id])?;
                    tx.execute("update album set name = ? where folder = ?", params![a.name, id])?;
                    new = true;
                }
                id
            }
            None if by_app(&a.name) => continue,
            None => {
                let same = tx.prepare("select id from folder where name = ? and id not in (select folder from album)")?.query_map([&a.name], |r| r.get(0))?.next().transpose()?;
                let id = match same {
                    Some(id) => id,
                    None => tx.query_row("select max(coalesce((select max(id) from folder), 0), coalesce((select max(folder) from album), 0), unixepoch() * 1000) + 1", [], |r| r.get(0))?,
                };
                tx.execute("insert or ignore into folder (id, name) values (?, ?)", params![id, a.name])?;
                tx.execute("insert into album values (?, ?, ?)", params![id, a.id, a.name])?;
                new = true;
                id
            }
        };
        let theirs: Vec<i64> = a.files.iter().filter_map(|f| known.get(&pics::in_library(f)).copied()).collect();
        let was = placed(folder)?;
        // An app keeps adding to its own album, so what's new there is still to be sorted
        for f in theirs.iter().filter(|f| !was.contains(f) && !by_app(&a.name)) {
            if !has(&tx, *f, folder)? {
                put(&tx, *f, folder, seq())?;
                new = true;
            }
            tx.execute("insert or ignore into placed values (?, ?)", [folder, *f])?;
        }
        let theirs: HashSet<i64> = theirs.into_iter().collect();
        for f in was.difference(&theirs) {
            if has(&tx, *f, folder)? {
                take(&tx, *f, folder, seq())?;
                new = true;
            }
            tx.execute("delete from placed where folder = ? and file = ?", [folder, *f])?;
        }
    }
    // Albums that are gone from the Photos app. The folder stays only if it holds something else.
    for (folder, _) in linked.into_values() {
        if folders.contains(&folder) {
            for f in placed(folder)? {
                take(&tx, f, folder, seq())?;
            }
            tx.execute("delete from folder where id = ?1 and not exists (select 1 from member where folder = ?1)", [folder])?;
            new = true;
        }
        unlink(&tx, folder)?;
    }
    tx.commit()?;
    Ok(new)
}

#[derive(Default)]
struct Change {
    lib: Option<String>,
    name: Option<String>,
    add: Vec<(i64, String)>,
    drop: Vec<(i64, String)>,
    /// Already in the app's album this folder is about to use
    there: HashSet<i64>,
    /// The album belongs to an app
    app: bool,
}

/// What differs here from the last time the two matched, by folder
fn changes(db: &Connection) -> Sql<HashMap<i64, Change>> {
    // Renamed here: the app keeps its album, and the folder gets one of its own
    let new: Vec<(i64, String)> = db.prepare("select a.folder, a.name from album a join folder f on f.id = a.folder where f.name <> a.name")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Sql<_>>()?;
    for (folder, _) in new.iter().filter(|n| by_app(&n.1)) {
        unlink(db, *folder)?;
    }
    let mut out: HashMap<i64, Change> = HashMap::new();
    let mut each = |sql: &str, to: &mut dyn FnMut(&mut Change, i64, String)| -> Sql<()> {
        for r in db.prepare(sql)?.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, String>(2)?)))? {
            let (folder, file, s) = r?;
            to(out.entry(folder).or_default(), file, s);
        }
        Ok(())
    };
    let id = |p: String| pics::asset(p.as_ref()).unwrap_or_default();
    each(&format!("select m.folder, f.id, f.path from member m join file f on f.id = m.file where m.folder <> 0 and f.bin = 0 and f.lost = 0 and {IN_LIBRARY} and not exists (select 1 from placed p where p.folder = m.folder and p.file = m.file) order by m.seq"), &mut |c, f, p| c.add.push((f, id(p))))?;
    each("select p.folder, f.id, f.path from placed p join file f on f.id = p.file join folder d on d.id = p.folder where not exists (select 1 from member m where m.folder = p.folder and m.file = p.file)", &mut |c, f, p| c.drop.push((f, id(p))))?;
    each("select a.folder, 0, f.name from album a join folder f on f.id = a.folder where f.name <> a.name", &mut |c, _, n| c.name = Some(n))?;
    for (folder, c) in &mut out {
        let at: Option<(String, String)> = db.prepare_cached("select lib, name from album where folder = ?")?.query_map([folder], |r| Ok((r.get(0)?, r.get(1)?)))?.next().transpose()?;
        c.app = at.as_ref().is_some_and(|a| by_app(&a.1));
        c.lib = at.map(|a| a.0);
        if c.lib.is_none() {
            let name: String = db.query_row("select name from folder where id = ?", [folder], |r| r.get(0))?;
            c.lib = db.prepare_cached("select lib from via where name = ? and lib not in (select lib from album) limit 1")?.query_map([&name], |r| r.get(0))?.next().transpose()?;
            if let Some(lib) = &c.lib {
                c.there = db.prepare_cached("select file from via where lib = ?")?.query_map([lib], |r| r.get(0))?.collect::<Sql<_>>()?;
            }
            c.name = Some(name);
        }
    }
    Ok(out)
}

/// Makes the albums match the folders here. True if a folder came back, because the user said no when iOS asked about deleting its album.
/// Whatever fails is tried again next time.
pub fn push(keep: &Keep) -> Result<bool, &'static str> {
    if !library::allowed() {
        return Ok(false);
    }
    let _one = ONE.lock().unwrap();
    let busy = |_| "busy";
    for _ in 0..2 {
        let list = changes(&keep.db.lock().unwrap()).map_err(busy)?;
        if list.is_empty() {
            break;
        }
        if !library::full() {
            return Err("some");
        }
        let ids = |l: &[(i64, String)]| l.iter().map(|f| f.1.clone()).collect::<Vec<_>>();
        let list: Vec<_> = list.into_iter().collect();
        let steps: Vec<Step> = list.iter().map(|(_, c)| Step {
            id: c.lib.clone(),
            name: c.name.clone().filter(|_| c.lib.is_none() || !by_app(c.name.as_ref().unwrap())),
            add: c.add.iter().filter(|f| !c.there.contains(&f.0)).map(|f| f.1.clone()).collect(),
            drop: if c.app { Vec::new() } else { ids(&c.drop) },
        }).collect();
        let made = library::arrange(&steps)?;
        let mut db = keep.db.lock().unwrap();
        let write = || -> Sql<bool> {
            let tx = db.transaction()?;
            let mut again = false;
            for ((folder, c), lib) in list.iter().zip(made) {
                let Some(lib) = lib else {
                    // Deleted in the Photos app a moment ago. Forget it, so the next round makes a new one.
                    unlink(&tx, *folder)?;
                    tx.execute("delete from via where lib = ?", [&c.lib])?;
                    again = true;
                    continue;
                };
                if let Some(name) = &c.name {
                    tx.execute("insert or replace into album values (?, ?, ?)", params![folder, lib, name])?;
                }
                for (f, _) in &c.add {
                    tx.execute("insert or ignore into placed values (?, ?)", [folder, f])?;
                }
                for (f, _) in &c.drop {
                    tx.execute("delete from placed where folder = ? and file = ?", [folder, f])?;
                }
            }
            tx.commit()?;
            Ok(again)
        };
        if !write().map_err(busy)? {
            break;
        }
    }

    // Folders deleted here. An app keeps its album. For the others iOS asks the user before it deletes the albums. The photos stay in the library either way.
    let gone: Vec<(i64, String)> = {
        let db = keep.db.lock().unwrap();
        let read = || -> Sql<Vec<(i64, String)>> {
            let all: Vec<(i64, String, String)> = db.prepare("select folder, lib, name from album where folder not in (select id from folder)")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<Sql<_>>()?;
            let (apps, own): (Vec<_>, Vec<_>) = all.into_iter().partition(|a| by_app(&a.2));
            for a in apps {
                unlink(&db, a.0)?;
            }
            Ok(own.into_iter().map(|a| (a.0, a.1)).collect())
        };
        read().map_err(busy)?
    };
    if gone.is_empty() {
        return Ok(false);
    }
    if !library::full() {
        return Err("some");
    }
    let res = library::remove(&gone.iter().map(|g| g.1.clone()).collect::<Vec<_>>());
    let mut db = keep.db.lock().unwrap();
    let mut write = || -> Sql<()> {
        let tx = db.transaction()?;
        for (folder, _) in &gone {
            if res.is_ok() {
                unlink(&tx, *folder)?;
                continue;
            }
            tx.execute("insert or ignore into folder (id, name) select folder, name from album where folder = ?", [folder])?;
            let files: Vec<i64> = tx.prepare("select p.file from placed p join file f on f.id = p.file where p.folder = ?")?.query_map([folder], |r| r.get(0))?.collect::<Sql<_>>()?;
            for (f, seq) in files.into_iter().zip(next(&tx)?..) {
                put(&tx, f, *folder, seq)?;
            }
        }
        tx.commit()
    };
    match res {
        Ok(()) => write().map(|_| false).map_err(busy),
        Err("cancel") => write().map(|_| true).map_err(busy),
        Err(e) => Err(e),
    }
}

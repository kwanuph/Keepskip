//! Everything that touches an original file lives here. Deleting goes through the Recycle Bin or Trash, and every move is logged with where the file came from.
//! Files whose contents changed since they were indexed are left alone.

use crate::{Keep, guard::Guard, os, pics, scan, store};
use rusqlite::{Connection, OptionalExtension, Result as Sql, params};
use serde::{Deserialize, Serialize};
use std::fs::{self, File, FileTimes};
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Serialize)]
pub struct Done {
    pub id: i64,
    pub ok: bool,
    /// Why it failed: gone (no file), changed (contents differ), cloud (not downloaded), nobin (no Recycle Bin), busy (in use by another program), app (belongs to a program or project)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<&'static str>,
}

struct Row {
    id: i64,
    path: PathBuf,
    size: i64,
    mtime: i64,
    /// The folder the user chose. Left out for the folder we move files into, which only holds the user's own.
    root: Option<PathBuf>,
}

/// A file and the files that travel with it
fn rows(db: &Connection, id: i64) -> Sql<Vec<Row>> {
    db.prepare("select f.id, f.path, f.size, f.mtime, s.path from file f left join source s on s.id = f.source and s.root = 0 where (f.id = ?1 or f.mate = ?1) and f.part is null order by f.id = ?1 desc")?
        .query_map([id], |r| Ok(Row { id: r.get(0)?, path: PathBuf::from(r.get::<_, String>(1)?), size: r.get(2)?, mtime: r.get(3)?, root: r.get::<_, Option<String>>(4)?.map(PathBuf::from) }))?.collect()
}

/// Whether this is still the file we indexed, and one the user can do without
fn check(r: &Row, guard: &mut Guard) -> Result<(), &'static str> {
    let m = fs::symlink_metadata(&r.path).map_err(|_| "gone")?;
    if !m.is_file() {
        return Err("gone");
    }
    if r.root.as_ref().is_some_and(|d| guard.owned(&r.path, d)) {
        return Err("app");
    }
    if os::online_only(&m) {
        return Err("cloud");
    }
    if m.len() as i64 != r.size || m.modified().map(scan::millis).unwrap_or(0) != r.mtime {
        return Err("changed");
    }
    Ok(())
}

fn now() -> i64 {
    scan::millis(SystemTime::now())
}

fn begin(db: &Connection, batch: i64, kind: &str, file: i64, src: &Path, dst: Option<&Path>, made: Option<&Path>) -> Sql<i64> {
    let s = |p: &Path| p.to_string_lossy().into_owned();
    db.execute("insert into job (batch, kind, file, src, dst, state, made, at) values (?, ?, ?, ?, ?, 'start', ?, ?)", params![batch, kind, file, s(src), dst.map(s), made.map(s), now()])?;
    Ok(db.last_insert_rowid())
}

fn end(db: &Connection, job: i64, state: &str, dst: Option<&Path>) -> Sql<usize> {
    db.execute("update job set state = ?, dst = coalesce(?, dst) where id = ?", params![state, dst.map(|p| p.to_string_lossy().into_owned()), job])
}

/* ---------- Deleting ---------- */

/// How many files go to the Recycle Bin together
const AT_ONCE: usize = 16;

/// Sends to the Recycle Bin unless `hard`. `hard` is only used where there is no bin, after the user has confirmed a second time.
pub fn delete(keep: &Keep, ids: &[i64], hard: bool, tell: &dyn Fn(usize)) -> Sql<Vec<Done>> {
    os::enter();
    let batch = now();
    let mut guard = Guard::default();
    let mut out = Vec::new();
    for part in ids.chunks(AT_ONCE) {
        // Files without companions go together. The rest go one by one, in order.
        let mut alone = Vec::new();
        for id in part {
            let mut list = rows(&keep.db.lock().unwrap(), *id)?;
            if !hard && list.len() == 1 && check(&list[0], &mut guard).is_ok() {
                alone.extend(list.pop());
                continue;
            }
            out.push(delete_one(keep, *id, &list, hard, batch, &mut guard)?);
            tell(out.len());
        }
        if alone.is_empty() {
            continue;
        }
        let jobs = {
            let mut db = keep.db.lock().unwrap();
            let tx = db.transaction()?;
            let jobs = alone.iter().map(|r| begin(&tx, batch, "trash", r.id, &r.path, None, None)).collect::<Sql<Vec<_>>>()?;
            tx.commit()?;
            jobs
        };
        let res = os::trash_all(&alone.iter().map(|r| &*r.path).collect::<Vec<_>>());
        let mut db = keep.db.lock().unwrap();
        let tx = db.transaction()?;
        for ((r, job), res) in alone.iter().zip(jobs).zip(res) {
            end(&tx, job, if res.is_ok() { "done" } else { "failed" }, res.as_ref().ok().and_then(|p| p.as_deref()))?;
            match res {
                Ok(_) => {
                    store::remove(&tx, r.id)?;
                    pics::forget(&keep.cache, r.id, r.mtime);
                }
                Err("nobin") => {
                    keep.nobin.lock().unwrap().insert(r.id);
                }
                Err(_) => {}
            }
            out.push(Done { id: r.id, ok: res.is_ok(), why: res.err() });
        }
        tx.commit()?;
        tell(out.len());
    }
    Ok(out)
}

fn delete_one(keep: &Keep, id: i64, list: &[Row], hard: bool, batch: i64, guard: &mut Guard) -> Sql<Done> {
    let mut why = if list.is_empty() { Some("gone") } else { None };
    // Delete the companions first, so the photo survives if we get stuck halfway
    for r in list.iter().rev() {
        let main = r.id == id;
        let res = check(r, guard).and_then(|_| {
            if !hard {
                return Ok(());
            }
            // Never delete permanently where a bin exists
            if os::has_bin(&r.path) && !keep.nobin.lock().unwrap().contains(&id) { Err("hasbin") } else { Ok(()) }
        }).and_then(|_| {
            let job = begin(&keep.db.lock().unwrap(), batch, if hard { "erase" } else { "trash" }, r.id, &r.path, None, None).map_err(|_| "busy")?;
            let res = if hard { fs::remove_file(&r.path).map(|_| None).map_err(|_| "busy") } else { os::trash(&r.path) };
            let _ = end(&keep.db.lock().unwrap(), job, if res.is_ok() { "done" } else { "failed" }, res.as_ref().ok().and_then(|p| p.as_deref()));
            res.map(|_| ())
        });
        match res {
            // Already gone, so just drop it from the index
            Ok(()) | Err("gone") => {
                store::remove(&keep.db.lock().unwrap(), r.id)?;
                pics::forget(&keep.cache, r.id, r.mtime);
            }
            Err(e) => {
                if e == "nobin" {
                    keep.nobin.lock().unwrap().insert(id);
                }
                why = Some(e);
                if !main {
                    break;
                }
            }
        }
    }
    Ok(Done { id, ok: why.is_none(), why })
}

/* ---------- Moving ---------- */

#[derive(Deserialize)]
pub struct Move {
    id: i64,
    folder: String,
}

/// Replaces characters a folder name can't have. Same rules as dirName in the UI.
pub fn dir_name(s: &str) -> String {
    let s: String = s.chars().map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { ' ' } else { c }).collect();
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let s = s.trim_matches(['.', ' ']);
    let stem = s.split('.').next().unwrap_or("").to_uppercase();
    let taken = ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str()) || (stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")) && stem.ends_with(|c: char| c.is_ascii_digit()));
    if s.is_empty() || taken { format!("Folder {s}").trim().to_string() } else { s.to_string() }
}

/// Adds a number if the name is taken. Companions share the name. `form` returns the name the way the drive stores it.
fn free(dir: &Path, list: &[Row], form: &dyn Fn(String) -> String) -> Vec<PathBuf> {
    let mut n = 1;
    loop {
        let l: Vec<PathBuf> = list.iter().map(|r| {
            let stem = r.path.file_stem().unwrap_or_default().to_string_lossy();
            let ext = r.path.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
            dir.join(form(if n == 1 { format!("{stem}{ext}") } else { format!("{stem} ({n}){ext}") }))
        }).collect();
        if l.iter().all(|p| fs::symlink_metadata(p).is_err()) {
            return l;
        }
        n += 1;
    }
}

/// Renames on the same drive. Across drives, copies, compares the contents, then removes the original.
fn carry(from: &Path, to: &Path) -> io::Result<()> {
    match os::rename_new(from, to) {
        Err(e) if e.kind() == io::ErrorKind::CrossesDevices => {}
        r => return r,
    }
    let part = part_of(to);
    let copy = || -> io::Result<()> {
        fs::copy(from, &part)?;
        let m = fs::metadata(from)?;
        let mut t = FileTimes::new().set_modified(m.modified()?);
        #[cfg(windows)]
        {
            use std::os::windows::fs::FileTimesExt;
            t = t.set_created(m.created()?);
        }
        #[cfg(target_os = "macos")]
        {
            use std::os::macos::fs::FileTimesExt;
            t = t.set_created(m.created()?);
        }
        let f = File::options().write(true).open(&part)?;
        f.set_times(std::mem::take(&mut t))?;
        f.sync_all()?;
        drop(f);
        if store::sum(from).is_none() || store::sum(from) != store::sum(&part) {
            return Err(io::Error::other("the copy does not match the original"));
        }
        os::rename_new(&part, to)
    };
    if let Err(e) = copy() {
        let _ = fs::remove_file(&part);
        return Err(e);
    }
    // If the original can't be removed, undo the copy so there are never two
    fs::remove_file(from).inspect_err(|_| {
        let _ = fs::remove_file(to);
    })
}

fn part_of(to: &Path) -> PathBuf {
    to.with_file_name(format!(".{}.keepskip", to.file_name().unwrap_or_default().to_string_lossy()))
}

#[derive(Serialize)]
pub struct Moved {
    pub batch: i64,
    pub list: Vec<Done>,
}

pub fn relocate(keep: &Keep, root: &Path, list: &[Move], tell: &dyn Fn(usize)) -> Result<Moved, String> {
    let fail = |e: rusqlite::Error| e.to_string();
    fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let batch = now();
    let source = {
        let db = keep.db.lock().unwrap();
        let path = root.to_string_lossy().into_owned();
        db.execute("insert into source (path, name, root) values (?, 'Keepskip', 1) on conflict (path) do nothing", [&path]).map_err(fail)?;
        db.query_row("select id from source where path = ?", [&path], |r| r.get::<_, i64>(0)).map_err(fail)?
    };
    let apart = os::apart(root);
    let form = |s: String| if apart { scan::split(&s) } else { s };
    let mut guard = Guard::default();
    let mut out = Vec::new();
    for (n, m) in list.iter().enumerate() {
        let dir = root.join(form(dir_name(&m.folder)));
        let all = rows(&keep.db.lock().unwrap(), m.id).map_err(fail)?;
        let mut why = if all.is_empty() { Some("gone") } else { all.iter().find_map(|r| check(r, &mut guard).err()) };
        let fresh = !dir.exists();
        if why.is_none() && fs::create_dir_all(&dir).is_err() {
            why = Some("busy");
        }
        if why.is_none() {
            let to = free(&dir, &all, &form);
            let mut done: Vec<(&Row, &PathBuf, i64)> = Vec::new();
            for (r, to) in all.iter().zip(&to) {
                let db = keep.db.lock().unwrap();
                let job = begin(&db, batch, "move", r.id, &r.path, Some(to), fresh.then_some(&*dir)).map_err(fail)?;
                drop(db); // Keep the window responsive while a large file copies
                let res = carry(&r.path, to);
                let db = keep.db.lock().unwrap();
                end(&db, job, if res.is_ok() { "done" } else { "failed" }, None).map_err(fail)?;
                if res.is_err() {
                    why = Some("busy");
                    break;
                }
                place(&db, &keep.cache, r.id, to, source).map_err(fail)?;
                done.push((r, to, job));
            }
            if why.is_some() {
                // If one of the set fails, put them all back
                for (r, to, job) in done.into_iter().rev() {
                    if carry(to, &r.path).is_ok() {
                        let db = keep.db.lock().unwrap();
                        end(&db, job, "undone", None).map_err(fail)?;
                        place(&db, &keep.cache, r.id, &r.path, home_of(&db, &r.path).map_err(fail)?.unwrap_or(source)).map_err(fail)?;
                    }
                }
            }
        }
        out.push(Done { id: m.id, ok: why.is_none(), why });
        tell(n + 1);
    }
    Ok(Moved { batch, list: out })
}

/// Records the new location. Some drives store modified times to the nearest 2 seconds or 10 ms, so read it back after moving.
pub fn place(db: &Connection, cache: &Path, id: i64, path: &Path, source: i64) -> Sql<usize> {
    let old: i64 = db.query_row("select mtime from file where id = ?", [id], |r| r.get(0)).optional()?.unwrap_or(0);
    let new = fs::symlink_metadata(path).and_then(|m| m.modified()).map(scan::millis).unwrap_or(old);
    if new != old {
        pics::restamp(cache, id, old, new);
    }
    db.execute("update file set path = ?, source = ?, mtime = ?, lost = 0 where id = ?", params![path.to_string_lossy(), source, new, id])
}

/// The chosen source this file belongs to. If sources overlap, the innermost one wins.
fn home_of(db: &Connection, path: &Path) -> Sql<Option<i64>> {
    let l: Vec<(i64, String)> = db.prepare("select id, path from source")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Sql<_>>()?;
    Ok(l.into_iter().filter(|(_, p)| path.starts_with(p)).max_by_key(|(_, p)| p.len()).map(|s| s.0))
}

/// Puts back every file from one move
pub fn undo(keep: &Keep, batch: i64, tell: &dyn Fn(usize)) -> Sql<Vec<Done>> {
    let jobs: Vec<(i64, i64, String, String, Option<String>)> = keep.db.lock().unwrap().prepare("select id, file, src, dst, made from job where batch = ? and kind = 'move' and state = 'done' order by id desc")?
        .query_map([batch], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))?.collect::<Sql<_>>()?;
    let mut out = Vec::new();
    for (job, id, src, dst, made) in jobs {
        let (src, dst) = (PathBuf::from(src), PathBuf::from(dst));
        let row = keep.db.lock().unwrap().query_row("select size, mtime from file where id = ? and path = ?", params![id, dst.to_string_lossy()], |r| Ok(Row { id, path: dst.clone(), size: r.get(0)?, mtime: r.get(1)?, root: None })).optional()?;
        let why = match row {
            None => Some("gone"),
            Some(r) => check(&r, &mut Guard::default()).err().or_else(|| {
                let back = if let Some(d) = src.parent() { fs::create_dir_all(d) } else { Ok(()) };
                back.and_then(|_| carry(&dst, &src)).err().map(|_| "busy")
            }),
        };
        if why.is_none() {
            let db = keep.db.lock().unwrap();
            end(&db, job, "undone", None)?;
            let home = home_of(&db, &src)?;
            if let Some(h) = home {
                place(&db, &keep.cache, id, &src, h)?;
            }
        }
        // Remove the folders we created, but only if they're empty
        if let Some(d) = made {
            let _ = fs::remove_dir(d);
        }
        out.push(Done { id, ok: why.is_none(), why });
        tell(out.len());
    }
    Ok(out)
}

/// If the app closed mid-move, check where each file really is and correct the log
pub fn recover(db: &Connection, cache: &Path) -> Sql<()> {
    let jobs: Vec<(i64, String, i64, String, Option<String>)> = db.prepare("select id, kind, file, src, dst from job where state = 'start'")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))?.collect::<Sql<_>>()?;
    for (job, kind, file, src, dst) in jobs {
        let there = |p: &str| fs::symlink_metadata(p).is_ok();
        let done = match (&kind[..], &dst) {
            ("move", Some(d)) => {
                let _ = fs::remove_file(part_of(Path::new(d)));
                let ok = !there(&src) && there(d);
                if ok && let Some(h) = home_of(db, Path::new(d))? {
                    place(db, cache, file, Path::new(d), h)?;
                }
                ok
            }
            _ => !there(&src),
        };
        end(db, job, if done { "done" } else { "failed" }, None)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_names() {
        assert_eq!(dir_name("Road trip"), "Road trip");
        assert_eq!(dir_name("2025/07: Lisbon?"), "2025 07 Lisbon");
        assert_eq!(dir_name("Meetings."), "Meetings");
        assert_eq!(dir_name("../../Windows"), "Windows");
        assert_eq!(dir_name("con"), "Folder con");
        assert_eq!(dir_name("..."), "Folder");
    }
}

//! Everything that touches an original file lives here. Deleting goes through the Recycle Bin or Trash, and every move is logged with where the file came from.
//! Files whose contents changed since they were indexed are never deleted.

use crate::{Keep, guard::Guard, library, os, pics, scan, store};
use rusqlite::{Connection, OptionalExtension, Result as Sql, params};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::fs::{self, File, FileTimes};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant, SystemTime};

#[derive(Serialize)]
pub struct Done {
    pub id: i64,
    pub ok: bool,
    /// Why it failed: gone (no file), changed (contents differ), cloud (not downloaded), nobin (no Recycle Bin), cancel (the user said no when the phone asked), busy (in use by another program), slow (the system didn't answer), stop (the user stopped), app (belongs to a program or project), off (the drive or folder is missing), full (no space left)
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
    /// Where it was before Keepskip moved it
    home: Option<PathBuf>,
}

/// A file and the files that travel with it
fn rows(db: &Connection, id: i64) -> Sql<Vec<Row>> {
    db.prepare("select f.id, f.path, f.size, f.mtime, s.path, f.home from file f left join source s on s.id = f.source and s.root = 0 where (f.id = ?1 or f.mate = ?1) and f.part is null order by f.id = ?1 desc")?
        .query_map([id], |r| Ok(Row { id: r.get(0)?, path: PathBuf::from(r.get::<_, String>(1)?), size: r.get(2)?, mtime: r.get(3)?, root: r.get::<_, Option<String>>(4)?.map(PathBuf::from), home: r.get::<_, Option<String>>(5)?.map(PathBuf::from) }))?.collect()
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

/// Where a file went in the Recycle Bin or Trash, or why it didn't go
pub type Fate = Result<Option<PathBuf>, &'static str>;
/// How long the system may say nothing. OneDrive or a virus scanner can hold a file up, and without a limit that one file would hold up everything.
const SILENT: Duration = Duration::from_secs(20);

/// Runs `run` on a thread of its own and collects what it says about each of `n` files. If it goes quiet for longer than `limit`, it's left behind and the second value is true.
pub fn aside(n: usize, limit: Duration, halt: &AtomicBool, told: &dyn Fn(), run: impl FnOnce(&mpsc::Sender<(usize, Fate)>, Arc<AtomicBool>) + Send + 'static) -> (Vec<Option<Fate>>, bool) {
    let (mut out, quit) = (vec![None; n], Arc::new(AtomicBool::new(false)));
    let (tell, words) = mpsc::channel();
    let q = quit.clone();
    std::thread::spawn(move || {
        run(&tell, q);
        let _ = tell.send((usize::MAX, Ok(None))); // The end
    });
    let mut last = Instant::now();
    loop {
        if halt.load(Ordering::Relaxed) && !quit.swap(true, Ordering::Relaxed) {
            last = Instant::now();
        }
        match words.recv_timeout(Duration::from_millis(60)) {
            Ok((i, r)) => {
                let Some(o) = out.get_mut(i) else { return (out, false) };
                last = Instant::now();
                if r.is_ok() && o.is_none() {
                    told();
                }
                *o = Some(r);
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => return (out, false),
            // After the user stops, only the file in progress gets a moment to finish
            Err(_) if last.elapsed() > if quit.load(Ordering::Relaxed) { limit.min(Duration::from_secs(2)) } else { limit } => {
                quit.store(true, Ordering::Relaxed);
                return (out, true);
            }
            Err(_) => {}
        }
    }
}

/// Sends files to the Recycle Bin or Trash. `told` is called for each one that's gone.
fn trash(paths: &[&Path], halt: &AtomicBool, told: &dyn Fn()) -> Vec<Fate> {
    let go = |l: &[&Path]| {
        let l: Vec<PathBuf> = l.iter().map(|p| p.to_path_buf()).collect();
        aside(l.len(), SILENT, halt, told, move |tell, quit| os::trash(&l, tell, &quit))
    };
    let (all, mut late) = go(paths);
    paths.iter().zip(all).map(|(p, r)| match r {
        Some(Ok(to)) => Ok(to),
        _ if fs::symlink_metadata(p).is_err() => Ok(None),
        _ if halt.load(Ordering::Relaxed) => Err("stop"),
        _ if late => Err("slow"),
        Some(Err(e)) if paths.len() == 1 => Err(e),
        // Windows ends the whole batch at the first problem, so try the rest again on their own
        _ => {
            let (mut one, slow) = go(&[p]);
            late = slow;
            match one.pop().flatten() {
                Some(r) => r,
                None if fs::symlink_metadata(p).is_err() => Ok(None),
                None if halt.load(Ordering::Relaxed) => Err("stop"),
                None => Err(if slow { "slow" } else { "busy" }),
            }
        }
    }).collect()
}

/// Sends to the Recycle Bin unless `hard`. `hard` is only used where there is no bin, after the user has confirmed a second time.
pub fn delete(keep: &Keep, ids: &[i64], hard: bool, tell: &dyn Fn(usize)) -> Sql<Vec<Done>> {
    os::enter();
    let batch = now();
    let mut guard = Guard::default();
    let (mut out, ids): (Vec<Done>, _) = delete_photos(keep, ids, batch)?;
    if !out.is_empty() {
        tell(out.len());
    }
    for part in ids.chunks(AT_ONCE) {
        // Files without companions go together. The rest go one by one, in order.
        let mut alone = Vec::new();
        for id in part {
            // Once the system stops answering, the rest would only wait as long again
            if let Some(why) = if keep.halt.load(Ordering::Relaxed) { Some("stop") } else { out.iter().rev().take(AT_ONCE).find_map(|d| d.why.filter(|w| *w == "slow")) } {
                out.push(Done { id: *id, ok: false, why: Some(why) });
                continue;
            }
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
        let n = std::cell::Cell::new(out.len());
        let res = trash(&alone.iter().map(|r| &*r.path).collect::<Vec<_>>(), &keep.halt, &|| {
            n.set(n.get() + 1);
            tell(n.get());
        });
        let mut db = keep.db.lock().unwrap();
        let tx = db.transaction()?;
        for ((r, job), res) in alone.iter().zip(jobs).zip(res) {
            // One that was left behind may still go, so it's settled at the next start
            if !matches!(res, Err("slow" | "stop")) {
                end(&tx, job, if res.is_ok() { "done" } else { "failed" }, res.as_ref().ok().and_then(|p| p.as_deref()))?;
            }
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

/// Deletes the ones that are in a phone's photo library and returns the ids of the rest. They all go together, because the phone asks the user about each request.
fn delete_photos(keep: &Keep, ids: &[i64], batch: i64) -> Sql<(Vec<Done>, Vec<i64>)> {
    let (mut list, mut rest) = (Vec::new(), Vec::new());
    for id in ids {
        match rows(&keep.db.lock().unwrap(), *id)?.pop().and_then(|r| Some((pics::asset(&r.path)?, r))) {
            Some(p) => list.push(p),
            None => rest.push(*id),
        }
    }
    let found = library::here(&list.iter().map(|p| &p.0[..]).collect::<Vec<_>>());
    let (here, gone): (Vec<_>, Vec<_>) = list.into_iter().partition(|(asset, _)| found.as_ref().map_or(true, |f| f.contains(asset)));
    let lost = if library::full() { Ok(()) } else { Err("gone") }; // With only some photos allowed, one that can't be seen may still be there
    let mut jobs = Vec::new();
    let mut res = found.map(|_| ()).map_err(|_| "slow");
    if !here.is_empty() && res.is_ok() {
        {
            let mut db = keep.db.lock().unwrap();
            let tx = db.transaction()?;
            for (_, r) in &here {
                jobs.push(begin(&tx, batch, "trash", r.id, &r.path, None, None)?);
            }
            tx.commit()?;
        }
        res = library::delete(&here.iter().map(|p| p.0.clone()).collect::<Vec<_>>());
    }
    let mut db = keep.db.lock().unwrap();
    let tx = db.transaction()?;
    for job in jobs {
        end(&tx, job, if res.is_ok() { "done" } else { "failed" }, None)?;
    }
    let mut out = Vec::new();
    for (r, res) in here.iter().map(|p| (&p.1, res)).chain(gone.iter().map(|p| (&p.1, lost))) {
        if res.is_ok() {
            store::remove(&tx, r.id)?;
            pics::forget(&keep.cache, r.id, r.mtime);
        }
        out.push(Done { id: r.id, ok: res.is_ok(), why: res.err() });
    }
    tx.commit()?;
    Ok((out, rest))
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
            let res = if hard { fs::remove_file(&r.path).map(|_| None).map_err(|_| "busy") } else { trash(&[&r.path], &keep.halt, &|| {}).remove(0) };
            if matches!(res, Err("slow" | "stop")) {
                return res.map(|_| ());
            }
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

/// Replaces characters a folder name can't have. Same rules as dirName in the UI.
pub fn dir_name(s: &str) -> String {
    let s: String = s.chars().map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { ' ' } else { c }).collect();
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let s = s.trim_matches(['.', ' ']);
    let stem = s.split('.').next().unwrap_or("").to_uppercase();
    let taken = ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str()) || (stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")) && stem.ends_with(|c: char| c.is_ascii_digit()));
    if s.is_empty() || taken { format!("Folder {s}").trim().to_string() } else { s.to_string() }
}

/// Adds a number if a name is taken, on the drive or by `soon`, the files about to be moved. Companions share the number. `form` returns the name the way the drive stores it.
fn free(dir: &Path, names: &[PathBuf], form: &dyn Fn(String) -> String, soon: &mut HashSet<String>) -> Vec<PathBuf> {
    let mut n = 1;
    loop {
        let l: Vec<PathBuf> = names.iter().map(|p| {
            let stem = p.file_stem().unwrap_or_default().to_string_lossy();
            let ext = p.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
            dir.join(form(if n == 1 { format!("{stem}{ext}") } else { format!("{stem} ({n}){ext}") }))
        }).collect();
        let keys: Vec<String> = l.iter().map(|p| store::key(&p.to_string_lossy())).collect();
        if l.iter().zip(&keys).all(|(p, k)| !soon.contains(k) && fs::symlink_metadata(p).is_err()) {
            soon.extend(keys);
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
        #[cfg(target_vendor = "apple")]
        {
            use std::os::darwin::fs::FileTimesExt;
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

/// Another program may hold a file for a moment, such as a virus scanner or our own thumbnails, so try a few times
fn carry_soon(from: &Path, to: &Path) -> io::Result<()> {
    for _ in 0..5 {
        match carry(from, to) {
            // Access denied, sharing violation, lock violation
            Err(e) if cfg!(windows) && matches!(e.raw_os_error(), Some(5 | 32 | 33)) => std::thread::sleep(Duration::from_millis(120)),
            r => return r,
        }
    }
    carry(from, to)
}

fn reason(e: &io::Error) -> &'static str {
    match e.kind() {
        io::ErrorKind::StorageFull => "full",
        io::ErrorKind::NotFound => "gone",
        _ => "busy",
    }
}

/// Whether a file can be moved into `dir`. Unlike deleting, it doesn't matter if the contents changed since they were indexed: the next read brings the index up to date.
fn movable(r: &Row, dir: &Path, guard: &mut Guard, back: bool) -> Result<(), &'static str> {
    let m = fs::symlink_metadata(&r.path).map_err(|_| "gone")?;
    if !m.is_file() {
        return Err("gone");
    }
    if !back && r.root.as_ref().is_some_and(|d| guard.owned(&r.path, d)) {
        return Err("app");
    }
    // A file that's only in the cloud can move within the same cloud folder
    if os::online_only(&m) && (store::cloud_of(&r.path).is_none() || store::cloud_of(&r.path) != store::cloud_of(dir)) {
        return Err("cloud");
    }
    Ok(())
}

#[derive(Serialize)]
pub struct Put {
    pub id: i64,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<&'static str>,
    /// Where the file is now
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spot: Option<store::Spot>,
}

/// A file and its companions on their way to a new place
struct Trip {
    id: i64,
    rows: Vec<Row>,
    to: Vec<PathBuf>,
    jobs: Vec<i64>,
    source: i64,
    back: bool,
    why: Option<&'static str>,
}

/// How many files are logged together, and the most they can add up to before the count is reported
const GROUP: (usize, i64) = (32, 64 << 20);

/// Moves files to where they belong: into a folder, or back to where they were before Keepskip moved them if there is no folder.
/// `clear` holds the folders Keepskip made that the user has since removed. They're deleted if nothing is left inside.
pub fn settle(keep: &Keep, list: &[(i64, Option<i64>)], clear: &[PathBuf], tell: &dyn Fn(usize)) -> Sql<Vec<Put>> {
    os::enter();
    let batch = now();
    let mut guard = Guard::default();
    let mut apart: HashMap<PathBuf, bool> = HashMap::new();
    let mut out: Vec<Put> = Vec::new();
    let mut rest = list.iter().peekable();
    while rest.peek().is_some() {
        let (mut trips, mut size, mut soon) = (Vec::new(), 0, HashSet::new());
        {
            let mut db = keep.db.lock().unwrap();
            let tx = db.transaction()?;
            let dirs: HashMap<i64, PathBuf> = store::folders(&tx)?.into_iter().filter_map(|f| Some((f.id, f.path?.into()))).collect();
            while trips.len() < GROUP.0 && size < GROUP.1 && let Some((id, folder)) = rest.next() {
                let rows = rows(&tx, *id)?;
                size += rows.iter().map(|r| r.size).sum::<i64>();
                let mut t = Trip { id: *id, to: Vec::new(), jobs: Vec::new(), source: 0, back: folder.is_none(), why: None, rows };
                let dir = match folder {
                    Some(g) => dirs.get(g).cloned(),
                    None => t.rows.first().and_then(|r| r.home.as_ref()?.parent().map(Path::to_path_buf)),
                };
                t.why = match &dir {
                    _ if t.rows.is_empty() => Some("gone"),
                    None => Some("off"),
                    Some(d) => t.rows.iter().find_map(|r| movable(r, d, &mut guard, t.back).err()),
                };
                if let Some(d) = dir.filter(|_| t.why.is_none()) {
                    if let Err(e) = fs::create_dir_all(&d) {
                        t.why = Some(if e.kind() == io::ErrorKind::NotFound { "off" } else { reason(&e) });
                    } else {
                        let apart = *apart.entry(d.clone()).or_insert_with(|| os::apart(&d));
                        let form = |s: String| if apart { scan::split(&s) } else { s };
                        let names: Vec<PathBuf> = t.rows.iter().map(|r| r.home.clone().filter(|_| t.back).unwrap_or_else(|| r.path.clone())).collect();
                        t.to = free(&d, &names, &form, &mut soon);
                        t.source = source_of(&tx, &d)?;
                        for (r, to) in t.rows.iter().zip(&t.to) {
                            t.jobs.push(begin(&tx, batch, if t.back { "back" } else { "move" }, r.id, &r.path, Some(to), None)?);
                        }
                    }
                }
                trips.push(t);
            }
            tx.commit()?;
        }
        // The index stays free while the files themselves move, so the window keeps responding
        let mut moved = Vec::new();
        for t in &mut trips {
            let mut n = 0;
            for (r, to) in t.rows.iter().zip(&t.to) {
                if let Err(e) = carry_soon(&r.path, to) {
                    t.why = Some(reason(&e));
                    break;
                }
                n += 1;
            }
            // If one of the set fails, put them all back
            if t.why.is_some() {
                while n > 0 && carry_soon(&t.to[n - 1], &t.rows[n - 1].path).is_ok() {
                    n -= 1;
                }
            }
            moved.push(n);
            tell(out.len() + moved.len());
        }
        let mut db = keep.db.lock().unwrap();
        let tx = db.transaction()?;
        for (t, n) in trips.iter().zip(&moved) {
            for (i, (r, to)) in t.rows.iter().zip(&t.to).enumerate() {
                end(&tx, t.jobs[i], if i < *n { "done" } else { "failed" }, None)?;
                if i < *n {
                    arrive(&tx, &keep.cache, r.id, &r.path, to, t.source, t.back)?;
                }
            }
        }
        let spots = store::Spots::new(&tx)?;
        for t in trips {
            out.push(Put { id: t.id, ok: t.why.is_none(), why: t.why, spot: spots.of(&tx, t.id)? });
        }
        tx.commit()?;
    }
    for d in clear {
        sweep(&keep.db.lock().unwrap(), d)?;
    }
    Ok(out)
}

/// Records a finished move and remembers the first place a file was in
fn arrive(db: &Connection, cache: &Path, id: i64, from: &Path, to: &Path, source: i64, back: bool) -> Sql<()> {
    place(db, cache, id, to, source)?;
    let (from, to) = (from.to_string_lossy(), to.to_string_lossy());
    db.execute("update file set home = case when ?1 then null else nullif(coalesce(home, ?2), ?3) end where id = ?4", params![back, from, to, id])?;
    Ok(())
}

/// The source a folder belongs to. A folder outside every source is added as one that isn't searched for new files.
fn source_of(db: &Connection, dir: &Path) -> Sql<i64> {
    if let Some(s) = home_of(db, dir)? {
        return Ok(s);
    }
    let (path, name) = (dir.to_string_lossy(), dir.file_name().unwrap_or(dir.as_os_str()).to_string_lossy());
    db.execute("insert into source (path, name, root) values (?, ?, 1)", params![path, scan::joined(&name)])?;
    Ok(db.last_insert_rowid())
}

/// Deletes a folder Keepskip made, unless it's in use again or something is left inside
fn sweep(db: &Connection, dir: &Path) -> Sql<()> {
    let path = dir.to_string_lossy();
    if store::folders(db)?.iter().any(|f| f.path.as_ref().is_some_and(|p| store::key(p) == store::key(&path))) {
        return Ok(());
    }
    // Windows and macOS leave these behind after showing the pictures in a folder
    if fs::read_dir(dir).is_ok_and(|l| l.flatten().all(|e| [".DS_Store", "Thumbs.db"].iter().any(|n| e.file_name() == *n))) {
        for n in [".DS_Store", "Thumbs.db"] {
            let _ = fs::remove_file(dir.join(n));
        }
    }
    if fs::remove_dir(dir).is_ok() {
        db.execute("delete from source where path = ?1 and root = 1 and not exists (select 1 from file where source = source.id)", [&path])?;
    }
    Ok(())
}

#[derive(Serialize)]
pub struct Found {
    pub folder: store::Folder,
    /// Files the index already knows in it
    pub inside: Vec<i64>,
}

/// Makes a real folder called `name` in `dir`, or takes `dir` itself if there's no name, and adds it to the user's folders
pub fn found(keep: &Keep, id: i64, dir: &Path, name: Option<&str>) -> Result<Found, &'static str> {
    if !dir.is_dir() && name.is_none() {
        return Err("off");
    }
    let path = match name {
        Some(n) => dir.join(if os::apart(dir) { scan::split(&dir_name(n)) } else { dir_name(n) }),
        None => dir.to_path_buf(),
    };
    let had = path.is_dir();
    if !had && fs::symlink_metadata(&path).is_ok() {
        return Err("taken");
    }
    // The same check as when files are read. Otherwise files put here would drop off the list.
    let src: Option<String> = { let db = keep.db.lock().unwrap(); home_of(&db, &path).ok().flatten().and_then(|s| db.query_row("select path from source where id = ? and root = 0", [s], |r| r.get(0)).ok()) };
    if match &src {
        Some(s) => Guard::default().owned(&path.join("photo.jpg"), Path::new(s)),
        None => crate::guard::taken(if had { &path } else { dir }),
    } {
        return Err("app");
    }
    fs::create_dir_all(&path).map_err(|e| if e.kind() == io::ErrorKind::NotFound { "off" } else { "denied" })?;
    let text = path.to_string_lossy().into_owned();
    let mut db = keep.db.lock().unwrap();
    let mut write = || -> Sql<Found> {
        let tx = db.transaction()?;
        if let Some(f) = store::folders(&tx)?.into_iter().find(|f| f.path.as_ref().is_some_and(|p| store::key(p) == store::key(&text))) {
            return Ok(Found { folder: f, inside: Vec::new() });
        }
        let name = name.map(String::from).unwrap_or_else(|| scan::joined(&path.file_name().unwrap_or(path.as_os_str()).to_string_lossy()));
        let f = store::Folder { id, name, path: Some(text.clone()), made: !had, own: !had };
        store::keep_folder(&tx, &f)?;
        source_of(&tx, &path)?;
        let inside = if had { store::inside(&tx, &text)? } else { Vec::new() };
        tx.commit()?;
        Ok(Found { folder: f, inside })
    };
    write().map_err(|_| "busy")
}

/// Renames one of the user's folders, on disk too
pub fn rename(keep: &Keep, id: i64, name: &str) -> Result<store::Folder, &'static str> {
    let mut db = keep.db.lock().unwrap();
    let mut f = store::folders(&db).map_err(|_| "busy")?.into_iter().find(|f| f.id == id).ok_or("gone")?;
    if let Some(was) = f.path.clone() {
        let (from, dir) = (PathBuf::from(&was), Path::new(&was).parent().ok_or("kept")?);
        let to = dir.join(if os::apart(dir) { scan::split(&dir_name(name)) } else { dir_name(name) });
        let text = to.to_string_lossy().into_owned();
        if text != was {
            // Folders the user connected, like Pictures, keep their names
            if db.query_row("select exists (select 1 from source where path = ? and root = 0)", [&was], |r| r.get(0)).map_err(|_| "busy")? {
                return Err("kept");
            }
            if store::key(&text) != store::key(&was) && fs::symlink_metadata(&to).is_ok() {
                return Err("taken");
            }
            if from.is_dir() {
                (0..5).find_map(|n| match fs::rename(&from, &to) {
                    Ok(()) => Some(Ok(())),
                    Err(_) if n < 4 => {
                        std::thread::sleep(Duration::from_millis(120));
                        None
                    }
                    Err(_) => Some(Err("busy")),
                }).unwrap_or(Err("busy"))?;
            }
            let tx = db.transaction().map_err(|_| "busy")?;
            store::repath(&tx, &was, &text).map_err(|_| "busy")?;
            tx.commit().map_err(|_| "busy")?;
            f.path = Some(text);
        }
    }
    f.name = name.to_string();
    store::keep_folder(&db, &f).map_err(|_| "busy")?;
    Ok(f)
}

/// Records the new location. Some drives store modified times to the nearest 2 seconds or 10 ms, so read it back after moving.
pub fn place(db: &Connection, cache: &Path, id: i64, path: &Path, source: i64) -> Sql<usize> {
    let (size, old): (i64, i64) = db.query_row("select size, mtime from file where id = ?", [id], |r| Ok((r.get(0)?, r.get(1)?))).optional()?.unwrap_or_default();
    let m = fs::symlink_metadata(path).ok();
    let new = m.as_ref().and_then(|m| m.modified().ok()).map(scan::millis).unwrap_or(old);
    // A file edited since it was indexed keeps its old time, so the next read notices
    let new = if m.is_some_and(|m| m.len() as i64 != size) || (new - old).abs() > 2000 { old } else { new };
    if new != old {
        pics::restamp(cache, id, old, new);
    }
    db.execute("update file set path = ?, source = ?, mtime = ?, lost = 0 where id = ?", params![path.to_string_lossy(), source, new, id])
}

/// The chosen source this file belongs to. If sources overlap, the innermost one wins.
fn home_of(db: &Connection, path: &Path) -> Sql<Option<i64>> {
    let l: Vec<(i64, String)> = db.prepare("select id, path from source")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Sql<_>>()?;
    let path = PathBuf::from(store::key(&path.to_string_lossy()));
    Ok(l.into_iter().filter(|(_, p)| path.starts_with(store::key(p))).max_by_key(|(_, p)| p.len()).map(|s| s.0))
}

/// If the app closed mid-move, check where each file really is and correct the log
pub fn recover(db: &Connection, cache: &Path) -> Sql<()> {
    let jobs: Vec<(i64, String, i64, String, Option<String>)> = db.prepare("select id, kind, file, src, dst from job where state = 'start'")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))?.collect::<Sql<_>>()?;
    for (job, kind, file, src, dst) in jobs {
        let there = |p: &str| store::there(Path::new(p));
        let done = match (&kind[..], &dst) {
            ("move" | "back", Some(d)) => {
                let _ = fs::remove_file(part_of(Path::new(d)));
                let ok = !there(&src) && there(d);
                if ok && let Some(h) = home_of(db, Path::new(d))? {
                    arrive(db, cache, file, Path::new(&src), Path::new(d), h, kind == "back")?;
                }
                ok
            }
            // Asking the photo library could hold up the app while it starts. The next read drops the photos that were deleted.
            _ if pics::asset(Path::new(&src)).is_some() => false,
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

mod albums;
#[cfg(target_vendor = "apple")]
mod apple;
mod auto;
mod files;
#[cfg(windows)]
mod frame;
mod guard;
#[cfg_attr(not(target_os = "ios"), path = "nolibrary.rs")]
mod library;
mod look;
mod notes;
mod pics;
mod scan;
mod store;
#[cfg(test)]
mod trial;

#[cfg(windows)]
#[path = "win.rs"]
mod os;
#[cfg(target_os = "macos")]
#[path = "mac.rs"]
mod os;
#[cfg(target_os = "ios")]
#[path = "ios.rs"]
mod os;

use pics::{Miss, Pool};
use rusqlite::{Connection, OptionalExtension};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use tauri::http::{Request, Response, StatusCode};
use tauri::ipc::Channel;
use tauri::window::Color;
use tauri::{AppHandle, Manager, State, Theme, WebviewUrl, WebviewWindowBuilder};
#[cfg(desktop)]
use tauri::{LogicalSize, WindowEvent};
use tauri_plugin_dialog::DialogExt;

/// State shared for as long as the app runs
pub struct Keep {
    pub db: Mutex<Connection>,
    /// Where thumbnails are kept
    pub cache: PathBuf,
    pub pool: Pool,
    /// What has to come from iCloud first is fetched here, so a slow connection doesn't hold up what's already on the phone
    pub far: Pool,
    /// Files aren't deleted or moved while a folder is being read
    pub reading: Mutex<()>,
    /// How many deletes, moves and backups are waiting for a read to finish
    pub wait: AtomicUsize,
    pub stop: AtomicBool,
    /// Ends a delete after the file it's on
    pub halt: AtomicBool,
    /// Goes up by one each time a search for more folders starts or stops
    pub look: AtomicUsize,
    /// Files confirmed to bypass the Recycle Bin
    pub nobin: Mutex<HashSet<i64>>,
    /// Files shown on the first-run slabs. They aren't indexed, so the page refers to them with ids counting down from -1.
    pub glance: Mutex<Vec<(PathBuf, i64)>>,
}

impl Keep {
    /// Waits for the folder being read. A read the user didn't ask for stops and makes way.
    pub fn turn(&self) -> MutexGuard<'_, ()> {
        self.wait.fetch_add(1, Ordering::SeqCst);
        let mine = self.reading.lock().unwrap();
        self.wait.fetch_sub(1, Ordering::SeqCst);
        mine
    }
}

type Res<T> = Result<T, String>;
type Settings = std::collections::BTreeMap<String, String>;

/// Smallest window size
#[cfg(desktop)]
const LEAST: (f64, f64) = (900., 560.);

fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/* ---------- Sources ---------- */

/// In tests, the folder in KEEPSKIP_HOME stands in for the user's home folder
fn homes(app: &AppHandle) -> Vec<(&'static str, &'static str, Option<PathBuf>)> {
    let p = app.path();
    let fake = std::env::var_os("KEEPSKIP_HOME").map(PathBuf::from);
    let at = |real: tauri::Result<PathBuf>, name: &str| match &fake {
        Some(h) => Some(h.join(name)),
        None => real.ok(),
    };
    let pictures = at(p.picture_dir(), "Pictures");
    let shots = if fake.is_none() { os::screenshots() } else { None }.or(pictures.as_ref().map(|d| d.join("Screenshots")));
    let mut l = vec![("pic", "Pictures", pictures)];
    if cfg!(windows) {
        l.push(("sh", "Screenshots", shots));
    }
    l.extend([
        ("vi", "Videos", at(p.video_dir(), "Videos")),
        ("dl", "Downloads", at(p.download_dir(), "Downloads")),
        ("dt", "Desktop", at(p.desktop_dir(), "Desktop")),
        ("dc", "Documents", at(p.document_dir(), "Documents")),
    ]);
    l
}

/// A phone has one place to choose from, its photo library
#[cfg(mobile)]
fn places(_: &AppHandle) -> Vec<Value> {
    vec![json!({ "id": "pic", "name": "Photo library", "path": pics::LIBRARY })]
}

#[cfg(desktop)]
fn places(app: &AppHandle) -> Vec<Value> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mut add = |id: &str, name: &str, p: PathBuf| {
        if p.is_dir() && seen.insert(p.clone()) {
            out.push(json!({ "id": id, "name": name, "path": p, "cloud": store::cloud_of(&p) }));
        }
    };
    for (id, name, p) in homes(app) {
        if let Some(p) = p {
            add(id, name, p);
        }
    }
    for p in notes::vaults() {
        let name = format!("Obsidian {}", scan::joined(&p.file_name().unwrap_or_default().to_string_lossy()));
        add("ob", &name, p);
    }
    if std::env::var_os("KEEPSKIP_HOME").is_none() {
        for (name, p) in os::clouds() {
            add("cl", name, p);
        }
        for (p, name) in os::drives() {
            add("dr", &name, p);
        }
    }
    if os::has_notes() {
        out.push(json!({ "id": "an", "name": "Apple Notes", "path": notes::APPLE, "say": "The Notes app on this Mac" }));
    }
    if notes::sticky_at().is_some() {
        out.push(json!({ "id": "an", "name": "Sticky Notes", "path": notes::STICKY, "say": "The Sticky Notes app on this PC" }));
    }
    out
}

/// Where new folders go if the user hasn't chosen a place and the file being sorted isn't in a real folder, like a note from an app
fn nest(app: &AppHandle) -> PathBuf {
    homes(app).into_iter().find_map(|h| h.2).unwrap_or_default()
}

/* ---------- Commands called by the page ---------- */
// Without `async`, a command runs on the thread that draws the window. Anything that reads the index or a drive has to wait at times, so those are all marked.

#[tauri::command(async)]
fn boot(app: AppHandle, keep: State<Keep>) -> Res<Value> {
    let db = keep.db.lock().unwrap();
    let set = store::settings(&db).map_err(text)?;
    Ok(json!({ "os": OS, "name": os::NAME, "places": places(&app), "sources": store::sources(&db).map_err(text)?, "folders": store::folders(&db).map_err(text)?, "nest": nest(&app), "set": set, "version": app.package_info().version.to_string(), "test": std::env::var_os("KEEPSKIP_HOME").is_some(), "leave": library::leave() }))
}

#[tauri::command(async)]
fn items(keep: State<Keep>) -> Res<tauri::ipc::Response> {
    Ok(tauri::ipc::Response::new(store::items(&keep.db.lock().unwrap()).map_err(text)?))
}

#[tauri::command(async)]
fn save(keep: State<Keep>, change: store::Change) -> Res<()> {
    store::save(&mut keep.db.lock().unwrap(), change).map_err(text)
}

/// iPhone: carries what changed in the folders over to the albums. True if the page has to ask for the folders again.
#[tauri::command]
async fn album(app: AppHandle) -> Res<bool> {
    tauri::async_runtime::spawn_blocking(move || albums::push(&app.state::<Keep>()).map_err(String::from)).await.map_err(text)?
}

/// iPhone: reads the names of the photos that don't have one yet, and passes them on as they come. An empty list ends them. False if they're already being read.
#[tauri::command]
fn names(app: AppHandle, tell: Channel<Vec<(i64, String, bool)>>) -> bool {
    static ON: AtomicBool = AtomicBool::new(false);
    if ON.swap(true, Ordering::Relaxed) {
        return false;
    }
    std::thread::spawn(move || {
        library::calm();
        let _ = store::names(&app.state::<Keep>(), &|l| {
            let _ = tell.send(l);
        });
        ON.store(false, Ordering::Relaxed);
        let _ = tell.send(Vec::new());
    });
    true
}

/// iPhone: opens the Settings app, where the user can let Keepskip see more photos. Runs on the main thread, as it isn't marked.
#[tauri::command]
fn permit() {
    #[cfg(target_os = "ios")]
    os::permit();
}

/// iPhone: whether photos can be read. With `ask` the user is asked first, if they haven't been yet.
#[cfg(target_os = "ios")]
#[tauri::command]
async fn leave(ask: bool) -> Res<&'static str> {
    tauri::async_runtime::spawn_blocking(move || {
        if ask {
            library::ask();
        }
        library::leave()
    })
    .await
    .map_err(text)
}

/// iPhone: the page has drawn its first picture, so the launch screen can go
#[cfg(target_os = "ios")]
#[tauri::command]
fn unveil(win: tauri::WebviewWindow) {
    let _ = win.with_webview(|w| os::unveil(w.view_controller()));
}

/// A tap felt in the hand, when a swipe is far enough or a menu opens
#[cfg(target_os = "ios")]
#[tauri::command]
fn buzz(win: tauri::WebviewWindow, firm: bool) {
    let _ = win.with_webview(move |_| os::buzz(firm));
}

/// Opens the folder picker
#[cfg(target_os = "ios")]
#[tauri::command]
async fn pick(app: AppHandle, win: tauri::WebviewWindow) -> Option<Value> {
    let (tx, rx) = std::sync::mpsc::channel();
    win.with_webview(move |w| os::pick(w.view_controller(), tx)).ok()?;
    let (path, name, pass) = tauri::async_runtime::spawn_blocking(move || rx.recv().ok().flatten()).await.ok()??;
    app.state::<Keep>().db.lock().unwrap().execute("insert or replace into pass values (?, ?)", rusqlite::params![path.to_str()?, pass]).ok()?;
    Some(json!({ "id": "my", "name": name, "cloud": store::cloud_of(&path), "path": path }))
}

/// Folders from the Files app have to be opened again each time the app starts
#[cfg(target_os = "ios")]
fn reopen(db: &mut Connection) -> rusqlite::Result<()> {
    let list: Vec<(String, Vec<u8>)> = db.prepare("select path, data from pass where path in (select path from source)")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
    db.execute("delete from pass", [])?;
    for (was, pass) in list {
        // If the folder can't be opened now, it shows as not connected and the pass is tried again next time
        let (at, pass) = os::again(&pass).and_then(|p| Some((p.0.to_str()?.to_string(), p.2))).unwrap_or((was.clone(), pass));
        if at != was {
            store::moved(db, &was, &at)?;
        }
        db.execute("insert or replace into pass values (?, ?)", rusqlite::params![at, pass])?;
    }
    Ok(())
}

#[cfg(target_os = "android")]
#[tauri::command]
async fn pick() -> Option<Value> {
    None
}

#[cfg(desktop)]
#[tauri::command]
async fn pick(app: AppHandle, title: String) -> Option<Value> {
    let p = tauri::async_runtime::spawn_blocking(move || app.dialog().file().set_title(title).blocking_pick_folder()).await.ok()??.into_path().ok()?;
    let name = scan::joined(&p.file_name().map(|n| n.to_string_lossy()).unwrap_or(p.to_string_lossy()));
    Some(json!({ "id": "my", "name": name, "path": p, "cloud": store::cloud_of(&p) }))
}

#[tauri::command(async)]
fn connect(keep: State<Keep>, path: PathBuf, name: String) -> Res<i64> {
    let path = path.to_str().ok_or("off")?;
    let db = keep.db.lock().unwrap();
    db.execute("insert into source (path, name) values (?, ?) on conflict (path) do update set root = 0, name = excluded.name", [path, &name]).map_err(text)?;
    db.query_row("select id from source where path = ?", [path], |r| r.get(0)).map_err(text)
}

#[tauri::command(async)]
fn sources(keep: State<Keep>) -> Res<Vec<store::Source>> {
    store::sources(&keep.db.lock().unwrap()).map_err(text)
}

/// Folders left out because a program or project uses them
#[tauri::command(async)]
fn aside(keep: State<Keep>) -> Res<Vec<(i64, String, String)>> {
    store::aside(&keep.db.lock().unwrap()).map_err(text)
}

/// Removes a source and everything found in it from the index
#[tauri::command(async)]
fn disconnect(keep: State<Keep>, id: i64) -> Res<()> {
    store::disconnect(&mut keep.db.lock().unwrap(), id).map_err(text)
}

/* ---------- Commands called from Settings ---------- */

/// How much space thumbnails take up
#[tauri::command]
async fn usage(app: AppHandle) -> Res<u64> {
    tauri::async_runtime::spawn_blocking(move || pics::usage(&app.state::<Keep>().cache)).await.map_err(text)
}

/// Clears the thumbnails. They're rebuilt from the originals when needed.
#[tauri::command]
async fn sweep(app: AppHandle) -> Res<()> {
    tauri::async_runtime::spawn_blocking(move || pics::sweep(&app.state::<Keep>().cache)).await.map_err(text)
}

/// Saves folders, choices and settings to one file. Returns false if cancelled.
#[tauri::command]
async fn backup(app: AppHandle, title: String, name: String, kind: String) -> Res<bool> {
    tauri::async_runtime::spawn_blocking(move || {
        let to = match own() {
            Some(d) => Some(d.join("backup.keepskip")),
            None => app.dialog().file().set_title(title).set_file_name(name).add_filter(kind, &["keepskip"]).blocking_save_file().and_then(|p| p.into_path().ok()),
        };
        let Some(to) = to else { return Ok(false) };
        store::backup(&app.state::<Keep>(), &to)?;
        Ok(true)
    }).await.map_err(text)?
}

/// Replaces the index with a backup and returns its settings. Returns nothing if cancelled.
#[tauri::command]
async fn restore(app: AppHandle, title: String, kind: String) -> Res<Option<Settings>> {
    tauri::async_runtime::spawn_blocking(move || {
        let from = match own() {
            Some(d) => Some(d.join("backup.keepskip")),
            None => app.dialog().file().set_title(title).add_filter(kind, &["keepskip"]).blocking_pick_file().and_then(|p| p.into_path().ok()),
        };
        let Some(from) = from else { return Ok(None) };
        let keep = app.state::<Keep>();
        store::restore(&keep, &from)?;
        let set = store::settings(&keep.db.lock().unwrap()).map_err(text)?;
        Ok(Some(set))
    }).await.map_err(text)?
}

/// Page zoom. The minimum window size scales with it so the layout never gets too narrow.
#[cfg(desktop)]
#[tauri::command]
fn zoom(win: tauri::WebviewWindow, by: f64) -> Res<()> {
    scale(&win, by).map_err(text)
}

#[cfg(desktop)]
fn scale(win: &tauri::WebviewWindow, by: f64) -> tauri::Result<()> {
    let by = by.clamp(0.5, 2.);
    let most = room(win)?;
    let (w, h) = ((LEAST.0 * by).min(most.0), (LEAST.1 * by).min(most.1));
    win.set_zoom(by)?;
    win.set_min_size(Some(LogicalSize::new(w, h)))?;
    let now = win.inner_size()?.to_logical::<f64>(win.scale_factor()?);
    if !win.is_maximized()? && (now.width < w || now.height < h) {
        win.set_size(LogicalSize::new(now.width.max(w), now.height.max(h)))?;
        inside(win)?;
    }
    Ok(())
}

/// The largest page size the window's screen has room for, without the taskbar, the menu bar and the window's own title bar
#[cfg(desktop)]
fn room(win: &tauri::WebviewWindow) -> tauri::Result<(f64, f64)> {
    let Some(m) = win.current_monitor()?.or(win.primary_monitor()?) else { return Ok((f64::MAX, f64::MAX)) };
    let (area, out, page, k) = (m.work_area().size, win.outer_size()?, win.inner_size()?, win.scale_factor()?);
    let left = |area: u32, out: u32, page: u32| area.saturating_sub(out.saturating_sub(page)) as f64 / k;
    Ok((left(area.width, out.width, page.width), left(area.height, out.height, page.height)))
}

/// A side that is too long for the screen, shortened to leave a little space around the window
#[cfg(desktop)]
fn fit(now: f64, room: f64, least: f64) -> f64 {
    if now > room { (room - 32.).max(least).min(room) } else { now }
}

/// Moves the window back if part of it is past the edge of the screen
#[cfg(desktop)]
fn inside(win: &tauri::WebviewWindow) -> tauri::Result<()> {
    let Some(m) = win.current_monitor()?.or(win.primary_monitor()?) else { return Ok(()) };
    let (area, at, size) = (m.work_area(), win.outer_position()?, win.outer_size()?);
    let hold = |at: i32, from: i32, long: u32, size: u32| at.min(from + long as i32 - size as i32).max(from);
    let to = tauri::PhysicalPosition::new(hold(at.x, area.position.x, area.size.width, size.width), hold(at.y, area.position.y, area.size.height, size.height));
    if to != at { win.set_position(to) } else { Ok(()) }
}

/// Shrinks a window that is larger than its screen. Without this, the top and bottom are cut off on small laptops.
#[cfg(desktop)]
fn shrink(win: &tauri::WebviewWindow) -> tauri::Result<()> {
    let (most, now) = (room(win)?, win.inner_size()?.to_logical::<f64>(win.scale_factor()?));
    if now.width > most.0 || now.height > most.1 {
        win.set_min_size(Some(LogicalSize::new(LEAST.0.min(most.0), LEAST.1.min(most.1))))?;
        win.set_size(LogicalSize::new(fit(now.width, most.0, LEAST.0), fit(now.height, most.1, LEAST.1)))?;
        inside(win)?;
    }
    Ok(())
}

/// Finds folders outside the list that hold files of the chosen kinds
#[tauri::command]
async fn look(app: AppHandle, kinds: Vec<String>, tell: Channel<(usize, f64)>) -> Res<Option<Vec<look::Place>>> {
    tauri::async_runtime::spawn_blocking(move || {
        let keep = app.state::<Keep>();
        let me = keep.look.fetch_add(1, Ordering::Relaxed) + 1;
        let home = std::env::var_os("KEEPSKIP_HOME").map(PathBuf::from).or_else(|| app.path().home_dir().ok()).ok_or("off")?;
        let mut roots = if std::env::var_os("KEEPSKIP_HOME").is_some() { Vec::new() } else { os::fixed() };
        let mut open = roots.clone();
        open.extend(home.parent().map(PathBuf::from));
        open.push(home.clone());
        roots.insert(0, home);
        let mut skip: Vec<PathBuf> = places(&app).iter().filter(|p| p["id"] != "dr").filter_map(|p| p["path"].as_str().map(PathBuf::from)).collect();
        {
            let db = keep.db.lock().unwrap();
            skip.extend(store::sources(&db).map_err(text)?.into_iter().map(|s| PathBuf::from(s.path)));
            skip.extend(store::folders(&db).map_err(text)?.into_iter().filter_map(|f| f.path.map(PathBuf::from)));
        }
        let mut last = std::time::Instant::now();
        Ok(look::look(&roots, &open, &skip, &kinds, os::steam(), &mut |n, done| {
            if last.elapsed().as_millis() > 120 {
                last = std::time::Instant::now();
                let _ = tell.send((n, done));
            }
            keep.look.load(Ordering::Relaxed) == me
        }))
    }).await.map_err(text)?
}

#[tauri::command]
fn unlook(keep: State<Keep>) {
    keep.look.fetch_add(1, Ordering::Relaxed);
}

/// Recently saved files on this computer, for the first-run slabs. Nothing is recorded.
/// On a Mac, opening other folders triggers a permission prompt, so only Pictures and Movies are read
#[tauri::command]
async fn glance(app: AppHandle) -> Res<Vec<Value>> {
    tauri::async_runtime::spawn_blocking(move || {
        let keep = app.state::<Keep>();
        let first = |id| match id { "pic" => "photo", "sh" => "shot", "vi" => "video", "dc" => "doc", _ => "" };
        let mut roots: Vec<(PathBuf, &str)> = homes(&app).into_iter().filter(|h| cfg!(windows) || matches!(h.0, "pic" | "vi")).filter_map(|(id, _, p)| Some((p?, first(id)))).collect();
        if cfg!(windows) {
            roots.extend(notes::vaults().into_iter().map(|p| (p, "memo")));
        }
        let mut found = look::recent(&roots, 5, std::time::Duration::from_millis(900));
        found.extend(library::recent(5)); // On an iPhone this is all there is
        if let Some(mut l) = notes::sticky_at().and_then(|p| notes::sticky(&p, &keep.cache)) {
            l.sort_by_key(|n| std::cmp::Reverse(n.edit.max(n.made)));
            found.splice(0..0, l.into_iter().take(3).map(|n| scan::Found { path: format!("{}|{}", notes::STICKY, n.key), size: n.body.len() as i64, mtime: n.edit, born: n.made, kind: "memo", cloud: false, note: Some(n) }));
        }
        let mut list = keep.glance.lock().unwrap();
        list.clear();
        let mut out = Vec::new();
        for f in found {
            let m = scan::meta(&f);
            if m.skip || f.kind == "memo" && m.body.is_none() {
                continue;
            }
            list.push((PathBuf::from(&f.path), f.mtime));
            let (id, name) = (-(list.len() as i64), m.title.clone().unwrap_or_else(|| scan::joined(&Path::new(&f.path).file_name().unwrap_or_default().to_string_lossy())));
            out.push(json!({ "id": id, "k": f.kind, "t": m.t, "x": m.exact, "z": f.size, "w": m.w, "h": m.h, "sec": m.secs, "b": m.body.map(|b| b.chars().take(2000).collect::<String>()), "sp": [{ "f": id, "s": 0, "n": name, "d": "", "c": false }] }));
        }
        Ok(out)
    }).await.map_err(text)?
}

/// The full text of one note
#[tauri::command(async)]
fn body(keep: State<Keep>, id: i64) -> Res<Option<String>> {
    store::body(&keep.db.lock().unwrap(), id).map_err(text)
}

#[tauri::command(async)]
fn grep(keep: State<Keep>, words: Vec<String>) -> Res<Vec<i64>> {
    store::grep(&keep.db.lock().unwrap(), &words).map_err(text)
}

/// Opens video and audio the app can't play in the computer's default program
#[tauri::command(async)]
fn open(keep: State<Keep>, id: i64) -> Res<()> {
    let path = find(&keep, id).filter(|f| !f.cloud).ok_or("gone")?.path;
    if !path.to_str().and_then(scan::kind).is_some_and(|k| k == "video" || k == "voice") {
        return Err("kind".into());
    }
    if os::open(&path) { Ok(()) } else { Err("busy".into()) }
}

/// Opens the folder a file is in. Under test (KEEPSKIP_DATA) it only returns the path, so no window pops up.
#[tauri::command(async)]
fn reveal(keep: State<Keep>, id: i64) -> Res<String> {
    let path = place(find(&keep, id).ok_or("gone")?.path).ok_or("gone")?;
    if own().is_some() {
        return Ok(path.to_string_lossy().into_owned());
    }
    if os::reveal(&path) { Ok(String::new()) } else { Err("busy".into()) }
}

/// A file holding several notes is stored as 'file|number'; use the part before the bar
fn place(path: PathBuf) -> Option<PathBuf> {
    let there = |p: &Path| fs::symlink_metadata(p).is_ok();
    if there(&path) {
        return Some(path);
    }
    path.to_str()?.split_once('|').map(|(p, _)| PathBuf::from(p)).filter(|p| there(p))
}

/// Where new versions are published
const RELEASES: &str = "https://github.com/kwanuph/Keepskip/releases/";

/// Opens the download of a new version in the browser. Under test it only returns the address.
#[tauri::command(async)]
fn visit(url: String) -> Res<String> {
    if !url.starts_with(RELEASES) || own().is_some() {
        return if url.starts_with(RELEASES) { Ok(url) } else { Err("off".into()) };
    }
    if os::open(Path::new(&url)) { Ok(String::new()) } else { Err("busy".into()) }
}

/// Similar shots that could be sorted together
#[tauri::command]
async fn alike(app: AppHandle, again: bool) -> Res<Vec<Vec<i64>>> {
    tauri::async_runtime::spawn_blocking(move || store::alike(&app.state::<Keep>(), again)).await.map_err(text)?
}

/// Many small pictures in one image, for automatic sorting
#[tauri::command]
async fn tiles(app: AppHandle, ids: Vec<i64>, side: u32) -> Res<tauri::ipc::Response> {
    tauri::async_runtime::spawn_blocking(move || auto::sheet(&app.state::<Keep>(), &ids, side.min(128)).map(tauri::ipc::Response::new).ok_or("off".to_string())).await.map_err(text)?
}

/// Photos that are nearly the same, the best of each group first
#[tauri::command]
async fn near(app: AppHandle, ids: Vec<i64>) -> Res<Vec<Vec<i64>>> {
    tauri::async_runtime::spawn_blocking(move || auto::near(&app.state::<Keep>(), &ids)).await.map_err(text)?
}

/// Stops reading
#[tauri::command]
fn stop(keep: State<Keep>) {
    keep.stop.store(true, Ordering::Relaxed);
}

/// Reads one folder, reporting the count as it goes. `quiet` means the user didn't ask for it.
#[tauri::command]
async fn read(app: AppHandle, source: i64, quiet: bool, tell: Channel<(u8, usize, usize, f64)>) -> Res<Value> {
    tauri::async_runtime::spawn_blocking(move || {
        // Reading Apple Notes launches the Notes app. When the user didn't ask, only read if it's already open.
        if quiet && !os::notes_open() && app.state::<Keep>().db.lock().unwrap().query_row("select path from source where id = ?", [source], |r| r.get::<_, String>(0)).is_ok_and(|p| p == notes::APPLE) {
            return Ok(json!({ "fresh": 0, "gone": 0 }));
        }
        let r = store::read(&app.state::<Keep>(), source, quiet, &|step, n, all, done| {
            let _ = tell.send((step, n, all, done));
        })?;
        Ok(json!({ "fresh": r.fresh, "gone": r.gone, "albums": r.albums }))
    }).await.map_err(text)?
}

#[tauri::command]
async fn delete(app: AppHandle, ids: Vec<i64>, hard: bool, tell: Channel<usize>) -> Res<Vec<files::Done>> {
    tauri::async_runtime::spawn_blocking(move || {
        let keep = app.state::<Keep>();
        keep.halt.store(false, Ordering::Relaxed);
        let _one = keep.turn();
        files::delete(&keep, &ids, hard, &|n| {
            let _ = tell.send(n);
        }).map_err(text)
    }).await.map_err(text)?
}

/// Stops deleting. Files that are already gone stay in the Recycle Bin or Trash.
#[tauri::command]
fn halt(keep: State<Keep>) {
    keep.halt.store(true, Ordering::Relaxed);
}

/// Moves files into the folders they were sorted into, or back to where they were
#[tauri::command]
async fn settle(app: AppHandle, list: Vec<(i64, Option<i64>)>, clear: Vec<PathBuf>, tell: Channel<usize>) -> Res<Vec<files::Put>> {
    tauri::async_runtime::spawn_blocking(move || {
        let keep = app.state::<Keep>();
        let _one = keep.turn();
        files::settle(&keep, &list, &clear, &|n| {
            let _ = tell.send(n);
        }).map_err(text)
    }).await.map_err(text)?
}

/// Makes a folder called `name` inside `dir`, or takes `dir` itself if there's no name
#[tauri::command(async)]
fn found(keep: State<Keep>, id: i64, dir: PathBuf, name: Option<String>) -> Res<files::Found> {
    files::found(&keep, id, &dir, name.as_deref()).map_err(text)
}

#[tauri::command(async)]
fn rename(keep: State<Keep>, id: i64, name: String) -> Res<store::Folder> {
    let _one = keep.turn();
    files::rename(&keep, id, &name).map_err(text)
}

#[tauri::command(async)]
fn folders(keep: State<Keep>) -> Res<Vec<store::Folder>> {
    store::folders(&keep.db.lock().unwrap()).map_err(text)
}

/// Opens one of the user's folders in File Explorer or Finder. Under test it only returns the path.
#[tauri::command(async)]
fn show(keep: State<Keep>, id: i64) -> Res<String> {
    let path = store::folders(&keep.db.lock().unwrap()).map_err(text)?.into_iter().find(|f| f.id == id).and_then(|f| Some((PathBuf::from(f.path?), f.made))).filter(|(p, made)| p.is_dir() || *made && std::fs::create_dir_all(p).is_ok()).ok_or("gone")?.0;
    if own().is_some() {
        return Ok(path.to_string_lossy().into_owned());
    }
    if os::open(&path) { Ok(String::new()) } else { Err("busy".into()) }
}

/// Notes from a notes app are removed from Keepskip only; the original stays
#[tauri::command(async)]
fn hide(keep: State<Keep>, ids: Vec<i64>) -> Res<()> {
    let mut db = keep.db.lock().unwrap();
    let tx = db.transaction().map_err(text)?;
    for id in ids {
        store::hide(&tx, id).map_err(text)?;
    }
    tx.commit().map_err(text)
}

#[cfg(desktop)]
const FELT: &[u8] = include_bytes!("../icons/felt.png");

/// Uses the chosen logo for the window, the taskbar and the app's shortcuts, or the Dock on a Mac
#[cfg(desktop)]
#[tauri::command]
fn icon(app: AppHandle, name: String) {
    let felt = name == "felt";
    #[cfg(target_os = "macos")]
    let _ = app.run_on_main_thread(move || os::dock(felt.then_some(FELT)));
    #[cfg(windows)]
    {
        if let Some((h, k)) = app.get_webview_window("main").and_then(|w| Some((w.hwnd().ok()?.0 as isize, w.scale_factor().unwrap_or(1.)))) {
            os::dress(h, if felt { FELT } else { include_bytes!("../icons/128x128@2x.png") }, k);
        }
        if own().is_none() && let Ok(dir) = app.path().app_local_data_dir() {
            std::thread::spawn(move || os::relabel(&dir.join("felt.ico"), felt.then_some(FELT)));
        }
    }
}

#[tauri::command]
async fn pages(app: AppHandle, id: i64) -> Option<u32> {
    let path = find(&app.state::<Keep>(), id).filter(|f| !f.cloud)?.path;
    let (tx, rx) = std::sync::mpsc::channel();
    app.state::<Keep>().pool.run(move || {
        let _ = tx.send(os::pages(&path));
    });
    tauri::async_runtime::spawn_blocking(move || rx.recv().ok().flatten()).await.ok()?
}

/// Saves the width and height learned from the thumbnail
#[tauri::command(async)]
fn shape(keep: State<Keep>, list: Vec<(i64, i64, i64)>) -> Res<()> {
    let mut db = keep.db.lock().unwrap();
    let tx = db.transaction().map_err(text)?;
    for (id, w, h) in list {
        tx.execute("update file set w = ?, h = ? where id = ?", [w, h, id]).map_err(text)?;
    }
    tx.commit().map_err(text)
}

/* ---------- Images and sound ---------- */

struct Spot {
    path: PathBuf,
    mtime: i64,
    cloud: bool,
}

fn find(keep: &Keep, id: i64) -> Option<Spot> {
    if id < 0 {
        return keep.glance.lock().unwrap().get(usize::try_from(-id - 1).ok()?).map(|(p, t)| Spot { path: p.clone(), mtime: *t, cloud: false });
    }
    keep.db.lock().unwrap().query_row("select path, mtime, cloud from file where id = ?", [id], |r| Ok(Spot { path: PathBuf::from(r.get::<_, String>(0)?), mtime: r.get(1)?, cloud: r.get(2)? })).optional().ok()?
}

/// Only the app's own window can load images and sound
const PAGE: &str = if cfg!(windows) { "http://tauri.localhost" } else { "tauri://localhost" };

fn reply(code: StatusCode, kind: &str, body: Vec<u8>) -> Response<Vec<u8>> {
    Response::builder().status(code).header("Content-Type", kind).header("Access-Control-Allow-Origin", PAGE).header("Cache-Control", if (code == StatusCode::OK || code == StatusCode::PARTIAL_CONTENT) && kind != "application/octet-stream" { "private, max-age=600" } else { "no-store" }).body(body).unwrap()
}

/// ks://localhost/t/id thumbnail, /c/id thumbnail only if it's already saved, so the file isn't opened while it's being deleted or moved, /v/id/size larger image (202 while still downloading), /p/id/page/size PDF page, each as pixels instead of a JPEG with ?px, /f/id audio and video (202 if it's only in iCloud, ?get downloads it, ?is only tells), /o/id original photo.
/// Nothing if it has to be downloaded from iCloud and `far` is off.
fn serve(keep: &Keep, req: &Request<Vec<u8>>, far: bool) -> Option<Response<Vec<u8>>> {
    let none = || reply(StatusCode::NOT_FOUND, "text/plain", Vec::new());
    let part: Vec<&str> = req.uri().path().trim_matches('/').split('/').collect();
    let num = |i: usize| part.get(i).and_then(|s| s.split('?').next()?.parse::<i64>().ok());
    let Some(spot) = num(1).and_then(|id| find(keep, id)) else { return Some(none()) };
    let (asset, get) = (pics::asset(&spot.path), req.uri().query() == Some("get"));
    let cloud = if asset.is_some() { far } else { spot.cloud };
    let size = |i: usize| num(i).unwrap_or(1024).clamp(64, 4096) as u32;
    let jpg = |b: Result<Vec<u8>, Miss>| match b {
        Ok(b) => Some(reply(StatusCode::OK, "image/jpeg", b)),
        Err(Miss::Later) => Some(reply(StatusCode::ACCEPTED, "text/plain", Vec::new())),
        Err(Miss::Far) => None,
        Err(Miss::Never) => Some(none()),
    };
    // The width, the height and the pixels, for a page that would take too long to open a JPEG itself
    let px = |i: Result<image::RgbImage, Miss>| match i {
        Ok(i) => Some(reply(StatusCode::OK, "application/octet-stream", pics::bare(&i))),
        Err(e) => jpg(Err(e)),
    };
    let bare = req.uri().query().is_some_and(|q| q.starts_with("px")); // What follows is when the photo was last edited, so an older picture of it isn't used
    match part[0] {
        "t" if bare && num(1).unwrap() > 0 => px(pics::small(&keep.cache, num(1).unwrap(), spot.mtime, &spot.path, cloud).and_then(|b| pics::open(&b).ok_or(Miss::Never))),
        "c" if bare => px(pics::saved(&keep.cache, num(1).unwrap(), spot.mtime).and_then(|b| pics::open(&b)).ok_or(Miss::Never)),
        "v" if bare => px(pics::view(&spot.path, size(2), cloud)),
        "p" if bare && !spot.cloud => px(os::page(&spot.path, num(2).unwrap_or(0) as u32, size(3)).ok_or(Miss::Never)),
        "t" if num(1).unwrap() > 0 => jpg(pics::small(&keep.cache, num(1).unwrap(), spot.mtime, &spot.path, cloud)),
        "c" => pics::saved(&keep.cache, num(1).unwrap(), spot.mtime).map_or_else(|| Some(none()), |b| Some(reply(StatusCode::OK, "image/jpeg", b))),
        "v" => jpg(pics::view(&spot.path, size(2), cloud).and_then(|i| pics::jpeg(&i, 88).ok_or(Miss::Never))),
        "p" if !spot.cloud => jpg(os::page(&spot.path, num(2).unwrap_or(0) as u32, size(3)).and_then(|i| pics::jpeg(&i, 88)).ok_or(Miss::Never)),
        // Photos in a phone's library have no file to send as it is
        "o" if asset.is_some() => jpg(pics::view(&spot.path, 4096, cloud).and_then(|i| pics::jpeg(&i, 92).ok_or(Miss::Never))),
        "o" if !spot.cloud => Some(raw(&spot.path).unwrap_or_else(none)),
        // Cloud-only files are read only after the user presses download and play
        "f" if !spot.cloud || get => {
            let path = match asset {
                Some(id) => match library::movie(&id, spot.mtime, far) {
                    Err(Miss::Far) if !get => return Some(reply(StatusCode::ACCEPTED, "text/plain", Vec::new())),
                    Err(e) => return jpg(Err(e)),
                    Ok(p) => p,
                },
                None => spot.path,
            };
            if req.uri().query() == Some("is") {
                return Some(reply(StatusCode::OK, "text/plain", Vec::new()));
            }
            Some(stream(&path, req).unwrap_or_else(none))
        }
        _ => Some(none()),
    }
}

/// The original photo, for zooming in. Only sends formats the page can decode.
fn raw(path: &Path) -> Option<Response<Vec<u8>>> {
    let kind = match scan::ext(path.to_str()?).as_str() {
        "jpg" | "jpeg" | "jfif" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "avif" => "image/avif",
        _ => return None,
    };
    if std::fs::metadata(path).ok()?.len() > 400 << 20 {
        return None;
    }
    Some(reply(StatusCode::OK, kind, std::fs::read(path).ok()?))
}

/// Sends audio and video in ranges, as requested
fn stream(path: &Path, req: &Request<Vec<u8>>) -> Option<Response<Vec<u8>>> {
    let kind = match scan::ext(path.to_str()?).as_str() {
        "mp4" | "m4v" | "mov" | "3gp" => "video/mp4",
        "webm" | "mkv" => "video/webm",
        "m4a" | "3ga" | "aac" | "caf" => "audio/mp4",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" | "opus" => "audio/ogg",
        _ => return None,
    };
    let mut f = File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    let want = req.headers().get("range").and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("bytes=")).and_then(|v| v.split_once('-'));
    let (a, b) = match want {
        Some((a, b)) => (a.parse::<u64>().ok()?, b.parse::<u64>().unwrap_or(u64::MAX)),
        None => (0, u64::MAX),
    };
    let step = if want.is_some() { 4 << 20 } else { 64 << 20 };
    let b = b.min(a + step - 1).min(len.checked_sub(1)?);
    if a > b {
        return Some(Response::builder().status(StatusCode::RANGE_NOT_SATISFIABLE).header("Content-Range", format!("bytes */{len}")).body(Vec::new()).unwrap());
    }
    f.seek(SeekFrom::Start(a)).ok()?;
    let mut body = vec![0u8; (b - a + 1) as usize];
    f.read_exact(&mut body).ok()?;
    let whole = a == 0 && b + 1 == len && want.is_none();
    let mut r = reply(if whole { StatusCode::OK } else { StatusCode::PARTIAL_CONTENT }, kind, body);
    r.headers_mut().insert("Accept-Ranges", "bytes".parse().unwrap());
    if !whole {
        r.headers_mut().insert("Content-Range", format!("bytes {a}-{b}/{len}").parse().unwrap());
    }
    Some(r)
}

/* ---------- Window ---------- */

/// How the page knows where it's running
const OS: &str = if cfg!(windows) { "win" } else if cfg!(target_os = "ios") { "ios" } else { "mac" };

/// In tests, the index lives in the KEEPSKIP_DATA folder and the app opens alongside the real one
fn own() -> Option<PathBuf> {
    std::env::var_os("KEEPSKIP_DATA").map(PathBuf::from)
}

/// Folder for the page's own data. WebView2 lingers for a moment after its window closes, and reopening on the same folder can leave the window blank for over 10 seconds. Rotate between three folders and skip any that's in use.
#[cfg(windows)]
fn turn(dir: &Path, last: usize) -> (usize, PathBuf) {
    let at = |n: usize| if n == 0 { dir.to_path_buf() } else { dir.join(n.to_string()) };
    let n = (1..=3).map(|k| (last + k) % 3).find(|&n| !busy(&at(n))).unwrap_or((last + 1) % 3);
    (n, at(n))
}

/// WebView2 holds an exclusive lockfile while it uses a folder
#[cfg(windows)]
fn busy(dir: &Path) -> bool {
    let lock = dir.join("EBWebView").join("lockfile");
    lock.exists() && fs::OpenOptions::new().write(true).open(lock).is_err()
}

/// The page's background color, visible before the first paint and while resizing. Matches --bg in app.css.
fn ground(dark: bool) -> Color {
    if dark { Color(20, 22, 27, 255) } else { Color(241, 242, 244, 255) }
}

/// The theme chosen in Settings, or the system's if none was chosen
fn chosen(name: &str) -> Option<Theme> {
    match name {
        "light" => Some(Theme::Light),
        "dark" => Some(Theme::Dark),
        _ => None,
    }
}

/// Settings the page needs before it loads, so a dark window doesn't flash light and the wrong language never shows
fn first_look(set: &Settings) -> String {
    let first = ["mode", "lang", "hours", "motion", "clear", "zoom", "form"];
    let set: Settings = set.iter().filter(|(k, _)| first.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect();
    format!("((s, l) => {{ window.KEEP_SET = s; window.KEEP_LANGS = l; window.KEEP_OS = {OS:?}; const e = document.documentElement; if (e) e.dataset.theme = s.mode === 'dark' || s.mode !== 'light' && matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light'; }})({}, {})", json!(set), json!(os::languages()))
}

#[cfg(mobile)]
fn window(app: &tauri::App) -> tauri::Result<()> {
    let set = store::settings(&app.state::<Keep>().db.lock().unwrap()).unwrap_or_default();
    let theme = chosen(set.get("mode").map_or("", |m| m));
    let win = WebviewWindowBuilder::new(app, "main", WebviewUrl::default()).background_color(ground(theme == Some(Theme::Dark))).initialization_script(first_look(&set)).build()?;
    #[cfg(target_os = "ios")]
    win.with_webview(move |w| {
        os::settle(w.inner());
        os::shade(w.view_controller(), theme.map(|t| t == Theme::Dark));
        os::veil(w.view_controller());
    })?;
    #[cfg(target_os = "ios")]
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(12)); // In case the page never gets that far
        let _ = win.with_webview(|w| os::unveil(w.view_controller()));
    });
    Ok(())
}

#[cfg(desktop)]
fn window(app: &tauri::App) -> tauri::Result<()> {
    let keep = app.state::<Keep>();
    let last: Option<(f64, f64, bool)> = store::get(&keep.db.lock().unwrap(), "window").and_then(|s| serde_json::from_str(&s).ok());
    let (w, h, max) = last.unwrap_or((1320., 860., false));
    let set = store::settings(&keep.db.lock().unwrap()).unwrap_or_default();
    let theme = chosen(set.get("mode").map_or("", |m| m));
    let by = set.get("zoom").and_then(|z| z.parse::<f64>().ok()).unwrap_or(100.) / 100.;
    let felt = store::get(&keep.db.lock().unwrap(), "icon").filter(|n| n != "acrylic");
    #[cfg(windows)]
    let (web, next) = (store::get(&keep.db.lock().unwrap(), "web").and_then(|n| n.parse().ok()).unwrap_or(2), std::cell::Cell::new(0));
    let make = || {
        let mut win = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
            .title("Keepskip")
            .inner_size(w, h)
            .min_inner_size(LEAST.0, LEAST.1)
            .maximized(max)
            .background_color(ground(theme == Some(Theme::Dark)))
            .initialization_script(first_look(&set))
            .disable_drag_drop_handler();
        #[cfg(target_os = "macos")]
        {
            win = win.theme(theme);
        }
        #[cfg(windows)]
        {
            let dir = match own() { Some(d) => d.join("web"), None => app.path().app_local_data_dir()? };
            let (n, dir) = turn(&dir, web);
            next.set(n);
            // The first flags are wry's defaults. A hidden window's page gets the lowest priority, which delays startup on a busy computer, so turn that off.
            let args = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --disable-renderer-backgrounding";
            win = win.data_directory(dir).decorations(false).shadow(true).visible(false).additional_browser_args(args);
        }
        win.build()
    };
    // Reopening right after closing is refused (0x800700AA) while WebView2 cleans up the old page. Keep trying until it's done.
    let mut tries = 0;
    let win = loop {
        match make() {
            Ok(w) => break w,
            Err(e) if tries == 40 => return Err(e),
            Err(_) => tries += 1,
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    };
    #[cfg(windows)]
    let _ = store::set(&keep.db.lock().unwrap(), "web", &next.get().to_string());
    if theme.is_none() && win.theme().is_ok_and(|t| t == Theme::Dark) {
        let _ = win.set_background_color(Some(ground(true)));
    }
    if !max {
        let _ = shrink(&win);
    }
    if by != 1. {
        let _ = scale(&win, by);
    }
    if last.is_none() {
        let _ = win.center();
    }
    if !max {
        let _ = inside(&win);
    }
    if let Some(n) = felt {
        icon(app.handle().clone(), n);
    }
    // The page asks for the window once its first frame is ready. If it never does, show it after 4 seconds.
    #[cfg(windows)]
    {
        let late = win.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(4));
            appear(&late);
        });
    }
    let me = win.clone();
    win.on_window_event(move |e| {
        #[cfg(windows)]
        if let WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } = e {
            frame::place(&me);
        }
        if let WindowEvent::CloseRequested { .. } = e {
            let max = me.is_maximized().unwrap_or(false);
            let k = me.scale_factor().unwrap_or(1.);
            let keep = me.state::<Keep>();
            let db = keep.db.lock().unwrap();
            let size = if max { store::get(&db, "window").and_then(|s| serde_json::from_str::<(f64, f64, bool)>(&s).ok()).map(|l| (l.0, l.1)) } else { me.inner_size().ok().map(|s| (s.width as f64 / k, s.height as f64 / k)) };
            let (w, h) = size.unwrap_or((1320., 860.));
            let _ = store::set(&db, "window", &json!([w, h, max]).to_string());
        }
    });
    Ok(())
}

#[cfg(windows)]
fn appear(win: &tauri::WebviewWindow) {
    if !win.is_visible().unwrap_or(true) {
        let _ = win.show();
        let _ = win.set_focus();
    }
}

/// Keeps the window in step with the theme chosen in Settings. On a Mac this also colors the title bar, and on an iPhone the clock.
#[tauri::command]
fn mode(win: tauri::WebviewWindow, name: &str, dark: bool) -> Res<()> {
    #[cfg(target_os = "macos")]
    win.set_theme(chosen(name)).map_err(text)?;
    #[cfg(target_os = "ios")]
    {
        let theme = chosen(name).map(|t| t == Theme::Dark);
        win.with_webview(move |w| os::shade(w.view_controller(), theme)).map_err(text)?;
    }
    #[cfg(not(target_vendor = "apple"))]
    let _ = name;
    win.set_background_color(Some(ground(dark))).map_err(text)
}

/// Called by the window buttons drawn in the page
#[cfg(windows)]
#[tauri::command]
fn chrome(win: tauri::WebviewWindow, act: &str) -> Res<()> {
    match act {
        "show" => {
            appear(&win);
            Ok(())
        }
        "drag" => win.start_dragging(),
        "menu" => win.clone().run_on_main_thread(move || frame::menu(&win)),
        "min" => win.minimize(),
        "max" if frame::is_big(&win) => win.unmaximize(),
        "max" => win.maximize(),
        _ => win.close(),
    }
    .map_err(text)
}

/// Takes the maximize button's position and returns whether the window is maximized
#[cfg(windows)]
#[tauri::command]
fn cover(win: tauri::WebviewWindow, at: [f64; 3], tell: Channel<&'static str>) -> bool {
    frame::cover(&win, at, tell);
    frame::is_big(&win)
}

#[cfg(windows)]
#[tauri::command]
fn spot(win: tauri::WebviewWindow, at: [f64; 3]) {
    frame::spot(&win, at);
}

/// Menu bar wording, the same as in other Mac apps
#[cfg(any(target_os = "macos", test))]
fn terms(lang: &str) -> Vec<&'static str> {
    match lang {
        "ko" => "Keepskip에 관하여|서비스|Keepskip 가리기|기타 가리기|모두 보기|Keepskip 종료|파일|윈도우 닫기|편집|실행 취소|실행 복귀|오려두기|복사하기|붙여넣기|전체 선택|보기|전체 화면|윈도우|최소화|확대/축소",
        "ja" => "Keepskipについて|サービス|Keepskipを隠す|ほかを隠す|すべてを表示|Keepskipを終了|ファイル|ウインドウを閉じる|編集|取り消す|やり直す|カット|コピー|ペースト|すべてを選択|表示|フルスクリーン|ウインドウ|しまう|拡大/縮小",
        "zh-Hans" => "关于 Keepskip|服务|隐藏 Keepskip|隐藏其他|全部显示|退出 Keepskip|文件|关闭窗口|编辑|撤销|重做|剪切|拷贝|粘贴|全选|显示|全屏幕|窗口|最小化|缩放",
        "zh-Hant" => "關於 Keepskip|服務|隱藏 Keepskip|隱藏其他|全部顯示|結束 Keepskip|檔案|關閉視窗|編輯|還原|重做|剪下|拷貝|貼上|全選|顯示方式|全螢幕|視窗|縮到最小|縮放",
        "es" => "Acerca de Keepskip|Servicios|Ocultar Keepskip|Ocultar otros|Mostrar todo|Salir de Keepskip|Archivo|Cerrar ventana|Edición|Deshacer|Rehacer|Cortar|Copiar|Pegar|Seleccionar todo|Visualización|Pantalla completa|Ventana|Minimizar|Zoom",
        "fr" => "À propos de Keepskip|Services|Masquer Keepskip|Masquer les autres|Tout afficher|Quitter Keepskip|Fichier|Fermer la fenêtre|Édition|Annuler|Rétablir|Couper|Copier|Coller|Tout sélectionner|Présentation|Plein écran|Fenêtre|Placer dans le Dock|Réduire/agrandir",
        "de" => "Über Keepskip|Dienste|Keepskip ausblenden|Andere ausblenden|Alle einblenden|Keepskip beenden|Ablage|Fenster schließen|Bearbeiten|Widerrufen|Wiederholen|Ausschneiden|Kopieren|Einsetzen|Alles auswählen|Darstellung|Vollbild|Fenster|Im Dock ablegen|Zoomen",
        _ => "About Keepskip|Services|Hide Keepskip|Hide Others|Show All|Quit Keepskip|File|Close Window|Edit|Undo|Redo|Cut|Copy|Paste|Select All|View|Full Screen|Window|Minimize|Zoom",
    }
    .split('|')
    .collect()
}

#[cfg(any(target_os = "macos", test))]
fn menu(app: &AppHandle, lang: &str) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    use tauri::menu::{AboutMetadata, Menu, PredefinedMenuItem as P, Submenu, WINDOW_SUBMENU_ID};
    let info = app.package_info();
    let about = AboutMetadata { name: Some("Keepskip".into()), version: Some(info.version.to_string()), copyright: app.config().bundle.copyright.clone(), ..Default::default() };
    let line = || P::separator(app);
    let w = terms(lang);
    let t = |i: usize| Some(w[i]);
    Menu::with_items(app, &[
        &Submenu::with_items(app, "Keepskip", true, &[
            &P::about(app, t(0), Some(about))?, &line()?, &P::services(app, t(1))?, &line()?,
            &P::hide(app, t(2))?, &P::hide_others(app, t(3))?, &P::show_all(app, t(4))?, &line()?, &P::quit(app, t(5))?,
        ])?,
        &Submenu::with_items(app, w[6], true, &[&P::close_window(app, t(7))?])?,
        &Submenu::with_items(app, w[8], true, &[
            &P::undo(app, t(9))?, &P::redo(app, t(10))?, &line()?,
            &P::cut(app, t(11))?, &P::copy(app, t(12))?, &P::paste(app, t(13))?, &P::select_all(app, t(14))?,
        ])?,
        &Submenu::with_items(app, w[15], true, &[&P::fullscreen(app, t(16))?])?,
        &Submenu::with_id_and_items(app, WINDOW_SUBMENU_ID, w[17], true, &[&P::minimize(app, t(18))?, &P::maximize(app, t(19))?])?,
    ])
}

/// Switches the menu to the app's language
#[cfg(target_os = "macos")]
#[tauri::command]
fn words(app: AppHandle, lang: String) {
    if let Ok(m) = menu(&app, &lang) {
        app.set_menu(m).ok();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg_attr(mobile, allow(unused_mut))]
    let mut app = tauri::Builder::default();
    #[cfg(target_os = "macos")]
    {
        app = app.menu(|app| menu(app, "en"));
    }
    #[cfg(desktop)]
    if own().is_none() {
        app = app.plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }));
    }
    app.plugin(tauri_plugin_dialog::init())
        .register_asynchronous_uri_scheme_protocol("ks", |ctx, req, to| {
            let app = ctx.app_handle().clone();
            app.state::<Keep>().pool.clone().run(move || match serve(&app.state::<Keep>(), &req, false) {
                Some(r) => to.respond(r),
                None => app.state::<Keep>().far.clone().run(move || {
                    if let Some(r) = serve(&app.state::<Keep>(), &req, true) {
                        to.respond(r);
                    }
                }),
            });
        })
        .setup(|app| {
            let own = own();
            let data = match &own { Some(d) => d.clone(), None => app.path().app_data_dir()? };
            let cache = match &own { Some(d) => d.join("thumbs"), None => app.path().app_cache_dir()?.join("thumbs") };
            fs::create_dir_all(&data)?;
            let db = store::open(&data.join("keepskip.db"))?;
            #[cfg(target_os = "ios")]
            let db = {
                let mut db = db;
                reopen(&mut db)?;
                db
            };
            files::recover(&db, &cache)?;
            app.manage(Keep { db: Mutex::new(db), cache, pool: Pool::fit(), far: Pool::new(if cfg!(target_os = "ios") { 6 } else { 0 }), reading: Mutex::new(()), wait: Default::default(), stop: AtomicBool::new(false), halt: AtomicBool::new(false), look: Default::default(), nobin: Default::default(), glance: Default::default() });
            window(app)?;
            let app = app.handle().clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_secs(30)); // Not while the app is starting
                pics::trim(&app.state::<Keep>().cache, if cfg!(mobile) { 128 << 20 } else { 512 << 20 });
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![boot, items, folders, save, album, names, permit, #[cfg(target_os = "ios")] leave, #[cfg(target_os = "ios")] unveil, #[cfg(target_os = "ios")] buzz, pick, connect, disconnect, sources, aside, read, stop, delete, hide, pages, shape, #[cfg(desktop)] icon, look, unlook, glance, body, grep, open, reveal, visit, alike, mode, #[cfg(desktop)] zoom, usage, sweep, backup, restore, #[cfg(windows)] chrome, #[cfg(windows)] cover, #[cfg(windows)] spot, #[cfg(target_os = "macos")] words, halt, settle, found, rename, show, tiles, near])
        .run(tauri::generate_context!())
        .expect("could not start the app");
}

#[cfg(all(test, windows))]
mod tests {
    #[test]
    fn finds_the_folder_a_file_is_in() {
        let dir = std::env::temp_dir().join(format!("keepskip folder {}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("Summer & photos (1).jpg");
        std::fs::write(&f, b"x").unwrap();
        assert_eq!(super::place(f.clone()), Some(f.clone()));
        assert_eq!(super::place(format!("{}|3", f.display()).into()), Some(f.clone()));
        assert_eq!(super::place(dir.join("missing.jpg")), None);
        assert_eq!(super::place("stickies|abc".into()), None);
        assert!(super::os::found(&f) && !super::os::found(&dir.join("missing.jpg")));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    use super::*;
    use std::os::windows::fs::OpenOptionsExt;

    #[test]
    fn opens_only_release_pages() {
        assert!(visit("https://example.com/".into()).is_err());
    }

    #[test]
    fn menu_has_every_term() {
        let _ = menu; // The Mac build can't run here, so this only checks that it compiles
        for l in ["ko", "en", "ja", "zh-Hans", "zh-Hant", "es", "fr", "de"] {
            assert_eq!(terms(l).len(), 20, "{l}");
        }
    }

    #[test]
    fn window_fits_small_screens() {
        assert_eq!((fit(1320., 1920., 900.), fit(860., 1032., 560.)), (1320., 860.)); // 1920×1080
        assert_eq!((fit(1320., 1280., 900.), fit(860., 672., 560.)), (1248., 640.)); // 1920×1080 at 150%
        assert_eq!((fit(1320., 911., 900.), fit(860., 540., 560.)), (900., 540.)); // Smaller than the least size
    }

    #[test]
    fn turns_past_busy_folders() {
        let dir = std::env::temp_dir().join(format!("keepskip-turn-{}", std::process::id()));
        let hold = |d: PathBuf| {
            fs::create_dir_all(d.join("EBWebView")).unwrap();
            fs::OpenOptions::new().write(true).create(true).truncate(true).share_mode(1).open(d.join("EBWebView").join("lockfile")).unwrap()
        };
        assert_eq!(turn(&dir, 2), (0, dir.clone()));
        let first = hold(dir.join("1"));
        assert_eq!(turn(&dir, 0).0, 2);
        let both = hold(dir.join("2"));
        assert_eq!(turn(&dir, 0).0, 0);
        drop((first, both)); // A lockfile left behind by a crash doesn't make the folder usable
        assert_eq!(turn(&dir, 0).0, 1);
        fs::remove_dir_all(&dir).unwrap();
    }
}

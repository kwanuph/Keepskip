mod files;
#[cfg(windows)]
mod frame;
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

use pics::Pool;
use rusqlite::{Connection, OptionalExtension};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use tauri::http::{Request, Response, StatusCode};
#[cfg(windows)]
use tauri::image::Image;
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_dialog::DialogExt;

/// 앱이 도는 동안 함께 쓰는 것
pub struct Keep {
    pub db: Mutex<Connection>,
    /// 작은 그림을 두는 곳
    pub cache: PathBuf,
    pub pool: Pool,
    /// 폴더를 읽는 동안에는 파일을 지우거나 옮기지 않는다
    pub reading: Mutex<()>,
    pub stop: AtomicBool,
    /// 더 찾기를 시작하거나 멈출 때마다 하나씩 올린다
    pub look: AtomicUsize,
    /// 휴지통으로 가지 않는다고 확인된 파일
    pub nobin: Mutex<HashSet<i64>>,
}

type Res<T> = Result<T, String>;

fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/* ---------- 저장 위치 ---------- */

/// 앱을 시험할 때는 KEEPSKIP_HOME에 적은 폴더를 사용자 폴더 대신 쓴다
fn homes(app: &AppHandle) -> Vec<(&'static str, &'static str, Option<PathBuf>)> {
    let p = app.path();
    let fake = std::env::var_os("KEEPSKIP_HOME").map(PathBuf::from);
    let at = |real: tauri::Result<PathBuf>, name: &str| match &fake {
        Some(h) => Some(h.join(name)),
        None => real.ok(),
    };
    let pictures = at(p.picture_dir(), "Pictures");
    let shots = if fake.is_none() { os::screenshots() } else { None }.or(pictures.as_ref().map(|d| d.join("Screenshots")));
    let mut l = vec![("pic", "사진 폴더", pictures)];
    if cfg!(windows) {
        l.push(("sh", "스크린샷 폴더", shots));
    }
    l.extend([
        ("vi", if cfg!(windows) { "동영상 폴더" } else { "동영상" }, at(p.video_dir(), "Videos")),
        ("dl", "다운로드", at(p.download_dir(), "Downloads")),
        ("dt", if cfg!(windows) { "바탕 화면" } else { "데스크탑" }, at(p.desktop_dir(), "Desktop")),
        ("dc", if cfg!(windows) { "문서" } else { "문서 폴더" }, at(p.document_dir(), "Documents")),
    ]);
    l
}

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
        out.push(json!({ "id": "an", "name": "Apple 메모", "path": notes::APPLE, "say": "이 Mac의 메모 앱" }));
    }
    if notes::sticky_at().is_some() {
        out.push(json!({ "id": "an", "name": "스티커 메모", "path": notes::STICKY, "say": "이 PC의 스티커 메모 앱" }));
    }
    out
}

/// 정리한 파일을 실제로 옮겨 담을 폴더. 고르지 않았으면 사진 폴더 안의 Keepskip을 쓴다
fn root(app: &AppHandle, db: &Connection) -> PathBuf {
    store::get(db, "root").map(PathBuf::from).unwrap_or_else(|| homes(app).into_iter().find_map(|h| h.2).unwrap_or_default().join("Keepskip"))
}

/* ---------- 화면에서 부르는 일 ---------- */

#[tauri::command]
fn boot(app: AppHandle, keep: State<Keep>) -> Res<Value> {
    let db = keep.db.lock().unwrap();
    let set: std::collections::HashMap<String, String> = db.prepare("select key, value from setting").map_err(text)?.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map_err(text)?.collect::<Result<_, _>>().map_err(text)?;
    let root = root(&app, &db);
    Ok(json!({ "os": if cfg!(windows) { "win" } else { "mac" }, "name": os::NAME, "manager": os::MANAGER, "places": places(&app), "sources": store::sources(&db).map_err(text)?, "folders": store::folders(&db).map_err(text)?, "root": root, "rootCloud": store::cloud_of(&root), "set": set, "test": std::env::var_os("KEEPSKIP_HOME").is_some() }))
}

#[tauri::command]
fn items(keep: State<Keep>) -> Res<tauri::ipc::Response> {
    Ok(tauri::ipc::Response::new(store::items(&keep.db.lock().unwrap()).map_err(text)?))
}

#[tauri::command]
fn save(keep: State<Keep>, change: store::Change) -> Res<()> {
    store::save(&mut keep.db.lock().unwrap(), change).map_err(text)
}

/// 폴더 고르는 창을 띄운다
#[tauri::command]
async fn pick(app: AppHandle, title: String) -> Option<Value> {
    let p = tauri::async_runtime::spawn_blocking(move || app.dialog().file().set_title(title).blocking_pick_folder()).await.ok()??.into_path().ok()?;
    let name = scan::joined(&p.file_name().map(|n| n.to_string_lossy()).unwrap_or(p.to_string_lossy()));
    Some(json!({ "id": "my", "name": name, "path": p, "cloud": store::cloud_of(&p) }))
}

#[tauri::command]
fn connect(keep: State<Keep>, path: PathBuf, name: String) -> Res<i64> {
    let path = path.to_str().ok_or("off")?;
    let db = keep.db.lock().unwrap();
    db.execute("insert into source (path, name) values (?, ?) on conflict (path) do update set root = 0, name = excluded.name", [path, &name]).map_err(text)?;
    db.query_row("select id from source where path = ?", [path], |r| r.get(0)).map_err(text)
}

#[tauri::command]
fn sources(keep: State<Keep>) -> Res<Vec<store::Source>> {
    store::sources(&keep.db.lock().unwrap()).map_err(text)
}

/// 처음 실행에서 골랐다가 뺀 폴더를 기록에서 지운다
#[tauri::command]
fn disconnect(keep: State<Keep>, id: i64) -> Res<()> {
    store::disconnect(&mut keep.db.lock().unwrap(), id).map_err(text)
}

/// 목록에 없는 폴더 가운데 고른 종류의 파일이 모인 곳을 찾는다
#[tauri::command]
async fn look(app: AppHandle, kinds: Vec<String>, tell: Channel<usize>) -> Res<Option<Vec<look::Place>>> {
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
            skip.push(root(&app, &db));
        }
        let mut last = std::time::Instant::now();
        Ok(look::look(&roots, &open, &skip, &kinds, os::steam(), &mut |n| {
            if last.elapsed().as_millis() > 120 {
                last = std::time::Instant::now();
                let _ = tell.send(n);
            }
            keep.look.load(Ordering::Relaxed) == me
        }))
    }).await.map_err(text)?
}

#[tauri::command]
fn unlook(keep: State<Keep>) {
    keep.look.fetch_add(1, Ordering::Relaxed);
}

/// 메모 하나의 글 전체
#[tauri::command]
fn body(keep: State<Keep>, id: i64) -> Res<Option<String>> {
    store::body(&keep.db.lock().unwrap(), id).map_err(text)
}

#[tauri::command]
fn grep(keep: State<Keep>, words: Vec<String>) -> Res<Vec<i64>> {
    store::grep(&keep.db.lock().unwrap(), &words).map_err(text)
}

/// 앱에서 재생할 수 없는 동영상과 녹음을 이 컴퓨터가 쓰는 프로그램으로 연다
#[tauri::command]
fn open(keep: State<Keep>, id: i64) -> Res<()> {
    let path = find(&keep, id).filter(|f| !f.cloud).ok_or("gone")?.path;
    if !path.to_str().and_then(scan::kind).is_some_and(|k| k == "video" || k == "voice") {
        return Err("kind".into());
    }
    if os::open(&path) { Ok(()) } else { Err("busy".into()) }
}

/// 읽는 것을 멈춘다
#[tauri::command]
fn stop(keep: State<Keep>) {
    keep.stop.store(true, Ordering::Relaxed);
}

/// 폴더 하나를 읽는다. 찾은 개수를 도중에 알려 준다. `quiet`는 사용자가 시키지 않았을 때다
#[tauri::command]
async fn read(app: AppHandle, source: i64, quiet: bool, tell: Channel<(usize, usize)>) -> Res<Value> {
    tauri::async_runtime::spawn_blocking(move || {
        // Apple 메모를 읽으면 메모 앱이 열린다. 시키지 않았는데 열리지 않게, 이미 열려 있을 때만 읽는다
        if quiet && !os::notes_open() && app.state::<Keep>().db.lock().unwrap().query_row("select path from source where id = ?", [source], |r| r.get::<_, String>(0)).is_ok_and(|p| p == notes::APPLE) {
            return Ok(json!({ "fresh": 0, "gone": 0 }));
        }
        let r = store::read(&app.state::<Keep>(), source, &|n, all| {
            let _ = tell.send((n, all));
        })?;
        Ok(json!({ "fresh": r.fresh, "gone": r.gone }))
    }).await.map_err(text)?
}

#[tauri::command]
async fn delete(app: AppHandle, ids: Vec<i64>, hard: bool, tell: Channel<usize>) -> Res<Vec<files::Done>> {
    tauri::async_runtime::spawn_blocking(move || {
        let keep = app.state::<Keep>();
        let _one = keep.reading.lock().unwrap();
        files::delete(&keep, &ids, hard, &|n| {
            let _ = tell.send(n);
        }).map_err(text)
    }).await.map_err(text)?
}

#[tauri::command]
async fn relocate(app: AppHandle, list: Vec<files::Move>, tell: Channel<usize>) -> Res<files::Moved> {
    tauri::async_runtime::spawn_blocking(move || {
        let keep = app.state::<Keep>();
        let _one = keep.reading.lock().unwrap();
        let root = root(&app, &keep.db.lock().unwrap());
        files::relocate(&keep, &root, &list, &|n| {
            let _ = tell.send(n);
        })
    }).await.map_err(text)?
}

#[tauri::command]
async fn unmove(app: AppHandle, batch: i64) -> Res<Vec<files::Done>> {
    tauri::async_runtime::spawn_blocking(move || {
        let keep = app.state::<Keep>();
        let _one = keep.reading.lock().unwrap();
        files::undo(&keep, batch).map_err(text)
    }).await.map_err(text)?
}

/// 메모 앱의 메모는 원본을 두고 Keepskip에서만 뺀다
#[tauri::command]
fn hide(keep: State<Keep>, ids: Vec<i64>) -> Res<()> {
    let mut db = keep.db.lock().unwrap();
    let tx = db.transaction().map_err(text)?;
    for id in ids {
        store::hide(&tx, id).map_err(text)?;
    }
    tx.commit().map_err(text)
}

/// 고른 로고를 창과 작업 표시줄에 쓴다. Mac에서는 Dock에 쓴다
#[tauri::command]
fn icon(app: AppHandle, name: String) {
    #[cfg(target_os = "macos")]
    let _ = app.run_on_main_thread(move || os::dock((name == "felt").then_some(&include_bytes!("../icons/felt.png")[..])));
    #[cfg(windows)]
    if let Some(w) = app.get_webview_window("main") {
        let _ = face(&name).map(|i| w.set_icon(i));
    }
}

#[cfg(windows)]
fn face(name: &str) -> Option<Image<'static>> {
    let b: &[u8] = if name == "felt" { include_bytes!("../icons/felt.png") } else { include_bytes!("../icons/128x128@2x.png") };
    let i = image::load_from_memory(b).ok()?.into_rgba8();
    let (w, h) = i.dimensions();
    Some(Image::new_owned(i.into_raw(), w, h))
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

/// 작은 그림을 보고 알게 된 가로세로를 적어 둔다
#[tauri::command]
fn shape(keep: State<Keep>, list: Vec<(i64, i64, i64)>) -> Res<()> {
    let mut db = keep.db.lock().unwrap();
    let tx = db.transaction().map_err(text)?;
    for (id, w, h) in list {
        tx.execute("update file set w = ?, h = ? where id = ?", [w, h, id]).map_err(text)?;
    }
    tx.commit().map_err(text)
}

/* ---------- 그림과 소리 ---------- */

struct Spot {
    path: PathBuf,
    mtime: i64,
    cloud: bool,
}

fn find(keep: &Keep, id: i64) -> Option<Spot> {
    keep.db.lock().unwrap().query_row("select path, mtime, cloud from file where id = ?", [id], |r| Ok(Spot { path: PathBuf::from(r.get::<_, String>(0)?), mtime: r.get(1)?, cloud: r.get(2)? })).optional().ok()?
}

/// 그림과 소리를 읽을 수 있는 화면은 앱의 창뿐이다
const PAGE: &str = if cfg!(windows) { "http://tauri.localhost" } else { "tauri://localhost" };

fn reply(code: StatusCode, kind: &str, body: Vec<u8>) -> Response<Vec<u8>> {
    Response::builder().status(code).header("Content-Type", kind).header("Access-Control-Allow-Origin", PAGE).header("Cache-Control", "private, max-age=600").body(body).unwrap()
}

/// ks://localhost/t/번호 작은 그림, /v/번호/크기 큰 그림, /p/번호/쪽/크기 PDF의 쪽, /f/번호 소리와 동영상
fn serve(keep: &Keep, req: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let none = || reply(StatusCode::NOT_FOUND, "text/plain", Vec::new());
    let part: Vec<&str> = req.uri().path().trim_matches('/').split('/').collect();
    let num = |i: usize| part.get(i).and_then(|s| s.split('?').next()?.parse::<i64>().ok());
    let Some(spot) = num(1).and_then(|id| find(keep, id)) else { return none() };
    let size = |i: usize| num(i).unwrap_or(1024).clamp(64, 4096) as u32;
    let jpg = |b: Option<Vec<u8>>| b.map(|b| reply(StatusCode::OK, "image/jpeg", b)).unwrap_or_else(none);
    match part[0] {
        "t" => jpg(pics::small(&keep.cache, num(1).unwrap(), spot.mtime, &spot.path, spot.cloud)),
        "v" => jpg(pics::view(&spot.path, size(2), spot.cloud).and_then(|i| pics::jpeg(&i, 88))),
        "p" if !spot.cloud => jpg(os::page(&spot.path, num(2).unwrap_or(0) as u32, size(3)).and_then(|i| pics::jpeg(&i, 88))),
        "f" if !spot.cloud => stream(&spot.path, req).unwrap_or_else(none),
        _ => none(),
    }
}

/// 소리와 동영상은 필요한 만큼씩 나눠 보낸다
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

/* ---------- 창 ---------- */

/// 앱을 시험할 때는 KEEPSKIP_DATA에 적은 폴더에 기록을 두고, 쓰던 앱과 따로 연다
fn own() -> Option<PathBuf> {
    std::env::var_os("KEEPSKIP_DATA").map(PathBuf::from)
}

/// 화면 기록을 둘 폴더. 앞에 켰던 앱의 WebView2는 창을 닫은 뒤에도 잠깐 남고, 그때 같은 폴더로 켜면 창이 10초 넘게 빈 채로 있기도 한다. 세 폴더를 돌아가며 쓰고 쓰는 중인 것은 건너뛴다
#[cfg(windows)]
fn turn(dir: &Path, last: usize) -> (usize, PathBuf) {
    let at = |n: usize| if n == 0 { dir.to_path_buf() } else { dir.join(n.to_string()) };
    let n = (1..=3).map(|k| (last + k) % 3).find(|&n| !busy(&at(n))).unwrap_or((last + 1) % 3);
    (n, at(n))
}

/// WebView2는 폴더를 쓰는 동안 lockfile을 혼자 열어 둔다
#[cfg(windows)]
fn busy(dir: &Path) -> bool {
    let lock = dir.join("EBWebView").join("lockfile");
    lock.exists() && fs::OpenOptions::new().write(true).open(lock).is_err()
}

fn window(app: &tauri::App) -> tauri::Result<()> {
    let keep = app.state::<Keep>();
    let last: Option<(f64, f64, bool)> = store::get(&keep.db.lock().unwrap(), "window").and_then(|s| serde_json::from_str(&s).ok());
    let (w, h, max) = last.unwrap_or((1320., 860., false));
    let felt = store::get(&keep.db.lock().unwrap(), "icon").filter(|n| n != "acrylic");
    #[cfg(windows)]
    let (web, next) = (store::get(&keep.db.lock().unwrap(), "web").and_then(|n| n.parse().ok()).unwrap_or(2), std::cell::Cell::new(0));
    let make = || {
        let mut win = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
            .title("Keepskip")
            .inner_size(w, h)
            .min_inner_size(900., 560.)
            .maximized(max)
            .background_color(tauri::window::Color(241, 242, 244, 255))
            .disable_drag_drop_handler();
        #[cfg(windows)]
        {
            let dir = match own() { Some(d) => d.join("web"), None => app.path().app_local_data_dir()? };
            let (n, dir) = turn(&dir, web);
            next.set(n);
            // 앞의 것은 wry가 원래 쓰는 값. 숨긴 창의 화면은 우선순위가 가장 낮아져서 컴퓨터가 바쁘면 준비가 밀리므로 막는다
            let args = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --disable-renderer-backgrounding";
            win = win.data_directory(dir).decorations(false).shadow(true).visible(false).additional_browser_args(args);
        }
        win.build()
    };
    // 앱을 닫고 바로 다시 켜면 WebView2가 앞 화면을 정리하는 동안 거절한다(0x800700AA). 정리될 때까지 다시 연다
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
    if last.is_none() {
        let _ = win.center();
    }
    if let Some(n) = felt {
        icon(app.handle().clone(), n);
    }
    // 화면이 첫 그림을 그릴 준비를 마치면 창을 띄워 달라고 한다. 소식이 없어도 4초 뒤에는 띄운다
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

/// 화면에 그린 창 단추가 부른다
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

/// 최대화 단추를 그린 자리를 받고, 지금 최대화되어 있는지 알린다
#[cfg(windows)]
#[tauri::command]
fn cover(win: tauri::WebviewWindow, at: [f64; 3], tell: Channel<&'static str>) -> bool {
    frame::cover(&win, at, tell);
    frame::is_big(&win)
}

/// 화면 맨 위의 메뉴. 말은 macOS가 쓰는 것을 따른다
#[cfg(target_os = "macos")]
fn menu(app: &AppHandle) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    use tauri::menu::{AboutMetadata, Menu, PredefinedMenuItem as P, Submenu, WINDOW_SUBMENU_ID};
    let info = app.package_info();
    let about = AboutMetadata { name: Some("Keepskip".into()), version: Some(info.version.to_string()), copyright: app.config().bundle.copyright.clone(), ..Default::default() };
    let line = || P::separator(app);
    Menu::with_items(app, &[
        &Submenu::with_items(app, "Keepskip", true, &[
            &P::about(app, Some("Keepskip에 관하여"), Some(about))?, &line()?, &P::services(app, Some("서비스"))?, &line()?,
            &P::hide(app, Some("Keepskip 가리기"))?, &P::hide_others(app, Some("기타 가리기"))?, &P::show_all(app, Some("모두 보기"))?, &line()?, &P::quit(app, Some("Keepskip 종료"))?,
        ])?,
        &Submenu::with_items(app, "파일", true, &[&P::close_window(app, Some("윈도우 닫기"))?])?,
        &Submenu::with_items(app, "편집", true, &[
            &P::undo(app, Some("실행 취소"))?, &P::redo(app, Some("실행 복귀"))?, &line()?,
            &P::cut(app, Some("오려두기"))?, &P::copy(app, Some("복사하기"))?, &P::paste(app, Some("붙여넣기"))?, &P::select_all(app, Some("전체 선택"))?,
        ])?,
        &Submenu::with_items(app, "보기", true, &[&P::fullscreen(app, Some("전체 화면"))?])?,
        &Submenu::with_id_and_items(app, WINDOW_SUBMENU_ID, "윈도우", true, &[&P::minimize(app, Some("최소화"))?, &P::maximize(app, Some("확대/축소"))?])?,
    ])
}

pub fn run() {
    let mut app = tauri::Builder::default();
    #[cfg(target_os = "macos")]
    {
        app = app.menu(menu);
    }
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
            app.state::<Keep>().pool.clone().run(move || to.respond(serve(&app.state::<Keep>(), &req)));
        })
        .setup(|app| {
            let own = own();
            let data = match &own { Some(d) => d.clone(), None => app.path().app_data_dir()? };
            let cache = match &own { Some(d) => d.join("thumbs"), None => app.path().app_cache_dir()?.join("thumbs") };
            fs::create_dir_all(&data)?;
            let db = store::open(&data.join("keepskip.db"))?;
            files::recover(&db, &cache)?;
            app.manage(Keep { db: Mutex::new(db), cache, pool: Pool::new(6), reading: Mutex::new(()), stop: AtomicBool::new(false), look: Default::default(), nobin: Default::default() });
            window(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![boot, items, save, pick, connect, disconnect, sources, read, stop, delete, relocate, unmove, hide, pages, shape, icon, look, unlook, body, grep, open, #[cfg(windows)] chrome, #[cfg(windows)] cover])
        .run(tauri::generate_context!())
        .expect("앱을 시작하지 못했습니다");
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::os::windows::fs::OpenOptionsExt;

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
        drop((first, both)); // 앱이 갑자기 꺼져 lockfile만 남은 폴더는 쓸 수 있다
        assert_eq!(turn(&dir, 0).0, 1);
        fs::remove_dir_all(&dir).unwrap();
    }
}

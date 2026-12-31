//! Creates sample files in a temporary folder and runs reading, moving, undoing and deleting from start to finish

use crate::{Keep, files, os, pics, store};
use image::{Rgb, RgbImage};
use std::fs;
use std::path::{Path, PathBuf};
use unicode_normalization::UnicodeNormalization;

struct Bench {
    dir: PathBuf,
    keep: Keep,
}

impl Drop for Bench {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn picture(p: &Path, n: u8) {
    RgbImage::from_fn(400, 300, |x, y| Rgb([n, (x / 2) as u8, (y / 2) as u8])).save(p).unwrap();
}

fn bench(name: &str) -> Bench {
    let dir = std::env::temp_dir().join(format!("keepskip-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("Photos/Trip")).unwrap();
    let db = store::open(&dir.join("test.db")).unwrap();
    let keep = Keep { db: db.into(), cache: dir.join("cache"), pool: pics::Pool::new(1), reading: Default::default(), wait: Default::default(), stop: Default::default(), look: Default::default(), nobin: Default::default(), glance: Default::default() };
    Bench { dir, keep }
}

impl Bench {
    fn connect(&self, dir: &Path) -> i64 {
        let db = self.keep.db.lock().unwrap();
        store::set(&db, "picks", "photo shot memo doc").unwrap();
        db.execute("insert into source (path, name) values (?, 'Photos')", [dir.to_str().unwrap()]).unwrap();
        db.last_insert_rowid()
    }
    fn read(&self, source: i64) -> usize {
        store::read(&self.keep, source, false, &|_, _, _, _| {}).unwrap().fresh
    }
    fn items(&self) -> Vec<serde_json::Value> {
        serde_json::from_str(&store::items(&self.keep.db.lock().unwrap()).unwrap()).unwrap()
    }
    fn id(&self, name: &str) -> i64 {
        self.items().iter().find(|i| i["sp"][0]["n"] == name).unwrap_or_else(|| panic!("{name} missing"))["id"].as_i64().unwrap()
    }
}

fn tree(dir: &Path) -> Vec<(PathBuf, Vec<u8>, std::time::SystemTime)> {
    let mut out = Vec::new();
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(d) = dirs.pop() {
        for e in fs::read_dir(d).unwrap().flatten() {
            if e.path().is_dir() { dirs.push(e.path()) } else { out.push((e.path(), fs::read(e.path()).unwrap(), e.metadata().unwrap().modified().unwrap())) }
        }
    }
    out.sort();
    out
}

#[test]
fn read_move_undo() {
    let b = bench("move");
    let from = b.dir.join("Photos");
    picture(&from.join("IMG_1.jpg"), 10);
    fs::write(from.join("IMG_1.mov"), [7u8; 900]).unwrap();
    picture(&from.join("Trip/IMG_1.jpg"), 20);
    let apart: String = "스크린샷 2025-07-19 오후 3.12.45.png".nfd().collect();
    picture(&from.join(&apart), 30);
    fs::write(from.join("Groceries.txt"), "Milk, eggs, bread, apples, onions, tofu, olive oil, soap, batteries").unwrap();
    let s = b.connect(&from);
    assert_eq!(b.read(s), 5);
    let all = b.items();
    assert_eq!(all.len(), 4); // A Live Photo's video and photo are one item
    let shot = all.iter().find(|i| i["k"] == "shot").expect("a screenshot with a decomposed name");
    assert_eq!(shot["sp"][0]["n"], "스크린샷 2025-07-19 오후 3.12.45.png");
    assert_eq!(shot["t"], 1_752_937_965_000_i64); // 2025-07-19 15:12:45

    let before = tree(&from);
    let root = b.dir.join("Keepskip");
    let both: Vec<i64> = all.iter().filter(|i| i["sp"][0]["n"] == "IMG_1.jpg").map(|i| i["id"].as_i64().unwrap()).collect();
    let list = serde_json::json!([{ "id": both[0], "folder": "Road trip" }, { "id": both[1], "folder": "Road trip" }, { "id": shot["id"], "folder": "Screens: all" }]);
    let moved = files::relocate(&b.keep, &root, &serde_json::from_value::<Vec<files::Move>>(list).unwrap(), &|_| {}).unwrap();
    assert!(moved.list.iter().all(|d| d.ok), "{:?}", moved.list.iter().map(|d| d.why).collect::<Vec<_>>());
    for p in ["Road trip/IMG_1.jpg", "Road trip/IMG_1.mov", "Road trip/IMG_1 (2).jpg"] {
        assert!(root.join(p).is_file(), "{p}");
    }
    assert!(root.join("Screens all").join(&apart).is_file());
    assert_eq!(tree(&from).len(), 1);
    let kept = |t: Vec<(PathBuf, Vec<u8>, std::time::SystemTime)>| { let mut l: Vec<_> = t.into_iter().map(|f| (f.1, f.2)).collect(); l.sort(); l };
    assert_eq!(kept(tree(&root).into_iter().chain(tree(&from)).collect()), kept(before.clone()));
    assert_eq!(b.read(s), 0); // Reading again after a move doesn't turn up new files

    assert!(files::undo(&b.keep, moved.batch, &|_| {}).unwrap().iter().all(|d| d.ok));
    assert_eq!(tree(&from), before);
    assert!(!root.join("Road trip").exists());
}

#[test]
fn never_overwrites() {
    let b = bench("name");
    let (x, y) = (b.dir.join("a.txt"), b.dir.join("b.txt"));
    fs::write(&x, "one").unwrap();
    fs::write(&y, "two").unwrap();
    assert!(os::rename_new(&x, &y).is_err());
    assert_eq!((fs::read_to_string(&x).unwrap(), fs::read_to_string(&y).unwrap()), ("one".into(), "two".into()));
    os::rename_new(&x, &b.dir.join("c.txt")).unwrap();
    assert!(!x.exists());
}

#[test]
fn changed_files_stay() {
    let b = bench("changed");
    let from = b.dir.join("Photos");
    picture(&from.join("a.jpg"), 1);
    let s = b.connect(&from);
    b.read(s);
    picture(&from.join("a.jpg"), 200);
    fs::OpenOptions::new().append(true).open(from.join("a.jpg")).unwrap().set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(9)).unwrap();
    let r = files::delete(&b.keep, &[b.id("a.jpg")], false, &|_| {}).unwrap();
    assert_eq!(r[0].why, Some("changed"));
    assert!(from.join("a.jpg").exists());
}

/// Reads exported notes and an Obsidian vault, and checks that choices survive a second read
#[test]
fn memos() {
    let b = bench("memos");
    let from = b.dir.join("Documents");
    let enex = |two: &str| {
        let note = |t: &str, d: &str| format!("<note><title>{t}</title><content><![CDATA[<en-note><div>{t} text</div></en-note>]]></content><created>{d}T010203Z</created></note>");
        fs::write(from.join("Exported notes.enex"), format!("<?xml version=\"1.0\"?><en-export>{}{two}</en-export>", note("First note", "20240301"))).unwrap();
        note("Second note", "20240302")
    };
    fs::create_dir_all(from.join("Keep")).unwrap();
    let two = enex("");
    enex(&two);
    fs::write(from.join("Keep/Groceries.json"), r#"{"title":"Groceries","textContent":"Milk","createdTimestampUsec":1752912725000000,"userEditedTimestampUsec":1752922725000000}"#).unwrap();
    fs::write(from.join("Keep/Labels.json"), r#"{"labels":[]}"#).unwrap();
    fs::create_dir_all(from.join("Vault/.obsidian")).unwrap();
    fs::write(from.join("Vault/Lisbon.md"), format!("---\ncreated: 2025-07-19 08:12\nupdated: 2025-08-13 21:00\n---\nTram {} the end", "가".repeat(3000))).unwrap();
    fs::write(from.join("short.txt"), "Short").unwrap();
    let s = b.connect(&from);
    assert_eq!(b.read(s), 5);
    let all = b.items();
    let of = |n: &str| all.iter().find(|i| i["sp"][0]["n"] == n).unwrap_or_else(|| panic!("{n} missing"));
    assert_eq!(all.len(), 5);
    assert_eq!((of("First note")["b"].as_str(), of("First note")["sp"][0]["a"].as_str(), of("First note")["sp"][0]["d"].as_str()), (Some("First note\n\nFirst note text"), Some("Evernote"), Some("Exported notes.enex")));
    assert_eq!((of("Groceries")["sp"][0]["a"].as_str(), of("Groceries")["e"].as_i64().unwrap() - of("Groceries")["t"].as_i64().unwrap()), (Some("Google Keep"), 10_000_000));
    let vault = of("Lisbon.md");
    assert_eq!((vault["sp"][0]["a"].as_str(), vault["l"].as_bool(), vault["b"].as_str().unwrap().chars().count()), (Some("Obsidian"), Some(true), 2000));
    assert_eq!((vault["t"].as_i64(), vault["e"].as_i64()), (Some(1_752_912_720_000), Some(1_755_118_800_000)));
    assert!(of("short.txt")["sp"][0].get("a").is_none());
    let db = || b.keep.db.lock().unwrap();
    let id = vault["id"].as_i64().unwrap();
    assert!(store::body(&db(), id).unwrap().unwrap().ends_with("the end"));
    assert_eq!(store::grep(&db(), &["the end".into()]).unwrap(), [id]);

    assert_eq!(b.read(s), 0); // Nothing changed, so nothing is read again
    let first = of("First note")["id"].as_i64().unwrap();
    store::save(&mut db(), serde_json::from_value(serde_json::json!({ "add": [[7, "Trip"]], "items": [{ "id": first, "bin": 0, "later": 0, "lead": null, "fo": [[7, 1]] }] })).unwrap()).unwrap();
    // Notes inside an export file are never deleted or moved as files
    assert_eq!(files::delete(&b.keep, &[first], false, &|_| {}).unwrap()[0].why, Some("gone"));
    let list = serde_json::from_value::<Vec<files::Move>>(serde_json::json!([{ "id": first, "folder": "Trip" }])).unwrap();
    assert_eq!(files::relocate(&b.keep, &b.dir.join("Keepskip"), &list, &|_| {}).unwrap().list[0].why, Some("gone"));
    // A note removed from Keepskip stays gone after a new export, and one in a folder stays put
    store::hide(&db(), of("Second note")["id"].as_i64().unwrap()).unwrap();
    enex(&format!("{two}<note><title>Third note</title><created>20240303T010203Z</created></note>"));
    b.read(s);
    let names: Vec<String> = b.items().iter().map(|i| i["sp"][0]["n"].as_str().unwrap().to_string()).collect();
    assert!(names.contains(&"Third note".into()) && names.contains(&"First note".into()) && !names.contains(&"Second note".into()), "{names:?}");
    // Moving the file to another folder doesn't lose any choices
    fs::rename(from.join("Exported notes.enex"), from.join("Keep/Moved notes.enex")).unwrap();
    b.read(s);
    let again = b.items();
    let kept = again.iter().find(|i| i["sp"][0]["n"] == "First note").unwrap();
    assert_eq!((kept["id"].as_i64(), kept["fo"][0][0].as_i64(), kept["sp"][0]["d"].as_str().map(|d| d.replace('\\', "/"))), (Some(first), Some(7), Some("Keep/Moved notes.enex".into())));
}

/// With only screenshots chosen, finds renamed ones and leaves other PNGs out
#[test]
fn only_screens() {
    let b = bench("screens");
    let from = b.dir.join("Photos");
    RgbImage::new(1179, 2556).save(from.join("IMG_1234.PNG")).unwrap();
    RgbImage::new(1920, 1080).save(from.join("aerial.png")).unwrap();
    picture(&from.join("Screenshot 2025-07-19 081205.png"), 1);
    let s = b.connect(&from);
    store::set(&b.keep.db.lock().unwrap(), "picks", "shot").unwrap();
    assert_eq!(b.read(s), 2);
    assert!(b.items().iter().all(|i| i["k"] == "shot"));
    assert_eq!(b.read(s), 0);
    store::set(&b.keep.db.lock().unwrap(), "picks", "photo").unwrap();
    assert_eq!(b.read(s), 1);
}

/// Opening an older index keeps the choices and reads files again under the new rules
#[test]
fn old_record() {
    let b = bench("old");
    let from = b.dir.join("Photos");
    fs::write(from.join("note.md"), "---\ncreated: 2024-02-29 10:00\n---\nBody").unwrap();
    let at = b.dir.join("old.db");
    let db = rusqlite::Connection::open(&at).unwrap();
    db.execute_batch(store::TABLES).unwrap();
    db.pragma_update(None, "user_version", 1).unwrap();
    let m = fs::metadata(from.join("note.md")).unwrap();
    db.execute("insert into source (path, name) values (?, 'Photos')", [from.to_str().unwrap()]).unwrap();
    db.execute("insert into file (id, source, path, size, mtime, kind, t, exact, w, h, body, later) values (5, 1, ?, ?, ?, 'memo', 1, 0, 0, 0, 'Start', 3)", rusqlite::params![from.join("note.md").to_str().unwrap(), m.len() as i64, crate::scan::millis(m.modified().unwrap())]).unwrap();
    store::set(&db, "picks", "memo").unwrap();
    drop(db);
    *b.keep.db.lock().unwrap() = store::open(&at).unwrap();
    assert_eq!(b.read(1), 1);
    let i = &b.items()[0];
    assert_eq!((i["id"].as_i64(), i["b"].as_str(), i["t"].as_i64(), i["later"].as_i64()), (Some(5), Some("Body"), Some(1_709_200_800_000), Some(3)));
    assert_eq!(b.read(1), 0);
    drop(store::open(&at).unwrap()); // Opening it twice is fine
}

/// External drives round modified times. Checks that the index uses the value read back after moving.
#[test]
fn coarse_clock() {
    let b = bench("clock");
    let from = b.dir.join("Photos");
    picture(&from.join("a.jpg"), 1);
    let s = b.connect(&from);
    b.read(s);
    let id = b.id("a.jpg");
    b.keep.db.lock().unwrap().execute("update file set mtime = mtime + 1500 where id = ?", [id]).unwrap();
    files::place(&b.keep.db.lock().unwrap(), &b.keep.cache, id, &from.join("a.jpg"), s).unwrap();
    let list = serde_json::from_value::<Vec<files::Move>>(serde_json::json!([{ "id": id, "folder": "Trip" }])).unwrap();
    assert!(files::relocate(&b.keep, &b.dir.join("Keepskip"), &list, &|_| {}).unwrap().list[0].ok);
}

/// Mac only. Samples sent to the Trash are removed again.
#[cfg(target_os = "macos")]
mod mac {
    use super::*;
    use std::process::Command;

    fn sh(cmd: &str, args: &[&str]) {
        let o = Command::new(cmd).args(args).output().unwrap();
        assert!(o.status.success(), "{cmd} {args:?}\n{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    }

    /// Opens the Notes app, so it only runs on GitHub's Mac
    #[test]
    #[ignore = "opens the real Notes app"]
    fn apple_notes() {
        let l = crate::notes::apple(&os::apple_notes(&Default::default()).unwrap()).unwrap();
        println!("{} notes", l.len());
        let n = l.iter().find(|n| n.body.contains("Tram at nine")).expect("the sample note");
        assert!(n.body.starts_with("Lisbon\n") && n.made > 1_700_000_000_000 && n.key.starts_with("x-coredata"), "{n:?}");
    }

    #[test]
    fn trash() {
        let b = bench("trash");
        let from = b.dir.join("Photos");
        picture(&from.join("IMG_7.jpg"), 10);
        fs::write(from.join("IMG_7.mov"), [7u8; 900]).unwrap();
        picture(&from.join("IMG_8.jpg"), 40);
        let s = b.connect(&from);
        b.read(s);
        let r = files::delete(&b.keep, &[b.id("IMG_7.jpg")], false, &|_| {}).unwrap();
        assert!(r[0].ok, "{:?}", r[0].why);
        assert_eq!(tree(&from).len(), 1);
        let db = b.keep.db.lock().unwrap();
        let bin: Vec<String> = db.prepare("select dst from job where kind = 'trash' and state = 'done'").unwrap().query_map([], |r| r.get(0)).unwrap().map(|r| r.unwrap()).collect();
        assert_eq!(bin.len(), 2);
        for p in bin {
            assert!(p.contains(".Trash"), "{p}");
            fs::remove_file(p).unwrap();
        }
    }

    #[test]
    fn small_pictures() {
        let b = bench("thumb");
        let at = |n: &str| b.dir.join(n);
        picture(&at("a.jpg"), 90);
        sh("sips", &["-s", "format", "heic", at("a.jpg").to_str().unwrap(), "--out", at("b.heic").to_str().unwrap()]);
        sh("sips", &["-s", "format", "pdf", at("a.jpg").to_str().unwrap(), "--out", at("c.pdf").to_str().unwrap()]);
        for n in ["a.jpg", "b.heic"] {
            for i in [os::thumb(&at(n), 320).ok(), os::still(&at(n), 320)] {
                let i = i.unwrap_or_else(|| panic!("no thumbnail for {n}"));
                assert_eq!(i.dimensions(), (320, 240), "{n}");
                let p = i.get_pixel(160, 10); // Not upside down, and the colors aren't swapped
                assert!(p[0].abs_diff(90) < 25 && p[1].abs_diff(100) < 25 && p[2] < 40, "{n} {p:?}");
            }
        }
        assert_eq!(os::pages(&at("c.pdf")), Some(1));
        let i = os::page(&at("c.pdf"), 0, 800).unwrap();
        assert_eq!(i.dimensions(), (800, 600));
        let p = i.get_pixel(400, 20);
        assert!(p[0].abs_diff(90) < 25 && p[2] < 40, "PDF {p:?}");
        assert!(os::pages(&at("a.jpg")).is_none());
    }

    #[test]
    fn hidden_and_places() {
        let b = bench("hidden");
        let p = b.dir.join("a.txt");
        fs::write(&p, "a").unwrap();
        assert!(!os::hidden(&fs::metadata(&p).unwrap()) && !os::online_only(&fs::metadata(&p).unwrap()));
        sh("chflags", &["hidden", p.to_str().unwrap()]);
        assert!(os::hidden(&fs::metadata(&p).unwrap()));
        assert!(os::has_bin(&p));
        println!("drives {:?}\nclouds {:?}\nsynced {:?}\nscreenshots {:?}", os::drives(), os::clouds(), os::synced(), os::screenshots());
    }

    /// Uses disk images as external drives: move, unplug and reconnect, undo, delete
    fn other_drive(fs_name: &str, vol: &str) {
        let b = bench(vol);
        let (dmg, at) = (b.dir.join("d.dmg"), PathBuf::from("/Volumes").join(vol));
        let dmg = dmg.to_str().unwrap();
        let off = || Command::new("hdiutil").args(["detach", "-force", at.to_str().unwrap()]).output();
        sh("hdiutil", &["create", "-size", "64m", "-fs", fs_name, "-volname", vol, dmg]);
        sh("hdiutil", &["attach", "-nobrowse", dmg]);
        let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            assert!(os::drives().iter().any(|d| d.1 == vol));
            let from = b.dir.join("Photos");
            picture(&from.join("Coast.jpg"), 10);
            picture(&from.join("Harbor.jpg"), 60);
            picture(&from.join("Market.jpg"), 120);
            let s = b.connect(&from);
            b.read(s);
            let before = tree(&from);
            let list = serde_json::json!([{ "id": b.id("Coast.jpg"), "folder": "Trip" }, { "id": b.id("Harbor.jpg"), "folder": "Trip" }, { "id": b.id("Market.jpg"), "folder": "Trip" }]);
            let m = files::relocate(&b.keep, &at.join("Keepskip"), &serde_json::from_value::<Vec<files::Move>>(list).unwrap(), &|_| {}).unwrap();
            assert!(m.list.iter().all(|d| d.ok), "move {:?}", m.list.iter().map(|d| d.why).collect::<Vec<_>>());
            assert!(tree(&from).is_empty());
            off().unwrap();
            assert!(!at.exists());
            sh("hdiutil", &["attach", "-nobrowse", dmg]);
            // A file another program opened first under its composed name must still be deletable
            fs::symlink_metadata(at.join("Keepskip/Trip/Harbor.jpg")).unwrap();
            let d = files::delete(&b.keep, &[b.id("Harbor.jpg"), b.id("Market.jpg")], false, &|_| {}).unwrap();
            assert!(d.iter().all(|d| d.ok), "delete {:?}", d.iter().map(|d| d.why).collect::<Vec<_>>());
            // Adding the destination folder as a source must not show the same file twice
            let r = { let db = b.keep.db.lock().unwrap(); db.execute("update source set root = 0", []).unwrap(); db.query_row("select id from source where path like '/Volumes/%'", [], |r| r.get(0)).unwrap() };
            assert_eq!((b.read(r), b.items().len()), (0, 1), "a moved file was taken for a new one");
            let coast = b.id("Coast.jpg");
            let u = files::undo(&b.keep, m.batch, &|_| {}).unwrap();
            let back = u.iter().find(|d| d.id == coast).unwrap();
            assert!(back.ok, "undo {:?}", back.why);
            let (old, new) = (before.iter().find(|f| f.0.ends_with("Coast.jpg")).unwrap(), tree(&from).into_iter().find(|f| f.0.ends_with("Coast.jpg")).unwrap());
            assert!(old.0 == new.0 && old.1 == new.1);
            let gap = old.2.duration_since(new.2).unwrap_or_else(|e| e.duration());
            assert!(gap.as_millis() <= 2000, "modified time off by {gap:?}");
            let (x, y) = (at.join("x.txt"), at.join("y.txt"));
            fs::write(&x, "one").unwrap();
            fs::write(&y, "two").unwrap();
            assert!(os::rename_new(&x, &y).is_err(), "overwrote");
            assert_eq!(fs::read_to_string(&y).unwrap(), "two");
        }));
        let _ = off();
        if let Err(e) = run {
            std::panic::resume_unwind(e);
        }
    }

    #[test]
    fn drive_exfat() {
        other_drive("ExFAT", "KSTEST1");
    }

    #[test]
    fn drive_fat32() {
        other_drive("FAT32", "KSTEST2");
    }

    #[test]
    fn drive_hfs() {
        other_drive("HFS+", "KSTEST3");
    }

    #[test]
    fn drive_apfs() {
        other_drive("APFS", "KSTEST4");
    }
}

#[test]
fn back_up_and_restore() {
    let b = bench("backup");
    let from = b.dir.join("Photos");
    picture(&from.join("a.jpg"), 10);
    picture(&from.join("b.jpg"), 90);
    let s = b.connect(&from);
    assert_eq!(b.read(s), 2);
    let set = |k: &str, v: &str| store::set(&b.keep.db.lock().unwrap(), k, v).unwrap();
    let get = |k: &str| store::get(&b.keep.db.lock().unwrap(), k);
    set("lang", "ja");
    set("window", "[1000,700,false]");
    let id = b.id("a.jpg");
    b.keep.db.lock().unwrap().execute_batch(&format!("insert into folder values (1, 'Spring'); insert into member values ({id}, 1, 1)")).unwrap();
    let (to, was) = (b.dir.join("backup.keepskip"), b.items());
    store::backup(&b.keep, &to).unwrap();
    store::backup(&b.keep, &to).unwrap(); // Can be saved again under the same name
    let kept = fs::read(&to).unwrap();

    // Clear everything, change a setting, then restore
    b.keep.db.lock().unwrap().execute_batch("delete from member; delete from folder").unwrap();
    set("lang", "fr");
    set("window", "[1500,900,true]");
    let thumb = b.keep.cache.join(format!("{:02x}", id & 255)).join(format!("{id}-1.jpg"));
    fs::create_dir_all(thumb.parent().unwrap()).unwrap();
    fs::write(&thumb, [1u8; 300]).unwrap();
    fs::write(b.keep.cache.join("not ours.txt"), "untouched").unwrap();
    assert_eq!(pics::usage(&b.keep.cache), 300);
    store::restore(&b.keep, &to).unwrap();
    assert_eq!(b.items(), was);
    assert_eq!(store::folders(&b.keep.db.lock().unwrap()).unwrap(), [(1, "Spring".to_string())]);
    assert_eq!((get("lang").as_deref(), get("window").as_deref()), (Some("ja"), Some("[1500,900,true]")));
    assert_eq!(pics::usage(&b.keep.cache), 0);
    assert!(b.keep.cache.join("not ours.txt").exists());
    assert_eq!(fs::read(&to).unwrap(), kept); // The backup itself isn't changed

    // A file that isn't a backup is refused, and the current index stays
    let bad = b.dir.join("bad.keepskip");
    fs::write(&bad, "not a photo").unwrap();
    assert!(store::restore(&b.keep, &bad).is_err());
    fs::remove_file(&bad).unwrap();
    rusqlite::Connection::open(&bad).unwrap().execute_batch("create table other (a)").unwrap();
    assert!(store::restore(&b.keep, &bad).is_err());
    let mut half = kept.clone();
    half.truncate(kept.len() / 2);
    fs::write(&bad, half).unwrap();
    assert!(store::restore(&b.keep, &bad).is_err());
    assert_eq!(b.items(), was);
    assert_eq!(fs::read_dir(&b.dir).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().contains("restore")).count(), 0);
}

/// Files that programs and projects use are never listed, drop out if they were listed before, and can't be deleted or moved
#[test]
fn program_files_stay() {
    let b = bench("owned");
    let from = b.dir.join("Photos");
    let mut n = 0;
    let mut put = |p: &str| {
        n += 1;
        let p = from.join(p);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        if scan_ext(&p) == "jpg" { picture(&p, n) } else { fs::write(&p, format!("text {n}")).unwrap() }
    };
    for p in ["Trip/a.jpg", "Tool/skin/back.jpg", "site/logo.jpg", "Model/render.jpg", "Model/textures/wood.jpg", "article_files/ad.jpg", "My Games/Racer/car.jpg", "My Games/Racer/screenshots/win.jpg", "README.txt", "diary.txt"] {
        put(p);
    }
    RgbImage::new(64, 64).save(from.join("small.png")).unwrap();
    let names = || {
        let mut l: Vec<String> = b.items().iter().map(|i| i["sp"][0]["n"].as_str().unwrap().to_string()).collect();
        l.sort();
        l
    };
    let s = b.connect(&from);
    assert_eq!(b.read(s), 7); // The tool, the site and the web page have nothing yet that gives them away
    assert_eq!(names(), ["a.jpg", "ad.jpg", "back.jpg", "diary.txt", "logo.jpg", "render.jpg", "win.jpg"]);
    let (tool, page) = (b.id("back.jpg"), b.id("ad.jpg"));
    put("Tool/core.dll");
    put("site/package.json");
    put("article.html");
    let r = files::delete(&b.keep, &[tool, page], false, &|_| {}).unwrap();
    assert!(r.iter().all(|d| d.why == Some("app")));
    let list = serde_json::json!([{ "id": tool, "folder": "Trip" }]);
    assert_eq!(files::relocate(&b.keep, &b.dir.join("Keepskip"), &serde_json::from_value::<Vec<files::Move>>(list).unwrap(), &|_| {}).unwrap().list[0].why, Some("app"));
    assert!(from.join("Tool/skin/back.jpg").exists() && from.join("article_files/ad.jpg").exists());
    b.read(s);
    assert_eq!(names(), ["a.jpg", "diary.txt", "render.jpg", "win.jpg"]);
    let mut left: Vec<String> = store::aside(&b.keep.db.lock().unwrap()).unwrap().into_iter().map(|(_, d, why)| format!("{} {why}", d.replace('\\', "/"))).collect();
    left.sort();
    assert_eq!(left, ["Model/textures parts", "Tool app", "article_files page", "site code"]);
    assert_eq!(b.read(s), 0);
}

/// Pictures that come with a program drop out even when an earlier version listed them, along with their delete marks
#[test]
fn program_presets_drop_out() {
    let b = bench("presets");
    let from = b.dir.join("Documents");
    let mut n = 0;
    let mut put = |p: &str| {
        n += 1;
        let p = from.join(p);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        if scan_ext(&p) == "jpg" { picture(&p, n) } else { fs::write(&p, format!("text {n}")).unwrap() }
    };
    for p in ["Trip/a.jpg", "Render 3/Scenes/0b2e0856-c687-48c9-b076-a5bd24cfd5ca/scene.jpg", "Render 3/Scenes/tree.jpg", "Synth/Sets/knob.jpg", "Studio/presets/warm.jpg", "Studio/final.jpg"] {
        put(p);
    }
    let names = || {
        let mut l: Vec<String> = b.items().iter().map(|i| i["sp"][0]["n"].as_str().unwrap().to_string()).collect();
        l.sort();
        l
    };
    let s = b.connect(&from);
    b.read(s);
    assert_eq!(names(), ["a.jpg", "final.jpg", "knob.jpg", "tree.jpg", "warm.jpg"]); // Only the folder with a made-up ID is known so far
    b.keep.db.lock().unwrap().execute("update file set bin = 1 where path like '%tree.jpg' or path like '%final.jpg'", []).unwrap();
    for p in ["Render 3/Cache/x.txt", "Render 3/Config/x.txt", "Synth/Sets/Factory/x.txt", "Synth/Sets/User/x.txt"] {
        put(p);
    }
    b.read(s);
    assert_eq!(names(), ["a.jpg", "final.jpg", "warm.jpg"]);
    let marked: i64 = b.keep.db.lock().unwrap().query_row("select count(*) from file where bin > 0", [], |r| r.get(0)).unwrap();
    assert_eq!(marked, 1);
    assert!(from.join("Render 3/Scenes/tree.jpg").exists() && from.join("Synth/Sets/knob.jpg").exists());
}

fn scan_ext(p: &Path) -> String {
    crate::scan::ext(p.to_str().unwrap())
}

/// Deletes a pile of files while the folder is being read in the background
#[cfg(windows)]
#[test]
fn deleting_does_not_wait_for_a_quiet_read() {
    use std::sync::atomic::Ordering;
    use std::time::{Duration, Instant};
    let b = bench("yield");
    let from = b.dir.join("Photos");
    for i in 0..20 {
        fs::write(from.join(format!("gone {i}.txt")), format!("delete me {i}")).unwrap();
    }
    let s = b.connect(&from);
    b.read(s);
    for d in 0..100 {
        let p = from.join(format!("many/{d}"));
        fs::create_dir_all(&p).unwrap();
        for f in 0..30 {
            fs::write(p.join(format!("n{f}.txt")), format!("note {d} {f}")).unwrap();
        }
    }
    let ids: Vec<i64> = (0..20).map(|i| b.id(&format!("gone {i}.txt"))).collect();
    std::thread::scope(|x| {
        let (tell, busy) = std::sync::mpsc::channel();
        let keep = &b.keep;
        // Holds the read at its first files until the delete is waiting, so a fast computer can't finish it first
        let reads = x.spawn(move || {
            store::read(keep, s, true, &|step, _, _, _| {
                let t = Instant::now();
                let _ = tell.send(step);
                while step == 1 && keep.wait.load(Ordering::SeqCst) == 0 && t.elapsed() < Duration::from_secs(10) {
                    std::thread::sleep(Duration::from_millis(1));
                }
            }).map(|r| r.fresh)
        });
        while busy.recv_timeout(Duration::from_secs(30)).unwrap() != 1 {}
        let t = Instant::now();
        let mine = b.keep.turn();
        let waited = t.elapsed();
        assert_eq!(reads.join().unwrap(), Err("later".to_string()));
        assert!(waited < Duration::from_millis(400), "{waited:?}");
        let seen = std::cell::RefCell::new(Vec::new());
        let done = files::delete(&b.keep, &ids, false, &|n| seen.borrow_mut().push(n)).unwrap();
        assert!(done.iter().all(|d| d.ok) && done.len() == 20);
        assert_eq!(*seen.borrow(), [16, 20]);
        drop(mine);
    });
    assert!((0..20).all(|i| !from.join(format!("gone {i}.txt")).exists()));
    assert_eq!(b.read(s), 3000);
    let db = b.keep.db.lock().unwrap();
    let bin: Vec<String> = db.prepare("select dst from job where kind = 'trash' and state = 'done'").unwrap().query_map([], |r| r.get(0)).unwrap().map(|r| r.unwrap()).collect();
    assert_eq!(bin.len(), 20);
    for p in bin {
        fs::remove_file(&p).unwrap();
        let _ = fs::remove_file(p.replacen("\\$R", "\\$I", 1));
    }
}

/// Shots of one subject taken within a minute are offered as a group once. A different subject and sorted photos stay out.
#[test]
fn similar_shots() {
    let b = bench("alike");
    let from = b.dir.join("Photos");
    let shot = |name: &str, dx: f32, flip: bool| {
        let f = move |x: u32, y: u32| {
            let (x, y) = ((if flip { 399 - x } else { x }) as f32 + dx, y as f32);
            let v = 128. + 60. * (x / 47.).sin() + 50. * (y / 31. + x / 90.).cos();
            Rgb([v as u8; 3])
        };
        RgbImage::from_fn(400, 300, f).save(from.join(name)).unwrap();
    };
    shot("A1.png", 0., false);
    shot("A2.png", 2., false);
    shot("A3.png", 4., false);
    shot("B1.png", 0., true);
    let s = b.connect(&from);
    b.read(s);
    {
        let db = b.keep.db.lock().unwrap();
        for (n, name) in ["A1", "A2", "A3", "B1"].iter().enumerate() {
            db.execute("update file set exact = 1, t = ? where path like ?", rusqlite::params![1_700_000_000_000_i64 + n as i64 * 30_000, format!("%{name}.png")]).unwrap();
        }
    }
    let a: Vec<i64> = ["A1.png", "A2.png", "A3.png"].iter().map(|n| b.id(n)).collect();
    assert_eq!(store::alike(&b.keep, false).unwrap(), std::slice::from_ref(&a));
    assert!(store::alike(&b.keep, false).unwrap().is_empty());
    b.keep.db.lock().unwrap().execute("insert into member values (?, 0, 1)", [a[0]]).unwrap();
    assert_eq!(store::alike(&b.keep, true).unwrap(), [a[1..].to_vec()]);
}

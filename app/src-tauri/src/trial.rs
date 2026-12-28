//! 임시 폴더에 샘플 파일을 만들어 읽기, 옮기기, 되돌리기, 지우기를 처음부터 끝까지 시험한다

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
    fs::create_dir_all(dir.join("사진/여행")).unwrap();
    let db = store::open(&dir.join("test.db")).unwrap();
    let keep = Keep { db: db.into(), cache: dir.join("cache"), pool: pics::Pool::new(1), reading: Default::default(), stop: Default::default(), look: Default::default(), nobin: Default::default() };
    Bench { dir, keep }
}

impl Bench {
    fn connect(&self, dir: &Path) -> i64 {
        let db = self.keep.db.lock().unwrap();
        store::set(&db, "picks", "photo shot memo doc").unwrap();
        db.execute("insert into source (path, name) values (?, '사진')", [dir.to_str().unwrap()]).unwrap();
        db.last_insert_rowid()
    }
    fn read(&self, source: i64) -> usize {
        store::read(&self.keep, source, &|_, _| {}).unwrap().fresh
    }
    fn items(&self) -> Vec<serde_json::Value> {
        serde_json::from_str(&store::items(&self.keep.db.lock().unwrap()).unwrap()).unwrap()
    }
    fn id(&self, name: &str) -> i64 {
        self.items().iter().find(|i| i["sp"][0]["n"] == name).unwrap_or_else(|| panic!("{name} 없음"))["id"].as_i64().unwrap()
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
    let from = b.dir.join("사진");
    picture(&from.join("IMG_1.jpg"), 10);
    fs::write(from.join("IMG_1.mov"), [7u8; 900]).unwrap();
    picture(&from.join("여행/IMG_1.jpg"), 20);
    let apart: String = "스크린샷 2025-07-19 오후 3.12.45.png".nfd().collect();
    picture(&from.join(&apart), 30);
    fs::write(from.join("장보기.txt"), "우유, 달걀, 식빵, 사과, 양파, 두부, 김, 참기름, 간장, 세제, 휴지, 건전지").unwrap();
    let s = b.connect(&from);
    assert_eq!(b.read(s), 5);
    let all = b.items();
    assert_eq!(all.len(), 4); // 라이브 포토의 동영상은 사진과 한 항목
    let shot = all.iter().find(|i| i["k"] == "shot").expect("자모가 풀린 이름의 스크린샷");
    assert_eq!(shot["sp"][0]["n"], "스크린샷 2025-07-19 오후 3.12.45.png");
    assert_eq!(shot["t"], 1_752_937_965_000_i64); // 2025-07-19 15:12:45

    let before = tree(&from);
    let root = b.dir.join("Keepskip");
    let both: Vec<i64> = all.iter().filter(|i| i["sp"][0]["n"] == "IMG_1.jpg").map(|i| i["id"].as_i64().unwrap()).collect();
    let list = serde_json::json!([{ "id": both[0], "folder": "통영 여행" }, { "id": both[1], "folder": "통영 여행" }, { "id": shot["id"], "folder": "화면: 모음" }]);
    let moved = files::relocate(&b.keep, &root, &serde_json::from_value::<Vec<files::Move>>(list).unwrap(), &|_| {}).unwrap();
    assert!(moved.list.iter().all(|d| d.ok), "{:?}", moved.list.iter().map(|d| d.why).collect::<Vec<_>>());
    for p in ["통영 여행/IMG_1.jpg", "통영 여행/IMG_1.mov", "통영 여행/IMG_1 (2).jpg"] {
        assert!(root.join(p).is_file(), "{p}");
    }
    assert!(root.join("화면 모음").join(&apart).is_file());
    assert_eq!(tree(&from).len(), 1);
    let kept = |t: Vec<(PathBuf, Vec<u8>, std::time::SystemTime)>| { let mut l: Vec<_> = t.into_iter().map(|f| (f.1, f.2)).collect(); l.sort(); l };
    assert_eq!(kept(tree(&root).into_iter().chain(tree(&from)).collect()), kept(before.clone()));
    assert_eq!(b.read(s), 0); // 옮긴 뒤 다시 읽어도 새 파일로 보지 않는다

    assert!(files::undo(&b.keep, moved.batch).unwrap().iter().all(|d| d.ok));
    assert_eq!(tree(&from), before);
    assert!(!root.join("통영 여행").exists());
}

#[test]
fn never_overwrites() {
    let b = bench("name");
    let (x, y) = (b.dir.join("a.txt"), b.dir.join("b.txt"));
    fs::write(&x, "하나").unwrap();
    fs::write(&y, "둘").unwrap();
    assert!(os::rename_new(&x, &y).is_err());
    assert_eq!((fs::read_to_string(&x).unwrap(), fs::read_to_string(&y).unwrap()), ("하나".into(), "둘".into()));
    os::rename_new(&x, &b.dir.join("c.txt")).unwrap();
    assert!(!x.exists());
}

#[test]
fn changed_files_stay() {
    let b = bench("changed");
    let from = b.dir.join("사진");
    picture(&from.join("a.jpg"), 1);
    let s = b.connect(&from);
    b.read(s);
    picture(&from.join("a.jpg"), 200);
    fs::OpenOptions::new().append(true).open(from.join("a.jpg")).unwrap().set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(9)).unwrap();
    let r = files::delete(&b.keep, &[b.id("a.jpg")], false, &|_| {}).unwrap();
    assert_eq!(r[0].why, Some("changed"));
    assert!(from.join("a.jpg").exists());
}

/// 메모 앱에서 내보낸 것과 Obsidian 보관함을 읽고, 다시 읽어도 정리한 것이 남는지 본다
#[test]
fn memos() {
    let b = bench("memos");
    let from = b.dir.join("문서");
    let enex = |two: &str| {
        let note = |t: &str, d: &str| format!("<note><title>{t}</title><content><![CDATA[<en-note><div>{t} 내용</div></en-note>]]></content><created>{d}T010203Z</created></note>");
        fs::write(from.join("내보낸 메모.enex"), format!("<?xml version=\"1.0\"?><en-export>{}{two}</en-export>", note("첫 메모", "20240301"))).unwrap();
        note("둘째 메모", "20240302")
    };
    fs::create_dir_all(from.join("Keep")).unwrap();
    let two = enex("");
    enex(&two);
    fs::write(from.join("Keep/장보기.json"), r#"{"title":"장보기","textContent":"우유","createdTimestampUsec":1752912725000000,"userEditedTimestampUsec":1752922725000000}"#).unwrap();
    fs::write(from.join("Keep/Labels.json"), r#"{"labels":[]}"#).unwrap();
    fs::create_dir_all(from.join("보관함/.obsidian")).unwrap();
    fs::write(from.join("보관함/통영.md"), format!("---\ncreated: 2025-07-19 08:12\nupdated: 2025-08-13 21:00\n---\n케이블카 {} 마지막", "가".repeat(3000))).unwrap();
    fs::write(from.join("짧은 글.txt"), "짧다").unwrap();
    let s = b.connect(&from);
    assert_eq!(b.read(s), 5);
    let all = b.items();
    let of = |n: &str| all.iter().find(|i| i["sp"][0]["n"] == n).unwrap_or_else(|| panic!("{n} 없음"));
    assert_eq!(all.len(), 5);
    assert_eq!((of("첫 메모")["b"].as_str(), of("첫 메모")["sp"][0]["a"].as_str(), of("첫 메모")["sp"][0]["d"].as_str()), (Some("첫 메모\n\n첫 메모 내용"), Some("Evernote"), Some("내보낸 메모.enex")));
    assert_eq!((of("장보기")["sp"][0]["a"].as_str(), of("장보기")["e"].as_i64().unwrap() - of("장보기")["t"].as_i64().unwrap()), (Some("Google Keep"), 10_000_000));
    let vault = of("통영.md");
    assert_eq!((vault["sp"][0]["a"].as_str(), vault["l"].as_bool(), vault["b"].as_str().unwrap().chars().count()), (Some("Obsidian"), Some(true), 2000));
    assert_eq!((vault["t"].as_i64(), vault["e"].as_i64()), (Some(1_752_912_720_000), Some(1_755_118_800_000)));
    assert!(of("짧은 글.txt")["sp"][0].get("a").is_none());
    let db = || b.keep.db.lock().unwrap();
    let id = vault["id"].as_i64().unwrap();
    assert!(store::body(&db(), id).unwrap().unwrap().ends_with("마지막"));
    assert_eq!(store::grep(&db(), &["마지막".into()]).unwrap(), [id]);

    assert_eq!(b.read(s), 0); // 그대로면 다시 읽지 않는다
    let first = of("첫 메모")["id"].as_i64().unwrap();
    store::save(&mut db(), serde_json::from_value(serde_json::json!({ "add": [[7, "여행"]], "items": [{ "id": first, "bin": 0, "later": 0, "lead": null, "fo": [[7, 1]] }] })).unwrap()).unwrap();
    // 내보낸 파일 안의 메모는 파일을 지우거나 옮기지 않는다
    assert_eq!(files::delete(&b.keep, &[first], false, &|_| {}).unwrap()[0].why, Some("gone"));
    let list = serde_json::from_value::<Vec<files::Move>>(serde_json::json!([{ "id": first, "folder": "여행" }])).unwrap();
    assert_eq!(files::relocate(&b.keep, &b.dir.join("Keepskip"), &list, &|_| {}).unwrap().list[0].why, Some("gone"));
    // Keepskip에서 뺀 메모는 다시 내보내도 나타나지 않고, 폴더에 넣은 메모는 그대로 있다
    store::hide(&db(), of("둘째 메모")["id"].as_i64().unwrap()).unwrap();
    enex(&format!("{two}<note><title>셋째</title><created>20240303T010203Z</created></note>"));
    b.read(s);
    let names: Vec<String> = b.items().iter().map(|i| i["sp"][0]["n"].as_str().unwrap().to_string()).collect();
    assert!(names.contains(&"셋째".into()) && names.contains(&"첫 메모".into()) && !names.contains(&"둘째 메모".into()), "{names:?}");
    // 파일을 다른 폴더로 옮겨도 정리한 것을 잃지 않는다
    fs::rename(from.join("내보낸 메모.enex"), from.join("Keep/옮긴 메모.enex")).unwrap();
    b.read(s);
    let again = b.items();
    let kept = again.iter().find(|i| i["sp"][0]["n"] == "첫 메모").unwrap();
    assert_eq!((kept["id"].as_i64(), kept["fo"][0][0].as_i64(), kept["sp"][0]["d"].as_str().map(|d| d.replace('\\', "/"))), (Some(first), Some(7), Some("Keep/옮긴 메모.enex".into())));
}

/// 스크린샷만 골랐을 때 이름이 바뀐 것도 찾고, 다른 PNG는 들이지 않는다
#[test]
fn only_screens() {
    let b = bench("screens");
    let from = b.dir.join("사진");
    RgbImage::new(1179, 2556).save(from.join("IMG_1234.PNG")).unwrap();
    RgbImage::new(1920, 1080).save(from.join("조감도.png")).unwrap();
    picture(&from.join("Screenshot 2025-07-19 081205.png"), 1);
    let s = b.connect(&from);
    store::set(&b.keep.db.lock().unwrap(), "picks", "shot").unwrap();
    assert_eq!(b.read(s), 2);
    assert!(b.items().iter().all(|i| i["k"] == "shot"));
    assert_eq!(b.read(s), 0);
    store::set(&b.keep.db.lock().unwrap(), "picks", "photo").unwrap();
    assert_eq!(b.read(s), 1);
}

/// 전에 쓰던 기록을 열어도 정리한 것이 남고, 바뀐 규칙으로 다시 읽는다
#[test]
fn old_record() {
    let b = bench("old");
    let from = b.dir.join("사진");
    fs::write(from.join("글.md"), "---\ncreated: 2024-02-29 10:00\n---\n본문").unwrap();
    let at = b.dir.join("old.db");
    let db = rusqlite::Connection::open(&at).unwrap();
    db.execute_batch(store::TABLES).unwrap();
    db.pragma_update(None, "user_version", 1).unwrap();
    let m = fs::metadata(from.join("글.md")).unwrap();
    db.execute("insert into source (path, name) values (?, '사진')", [from.to_str().unwrap()]).unwrap();
    db.execute("insert into file (id, source, path, size, mtime, kind, t, exact, w, h, body, later) values (5, 1, ?, ?, ?, 'memo', 1, 0, 0, 0, '앞', 3)", rusqlite::params![from.join("글.md").to_str().unwrap(), m.len() as i64, crate::scan::millis(m.modified().unwrap())]).unwrap();
    store::set(&db, "picks", "memo").unwrap();
    drop(db);
    *b.keep.db.lock().unwrap() = store::open(&at).unwrap();
    assert_eq!(b.read(1), 1);
    let i = &b.items()[0];
    assert_eq!((i["id"].as_i64(), i["b"].as_str(), i["t"].as_i64(), i["later"].as_i64()), (Some(5), Some("본문"), Some(1_709_200_800_000), Some(3)));
    assert_eq!(b.read(1), 0);
    drop(store::open(&at).unwrap()); // 다시 열어도 문제가 없다
}

/// 외장 드라이브는 고친 때를 거칠게 적는다. 옮긴 뒤에 다시 읽은 값으로 기록을 맞추는지 본다
#[test]
fn coarse_clock() {
    let b = bench("clock");
    let from = b.dir.join("사진");
    picture(&from.join("a.jpg"), 1);
    let s = b.connect(&from);
    b.read(s);
    let id = b.id("a.jpg");
    b.keep.db.lock().unwrap().execute("update file set mtime = mtime + 1500 where id = ?", [id]).unwrap();
    files::place(&b.keep.db.lock().unwrap(), &b.keep.cache, id, &from.join("a.jpg"), s).unwrap();
    let list = serde_json::from_value::<Vec<files::Move>>(serde_json::json!([{ "id": id, "folder": "여행" }])).unwrap();
    assert!(files::relocate(&b.keep, &b.dir.join("Keepskip"), &list, &|_| {}).unwrap().list[0].ok);
}

/// Mac에서만 되는 것. 휴지통으로 보낸 샘플은 다시 지운다
#[cfg(target_os = "macos")]
mod mac {
    use super::*;
    use std::process::Command;

    fn sh(cmd: &str, args: &[&str]) {
        let o = Command::new(cmd).args(args).output().unwrap();
        assert!(o.status.success(), "{cmd} {args:?}\n{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    }

    /// 메모 앱을 열기 때문에 GitHub의 Mac에서만 돌린다
    #[test]
    #[ignore = "실제 메모 앱을 연다"]
    fn apple_notes() {
        let l = crate::notes::apple(&os::apple_notes(&Default::default()).unwrap()).unwrap();
        println!("메모 {}개", l.len());
        let n = l.iter().find(|n| n.body.contains("케이블카 아홉 시")).expect("샘플 메모");
        assert!(n.body.starts_with("통영\n") && n.made > 1_700_000_000_000 && n.key.starts_with("x-coredata"), "{n:?}");
    }

    #[test]
    fn trash() {
        let b = bench("trash");
        let from = b.dir.join("사진");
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
            let i = os::thumb(&at(n), 320).unwrap_or_else(|| panic!("{n} 그림 없음"));
            assert_eq!(i.dimensions(), (320, 240), "{n}");
            let p = i.get_pixel(160, 10); // 위아래와 색이 뒤집히지 않았는지
            assert!(p[0].abs_diff(90) < 25 && p[1].abs_diff(100) < 25 && p[2] < 40, "{n} {p:?}");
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
        println!("드라이브 {:?}\n클라우드 {:?}\n맞춰지는 폴더 {:?}\n스크린샷 {:?}", os::drives(), os::clouds(), os::synced(), os::screenshots());
    }

    /// 외장 드라이브 대신 디스크 이미지를 연결한다. 옮기고, 드라이브를 뺐다가 다시 꽂고, 되돌리고 지운다
    fn other_drive(fs_name: &str, vol: &str) {
        let b = bench(vol);
        let (dmg, at) = (b.dir.join("d.dmg"), PathBuf::from("/Volumes").join(vol));
        let dmg = dmg.to_str().unwrap();
        let off = || Command::new("hdiutil").args(["detach", "-force", at.to_str().unwrap()]).output();
        sh("hdiutil", &["create", "-size", "64m", "-fs", fs_name, "-volname", vol, dmg]);
        sh("hdiutil", &["attach", "-nobrowse", dmg]);
        let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            assert!(os::drives().iter().any(|d| d.1 == vol));
            let from = b.dir.join("사진");
            picture(&from.join("제주.jpg"), 10);
            picture(&from.join("통영.jpg"), 60);
            picture(&from.join("부산.jpg"), 120);
            let s = b.connect(&from);
            b.read(s);
            let before = tree(&from);
            let list = serde_json::json!([{ "id": b.id("제주.jpg"), "folder": "여행" }, { "id": b.id("통영.jpg"), "folder": "여행" }, { "id": b.id("부산.jpg"), "folder": "여행" }]);
            let m = files::relocate(&b.keep, &at.join("Keepskip"), &serde_json::from_value::<Vec<files::Move>>(list).unwrap(), &|_| {}).unwrap();
            assert!(m.list.iter().all(|d| d.ok), "옮기기 {:?}", m.list.iter().map(|d| d.why).collect::<Vec<_>>());
            assert!(tree(&from).is_empty());
            off().unwrap();
            assert!(!at.exists());
            sh("hdiutil", &["attach", "-nobrowse", dmg]);
            // 다른 프로그램이 자모를 합친 이름으로 먼저 연 파일도 지울 수 있어야 한다
            fs::symlink_metadata(at.join("Keepskip/여행/통영.jpg")).unwrap();
            let d = files::delete(&b.keep, &[b.id("통영.jpg"), b.id("부산.jpg")], false, &|_| {}).unwrap();
            assert!(d.iter().all(|d| d.ok), "지우기 {:?}", d.iter().map(|d| d.why).collect::<Vec<_>>());
            // 옮겨 담은 폴더를 저장 위치로 고쳐 읽어도 같은 파일이 둘로 보이지 않아야 한다
            let r = { let db = b.keep.db.lock().unwrap(); db.execute("update source set root = 0", []).unwrap(); db.query_row("select id from source where path like '/Volumes/%'", [], |r| r.get(0)).unwrap() };
            assert_eq!((b.read(r), b.items().len()), (0, 1), "옮긴 파일을 새 파일로 봄");
            let jeju = b.id("제주.jpg");
            let u = files::undo(&b.keep, m.batch).unwrap();
            let back = u.iter().find(|d| d.id == jeju).unwrap();
            assert!(back.ok, "되돌리기 {:?}", back.why);
            let (old, new) = (before.iter().find(|f| f.0.ends_with("제주.jpg")).unwrap(), tree(&from).into_iter().find(|f| f.0.ends_with("제주.jpg")).unwrap());
            assert!(old.0 == new.0 && old.1 == new.1);
            let gap = old.2.duration_since(new.2).unwrap_or_else(|e| e.duration());
            assert!(gap.as_millis() <= 2000, "고친 때 {gap:?}");
            let (x, y) = (at.join("x.txt"), at.join("y.txt"));
            fs::write(&x, "하나").unwrap();
            fs::write(&y, "둘").unwrap();
            assert!(os::rename_new(&x, &y).is_err(), "덮어씀");
            assert_eq!(fs::read_to_string(&y).unwrap(), "둘");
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

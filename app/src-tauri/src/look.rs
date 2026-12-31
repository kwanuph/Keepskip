//! Finds photos and screenshots scattered outside the chosen sources. Looks only at names and sizes, never opens a file, and records nothing until a folder is chosen.

use crate::scan::{self, Found};
use crate::{guard, os};
use rayon::prelude::*;
use serde::Serialize;
use std::collections::{HashSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const KINDS: [&str; 6] = ["photo", "video", "shot", "memo", "doc", "voice"];

#[derive(Serialize)]
pub struct Place {
    pub path: PathBuf,
    pub name: String,
    /// Counts, in KINDS order
    pub n: [u32; 6],
}

struct Node {
    path: PathBuf,
    up: usize,
    own: [u32; 6],
    sum: [u32; 6],
    /// Whether this is worth sorting rather than an icon that came with a program
    good: [u32; 6],
    /// This folder's part of the whole search, from 0 to 1
    part: f64,
}

fn low(p: &Path) -> String {
    p.to_string_lossy().trim_end_matches(['/', '\\']).to_lowercase()
}

/// Walks `roots` and returns folders that hold files of the chosen kinds. `skip` is already in the list.
/// `go` gets the number of folders checked and how much of the search is done, from 0 to 1. Nobody knows how many folders there are, so each one counts as an equal part of the folder it's in.
/// `open` covers places too broad to pick whole, like a drive or the home folder, so results are split into the folders below. `steam` is where Steam is installed.
pub fn look(roots: &[PathBuf], open: &[PathBuf], skip: &[PathBuf], kinds: &[String], steam: Option<PathBuf>, go: &mut dyn FnMut(usize, f64) -> bool) -> Option<Vec<Place>> {
    let skip: HashSet<String> = skip.iter().map(|p| low(p)).collect();
    let open: HashSet<String> = open.iter().map(|p| low(p)).collect();
    let want: Vec<bool> = KINDS.iter().map(|k| kinds.iter().any(|w| w == k)).collect();
    let mut seen = HashSet::new();
    let (mut out, mut steam, mut count, mut done) = (Vec::new(), Vec::from_iter(steam), 0, 0.);
    let each = 1. / roots.len().max(1) as f64;
    for (nth, root) in roots.iter().enumerate() {
        done = f64::max(done, nth as f64 * each);
        if skip.contains(&low(root)) || !seen.insert(low(root)) {
            continue;
        }
        let mut all = vec![Node { path: root.clone(), up: 0, own: [0; 6], sum: [0; 6], good: [0; 6], part: each }];
        let mut todo = vec![0];
        while let Some(at) = todo.pop() {
            count += 1;
            if !go(count, done) {
                return None;
            }
            let (dir, part, from) = (all[at].path.clone(), all[at].part, all.len());
            done += part;
            let Ok(list) = fs::read_dir(&dir) else { continue };
            let list: Vec<_> = list.flatten().filter_map(|e| Some((e.file_name().to_str()?.to_lowercase(), e))).collect();
            if at > 0 && list.iter().any(|(n, _)| n == ".obsidian") {
                continue;
            }
            // Images inside a program's folder belong to that program. Steam keeps screenshots in its own.
            if !open.contains(&low(&dir)) && at > 0 && guard::owner(&dir, list.iter().map(|(n, _)| n.as_str())).is_some() {
                if list.iter().any(|(n, _)| n == "steam.exe") {
                    steam.push(dir);
                }
                continue;
            }
            for (name, e) in list {
                if name.starts_with(['.', '~', '$']) {
                    continue;
                }
                let Ok(m) = e.metadata() else { continue };
                if m.is_symlink() || os::hidden(&m) {
                    continue;
                }
                let path = e.path();
                if m.is_dir() {
                    if guard::closed(&name).is_none() && !guard::mixed(&name) && name != "steamapps" && !skip.contains(&low(&path)) && !(open.contains(&low(&path)) && !seen.insert(low(&path))) {
                        all.push(Node { path, up: at, own: [0; 6], sum: [0; 6], good: [0; 6], part: 0. });
                        todo.push(all.len() - 1);
                    }
                    continue;
                }
                if guard::supplied(&name) {
                    continue;
                }
                let kind = if scan::ext(&name) == "enex" { Some("memo") } else { path.to_str().and_then(scan::kind) };
                let Some(k) = kind.and_then(|k| KINDS.iter().position(|x| *x == k)).filter(|k| want[*k]) else { continue };
                all[at].own[k] += 1;
                all[at].good[k] += (m.len() >= LEAST[k]) as u32;
            }
            // The folders inside share this one's part
            let inner = all.len() - from;
            if inner > 0 {
                done -= part * inner as f64 / (inner + 1) as f64;
                all[from..].iter_mut().for_each(|n| n.part = part / (inner + 1) as f64);
            }
        }
        for i in (0..all.len()).rev() {
            let (own, good, up) = (all[i].own, all[i].good, all[i].up);
            for k in 0..6 {
                all[i].sum[k] += own[k];
            }
            if i > 0 {
                let sum = all[i].sum;
                for k in 0..6 {
                    all[up].sum[k] += sum[k];
                    all[up].good[k] += good[k];
                }
            }
        }
        let mut down = vec![Vec::new(); all.len()];
        for i in 1..all.len() {
            down[all[i].up].push(i);
        }
        // Photos only count once there are a few together
        let worth = |n: &Node| n.good[0] >= 3 || n.good[1..].iter().any(|g| *g > 0);
        let mut todo = vec![0];
        while let Some(mut i) = todo.pop() {
            if open.contains(&low(&all[i].path)) {
                todo.extend(down[i].iter().filter(|c| worth(&all[**c])));
                continue;
            }
            // If the files are all down one branch, descend to that folder
            while all[i].own.iter().all(|n| *n == 0) {
                let mut l = down[i].iter().filter(|c| all[**c].sum.iter().any(|n| *n > 0));
                match (l.next(), l.next()) {
                    (Some(c), None) => i = *c,
                    _ => break,
                }
            }
            if !worth(&all[i]) {
                continue;
            }
            out.push(Place { name: scan::joined(&all[i].path.file_name().unwrap_or_default().to_string_lossy()), path: all[i].path.clone(), n: all[i].sum });
        }
    }
    if want[2] {
        for d in steam.iter().filter(|d| seen.insert(format!("{}/userdata", low(d)))) {
            for user in fs::read_dir(d.join("userdata")).into_iter().flatten().flatten() {
                let path = user.path().join("760").join("remote");
                let mut n = 0;
                for game in fs::read_dir(&path).into_iter().flatten().flatten() {
                    n += fs::read_dir(game.path().join("screenshots")).into_iter().flatten().flatten().filter(|f| f.path().to_str().and_then(scan::kind) == Some("shot")).count() as u32;
                }
                if n > 0 && !skip.contains(&low(&path)) {
                    out.push(Place { path, name: "Steam screenshots".into(), n: [0, 0, n, 0, 0, 0] });
                }
            }
        }
    }
    out.sort_by_key(|p| std::cmp::Reverse(p.n.iter().sum::<u32>()));
    out.truncate(80);
    Some(out)
}

/// Smallest size worth sorting, in KINDS order
const LEAST: [u64; 6] = [100_000, 300_000, 5_000, 1, 1_000, 1_000];

/// Finds up to `per` recently saved files of each kind for the first-run slabs. The second value in `roots` is the kind to prefer from that folder.
/// Starts with shallow folders and returns whatever it has when time runs out. Skips cloud-only files, since reading them would download them.
pub fn recent(roots: &[(PathBuf, &str)], per: usize, time: Duration) -> Vec<Found> {
    let own: HashSet<String> = roots.iter().map(|r| low(&r.0)).collect();
    let mut all: Vec<(bool, Found)> = roots.par_iter().map(|(root, first)| {
        let end = Instant::now() + time;
        let mut out: Vec<(bool, Found)> = Vec::new();
        let mut todo = VecDeque::from([root.clone()]);
        while let Some(dir) = todo.pop_front().filter(|_| Instant::now() < end) {
            let Ok(list) = fs::read_dir(&dir) else { continue };
            let list: Vec<_> = list.flatten().filter_map(|e| Some((e.file_name().to_str()?.to_lowercase(), e))).collect();
            if dir != *root && guard::owner(&dir, list.iter().map(|(n, _)| n.as_str())).is_some() {
                continue;
            }
            for (name, e) in list {
                if name.starts_with(['.', '~', '$']) {
                    continue;
                }
                let Ok(m) = e.metadata() else { continue };
                if m.is_symlink() || os::hidden(&m) {
                    continue;
                }
                let path = e.path();
                if m.is_dir() {
                    if guard::closed(&name).is_none() && !guard::mixed(&name) && name != "thumbnails" && !own.contains(&low(&path)) {
                        todo.push_back(path);
                    }
                    continue;
                }
                let Some(path) = path.to_str() else { continue };
                let Some(kind) = scan::kind(path).filter(|_| !guard::supplied(&name)) else { continue };
                if m.len() < LEAST[KINDS.iter().position(|k| *k == kind).unwrap()] || os::online_only(&m) {
                    continue;
                }
                let at = |t: std::io::Result<std::time::SystemTime>| t.map(scan::millis).unwrap_or(0);
                out.push((*first == kind, Found { path: path.into(), size: m.len() as i64, mtime: at(m.modified()), born: at(m.created()), kind, cloud: false, note: None }));
            }
            if out.len() > 4000 {
                newest(&mut out, per * 2);
            }
        }
        newest(&mut out, per * 2);
        // Keep renamed screenshots from showing up as photos
        for (_, f) in out.iter_mut().filter(|(_, f)| f.kind == "photo" && scan::ext(&f.path) == "png") {
            if scan::screen(&f.path) {
                f.kind = "shot";
            }
        }
        out
    }).flatten().collect();
    newest(&mut all, per);
    all.into_iter().map(|f| f.1).collect()
}

/// Keeps `per` of each kind: preferred folders first, then the most recent
fn newest(l: &mut Vec<(bool, Found)>, per: usize) {
    l.sort_by_key(|(first, f)| std::cmp::Reverse((*first, f.mtime.max(f.born))));
    let mut n = [0; 6];
    l.retain(|(_, f)| {
        let k = KINDS.iter().position(|k| *k == f.kind).unwrap();
        n[k] += 1;
        n[k] <= per
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scattered() {
        let dir = std::env::temp_dir().join(format!("keepskip-look-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let put = |p: &str, n: usize| {
            let p = dir.join(p);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, vec![1u8; n]).unwrap();
        };
        put("Pictures/a.jpg", 200_000); // Already in the list
        put("work/site/2025/스크린샷 1.png", 9_000);
        put("work/site/2025/clip.mp4", 400_000);
        put("work/site/note.txt", 40); // A kind that wasn't chosen
        for i in 0..4 {
            put(&format!("archive/{i}/IMG_{i}.jpg"), 200_000);
        }
        put("tools/app.dll", 10);
        put("tools/img/Screenshot 1.png", 9_000);
        put("code/.git/x", 1);
        put("code/Screenshot 2.png", 9_000);
        put("AppData/Local/Screenshot 3.png", 9_000);
        put("icons/a.png", 900);
        put("single.mp4", 400_000);
        put("Steam/steam.exe", 1);
        put("Steam/a.dll", 1);
        put("Steam/userdata/7/760/remote/620/screenshots/20250719081205_1.jpg", 9_000);
        put("Steam/userdata/7/760/remote/620/screenshots/thumbnails/20250719081205_1.jpg", 900);
        let find = |k: &[&str], go: &mut dyn FnMut(usize, f64) -> bool| look(&[dir.clone(), dir.clone()], &[dir.clone()], &[dir.join("Pictures")], &k.iter().map(|s| s.to_string()).collect::<Vec<_>>(), None, go);
        let mut far = vec![0.];
        let l = find(&["photo", "video", "shot"], &mut |_, f| { far.push(f); true }).unwrap();
        assert!(far.is_sorted() && far.iter().all(|f| *f <= 1.) && far[far.len() - 1] > 0.3, "{far:?}");
        let l: Vec<_> = l.iter().map(|p| (p.path.strip_prefix(&dir).unwrap().to_string_lossy().replace('\\', "/"), p.n)).collect();
        assert_eq!(l, [("archive".into(), [4, 0, 0, 0, 0, 0]), ("work/site/2025".into(), [0, 1, 1, 0, 0, 0]), ("Steam/userdata/7/760/remote".into(), [0, 0, 1, 0, 0, 0])]);
        assert_eq!(find(&["shot"], &mut |_, _| true).unwrap().len(), 2);
        assert!(find(&["shot"], &mut |n, _| n < 2).is_none());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn latest() {
        let dir = std::env::temp_dir().join(format!("keepskip-recent-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let put = |p: &str, n: usize, day: u64| {
            let p = dir.join(p);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, vec![1u8; n]).unwrap();
            // Everything was created just now, so set modified times in the future to tell them apart
            fs::File::options().write(true).open(&p).unwrap().set_modified(std::time::SystemTime::now() + Duration::from_secs(day * 86_400)).unwrap();
        };
        for i in 1..6 {
            put(&format!("Pictures/Summer/IMG_{i}.jpg"), 200_000, i);
        }
        put("Pictures/icon.png", 900, 9); // Too small
        put("Downloads/saved photo.jpg", 200_000, 20); // Files in Pictures come first
        put("Downloads/quote.pdf", 9_000, 1);
        put("Downloads/tools/a.dll", 10, 1);
        put("Downloads/tools/manual.txt", 40, 8);
        put("Documents/groceries.txt", 40, 2);
        put("Documents/code/.git/x", 1, 1);
        put("Documents/code/README.md", 40, 9);
        let find = |time| {
            let l = recent(&[(dir.join("Pictures"), "photo"), (dir.join("Downloads"), ""), (dir.join("Documents"), "doc"), (dir.join("missing"), "")], 3, time);
            let mut l: Vec<_> = l.iter().map(|f| format!("{} {}", f.kind, Path::new(&f.path).file_name().unwrap().to_string_lossy())).collect();
            l.sort();
            l
        };
        assert_eq!(find(Duration::from_secs(5)), ["doc quote.pdf", "memo groceries.txt", "photo IMG_3.jpg", "photo IMG_4.jpg", "photo IMG_5.jpg"]);
        assert!(find(Duration::ZERO).is_empty());
        fs::remove_dir_all(&dir).unwrap();
    }
}

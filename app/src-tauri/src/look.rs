//! 고른 저장 위치 밖에 흩어진 사진과 스크린샷을 찾는다. 파일을 열지 않고 이름과 크기만 보며, 찾은 폴더를 고르기 전에는 아무것도 기록하지 않는다.

use crate::{os, scan};
use serde::Serialize;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

pub const KINDS: [&str; 6] = ["photo", "video", "shot", "memo", "doc", "voice"];

#[derive(Serialize)]
pub struct Place {
    pub path: PathBuf,
    pub name: String,
    /// KINDS 순서의 개수
    pub n: [u32; 6],
}

struct Node {
    path: PathBuf,
    up: usize,
    own: [u32; 6],
    sum: [u32; 6],
    /// 프로그램에 딸린 아이콘이 아니라 정리할 만한 파일인지
    good: [u32; 6],
}

fn low(p: &Path) -> String {
    p.to_string_lossy().trim_end_matches(['/', '\\']).to_lowercase()
}

/// `roots` 아래를 훑어 고른 종류의 파일이 모인 폴더를 돌려준다. `skip`은 이미 목록에 있는 곳이라 보지 않고,
/// `open`은 드라이브나 사용자 폴더처럼 통째로 고르기에는 너무 넓은 곳이라 그 아래 폴더로 나눈다. `steam`은 Steam이 깔린 곳
pub fn look(roots: &[PathBuf], open: &[PathBuf], skip: &[PathBuf], kinds: &[String], steam: Option<PathBuf>, go: &mut dyn FnMut(usize) -> bool) -> Option<Vec<Place>> {
    let skip: HashSet<String> = skip.iter().map(|p| low(p)).collect();
    let open: HashSet<String> = open.iter().map(|p| low(p)).collect();
    let want: Vec<bool> = KINDS.iter().map(|k| kinds.iter().any(|w| w == k)).collect();
    let mut seen = HashSet::new();
    let (mut out, mut steam, mut count) = (Vec::new(), Vec::from_iter(steam), 0);
    for root in roots {
        if skip.contains(&low(root)) || !seen.insert(low(root)) {
            continue;
        }
        let mut all = vec![Node { path: root.clone(), up: 0, own: [0; 6], sum: [0; 6], good: [0; 6] }];
        let mut todo = vec![0];
        while let Some(at) = todo.pop() {
            count += 1;
            if !go(count) {
                return None;
            }
            let dir = all[at].path.clone();
            let Ok(list) = fs::read_dir(&dir) else { continue };
            let list: Vec<_> = list.flatten().filter_map(|e| Some((e.file_name().to_str()?.to_lowercase(), e))).collect();
            if at > 0 && list.iter().any(|(n, _)| n == ".git" || n == "node_modules" || n == ".obsidian") {
                continue;
            }
            // 프로그램이 깔린 폴더의 그림은 그 프로그램의 것이다. Steam은 그 안에 스크린샷을 둔다
            if !open.contains(&low(&dir)) && list.iter().any(|(n, _)| n.ends_with(".dll")) {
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
                    if !scan::closed(&name) && name != "steamapps" && !skip.contains(&low(&path)) && !(open.contains(&low(&path)) && !seen.insert(low(&path))) {
                        all.push(Node { path, up: at, own: [0; 6], sum: [0; 6], good: [0; 6] });
                        todo.push(all.len() - 1);
                    }
                    continue;
                }
                let kind = if scan::ext(&name) == "enex" { Some("memo") } else { path.to_str().and_then(scan::kind) };
                let Some(k) = kind.and_then(|k| KINDS.iter().position(|x| *x == k)).filter(|k| want[*k]) else { continue };
                all[at].own[k] += 1;
                all[at].good[k] += (m.len() >= [100_000, 300_000, 5_000, 1, 1_000, 1_000][k]) as u32;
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
        // 사진은 몇 장 이상 모여 있을 때만 정리할 폴더로 본다
        let worth = |n: &Node| n.good[0] >= 3 || n.good[1..].iter().any(|g| *g > 0);
        let mut todo = vec![0];
        while let Some(mut i) = todo.pop() {
            if open.contains(&low(&all[i].path)) {
                todo.extend(down[i].iter().filter(|c| worth(&all[**c])));
                continue;
            }
            // 파일이 한 갈래에만 있으면 그 폴더까지 내려간다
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
                    out.push(Place { path, name: "Steam 스크린샷".into(), n: [0, 0, n, 0, 0, 0] });
                }
            }
        }
    }
    out.sort_by_key(|p| std::cmp::Reverse(p.n.iter().sum::<u32>()));
    out.truncate(80);
    Some(out)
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
        put("Pictures/a.jpg", 200_000); // 이미 목록에 있는 곳
        put("작업/현장/2025/스크린샷 1.png", 9_000);
        put("작업/현장/2025/클립.mp4", 400_000);
        put("작업/현장/메모.txt", 40); // 고르지 않은 종류
        for i in 0..4 {
            put(&format!("보관/{i}/IMG_{i}.jpg"), 200_000);
        }
        put("도구/app.dll", 10);
        put("도구/img/Screenshot 1.png", 9_000);
        put("코드/.git/x", 1);
        put("코드/Screenshot 2.png", 9_000);
        put("AppData/Local/Screenshot 3.png", 9_000);
        put("아이콘/a.png", 900);
        put("혼자.mp4", 400_000);
        put("Steam/steam.exe", 1);
        put("Steam/a.dll", 1);
        put("Steam/userdata/7/760/remote/620/screenshots/20250719081205_1.jpg", 9_000);
        put("Steam/userdata/7/760/remote/620/screenshots/thumbnails/20250719081205_1.jpg", 900);
        let find = |k: &[&str], go: &mut dyn FnMut(usize) -> bool| look(&[dir.clone(), dir.clone()], &[dir.clone()], &[dir.join("Pictures")], &k.iter().map(|s| s.to_string()).collect::<Vec<_>>(), None, go);
        let l = find(&["photo", "video", "shot"], &mut |_| true).unwrap();
        let l: Vec<_> = l.iter().map(|p| (p.path.strip_prefix(&dir).unwrap().to_string_lossy().replace('\\', "/"), p.n)).collect();
        assert_eq!(l, [("보관".into(), [4, 0, 0, 0, 0, 0]), ("작업/현장/2025".into(), [0, 1, 1, 0, 0, 0]), ("Steam/userdata/7/760/remote".into(), [0, 0, 1, 0, 0, 0])]);
        assert_eq!(find(&["shot"], &mut |_| true).unwrap().len(), 2);
        assert!(find(&["shot"], &mut |n| n < 2).is_none());
        fs::remove_dir_all(&dir).unwrap();
    }
}

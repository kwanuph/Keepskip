//! Automatic sorting: reads many thumbnails at once and finds photos that are nearly the same.

use crate::{Keep, pics};
use image::imageops::FilterType::Triangle;
use image::{Rgb, RgbImage, imageops};
use rusqlite::{Connection, OptionalExtension, Result as Sql, params};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::mpsc;

/// How many small pictures there are in a row of a sheet
const ROW: u32 = 16;
/// Side of the gray copy kept for comparing photos
const SIDE: u32 = 24;

/// What's remembered about a picture, so the next time only new files are looked at
#[derive(Clone)]
struct Seen {
    /// The same 64 bits as the `look` column
    gist: i64,
    /// -1 if only the preview inside the photo was looked at
    sharp: f64,
    gray: Vec<u8>,
}

/// How much fine detail there is. Of two nearly equal shots, the blurred one has less.
fn sharp(i: &RgbImage) -> f64 {
    let g = imageops::grayscale(i);
    let (w, h) = g.dimensions();
    if w < 3 || h < 3 {
        return 0.;
    }
    let at = |x: u32, y: u32| g.get_pixel(x, y)[0] as f64;
    let (mut sum, mut sq, n) = (0., 0., ((w - 2) * (h - 2)) as f64);
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let v = 4. * at(x, y) - at(x - 1, y) - at(x + 1, y) - at(x, y - 1) - at(x, y + 1);
            sum += v;
            sq += v * v;
        }
    }
    sq / n - (sum / n).powi(2)
}

fn measure(i: &RgbImage, whole: bool) -> Seen {
    let small = imageops::grayscale(&imageops::resize(i, SIDE, SIDE, Triangle));
    Seen { gist: pics::gist(i), sharp: if whole { sharp(i) } else { -1. }, gray: small.into_raw() }
}

/// The middle of a picture, as a square
fn square(i: &RgbImage, side: u32) -> RgbImage {
    let (w, h) = i.dimensions();
    let s = w.min(h);
    let cut = imageops::crop_imm(i, (w - s) / 2, (h - s) / 2, s, s).to_image();
    imageops::resize(&cut, side, side, Triangle)
}

/// What stands in for a file without a picture: a page with lines, or a sound wave
fn plain(kind: &str, id: i64, side: u32) -> RgbImage {
    let (paper, ink) = match kind {
        "memo" => ([255, 240, 190], [206, 184, 122]),
        "voice" => ([214, 223, 236], [92, 116, 156]),
        "video" => ([92, 100, 116], [150, 158, 174]),
        _ => ([250, 250, 252], [186, 192, 204]),
    };
    let rnd = |n: u32| ((id as u64).wrapping_mul(2_654_435_761).wrapping_add(n as u64 * 40_503) >> 7) % 100;
    RgbImage::from_fn(side, side, |x, y| {
        let (u, v) = (x * 100 / side, y * 100 / side);
        let on = if kind == "voice" {
            let bar = u / 8;
            u % 8 < 4 && (12..88).contains(&u) && v.abs_diff(50) < 8 + rnd(bar) as u32 * 28 / 100
        } else if kind == "video" {
            false
        } else {
            let line = v / 12;
            v % 12 < 5 && (2..7).contains(&line) && u >= 16 && u < 50 + rnd(line) as u32 * 34 / 100
        };
        Rgb(if on { ink } else { paper })
    })
}

/// Many small pictures in one image, `ROW` across, in the order of `ids`. Also remembers what each one looks like. With a `side` of 0, that's all it does.
pub fn sheet(keep: &Keep, ids: &[i64], side: u32) -> Option<Vec<u8>> {
    let files: Vec<Option<(PathBuf, i64, bool, String, bool, (i64, i64))>> = {
        let db = keep.db.lock().unwrap();
        let mut q = db.prepare_cached("select path, mtime, cloud, kind, exists (select 1 from seen s where s.file = f.id and s.stamp = f.mtime), coalesce(w, 0), coalesce(h, 0) from file f where id = ?").ok()?;
        ids.iter().map(|id| q.query_row([id], |r| Ok((PathBuf::from(r.get::<_, String>(0)?), r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, (r.get(5)?, r.get(6)?)))).optional().ok().flatten()).collect()
    };
    let mut out = RgbImage::from_pixel(ROW * side, (ids.len() as u32).div_ceil(ROW) * side, Rgb([246, 247, 249]));
    let (tx, rx) = mpsc::channel();
    let mut todo = 0;
    for (n, (f, &id)) in files.iter().zip(ids).enumerate() {
        let Some((path, stamp, cloud, kind, known, real)) = f.clone() else { continue };
        let photo = matches!(kind.as_str(), "photo" | "shot");
        if side == 0 && (known || !photo) {
            continue;
        }
        if matches!(kind.as_str(), "memo" | "voice") {
            imageops::replace(&mut out, &plain(&kind, id, side), (n as u32 % ROW * side) as i64, (n as u32 / ROW * side) as i64);
            continue;
        }
        let (tx, cache) = (tx.clone(), keep.cache.clone());
        todo += 1;
        keep.pool.run(move || {
            let i = pics::glance(&cache, id, stamp, &path, cloud, real);
            let new = i.as_ref().filter(|_| !known && photo).map(|(i, whole)| (id, stamp, measure(i, *whole)));
            let _ = tx.send((n, (side > 0).then(|| i.map_or_else(|| plain(&kind, id, side), |(i, _)| square(&i, side))), new));
        });
    }
    drop(tx);
    let mut new = Vec::new();
    for (n, i, s) in rx.iter().take(todo) {
        if let Some(i) = i {
            imageops::replace(&mut out, &i, (n as u32 % ROW * side) as i64, (n as u32 / ROW * side) as i64);
        }
        new.extend(s);
    }
    if !new.is_empty() {
        let _ = remember(&mut keep.db.lock().unwrap(), &new);
    }
    if side == 0 { Some(Vec::new()) } else { pics::jpeg(&out, 84) }
}

fn remember(db: &mut Connection, new: &[(i64, i64, Seen)]) -> Sql<()> {
    let tx = db.transaction()?;
    for (id, stamp, s) in new {
        tx.prepare_cached("insert into seen (file, stamp, gist, sharp, gray) values (?, ?, ?, ?, ?) on conflict (file) do update set stamp = excluded.stamp, gist = excluded.gist, sharp = excluded.sharp, gray = excluded.gray")?.execute(params![id, stamp, s.gist, s.sharp, s.gray])?;
    }
    tx.commit()
}

struct Pic {
    id: i64,
    t: i64,
    px: i64,
    /// The date comes from the photo itself, so it's more likely the original
    exact: bool,
    shot: bool,
    seen: Seen,
}

/// Mean and largest difference between two gray copies, after evening out the brightness
fn apart(a: &[u8], b: &[u8]) -> (f64, f64) {
    let mean = |l: &[u8]| l.iter().map(|&v| v as f64).sum::<f64>() / l.len() as f64;
    let (ma, mb) = (mean(a), mean(b));
    let (sum, top) = a.iter().zip(b).map(|(&x, &y)| ((x as f64 - ma) - (y as f64 - mb)).abs()).fold((0., 0f64), |(s, m), d| (s + d, m.max(d)));
    (sum / a.len() as f64 + (ma - mb).abs() * 0.15, top)
}

/// How much is going on in a picture. Nearly empty ones all look alike.
fn busy(l: &[u8]) -> f64 {
    let mean = l.iter().map(|&v| v as f64).sum::<f64>() / l.len() as f64;
    (l.iter().map(|&v| (v as f64 - mean).powi(2)).sum::<f64>() / l.len() as f64).sqrt()
}

/// How well the shapes in two gray copies match, 1 at most, and how strong the shapes are in the one with less. Two skies or two sunsets have the same brightness from top to bottom, so that's taken out first.
fn shapes(a: &[u8], b: &[u8]) -> (f64, f64) {
    let n = SIDE as usize;
    let flat = |l: &[u8]| {
        let mut m: Vec<f64> = l.iter().map(|&v| v as f64).collect();
        m.chunks_mut(n).for_each(|r| {
            let mean = r.iter().sum::<f64>() / n as f64;
            r.iter_mut().for_each(|v| *v -= mean);
        });
        m
    };
    let (a, b) = (flat(a), flat(b));
    let sum = |x: &[f64], y: &[f64]| x.iter().zip(y).map(|(p, q)| p * q).sum::<f64>();
    let (all, both) = ((sum(&a, &a), sum(&b, &b)), sum(&a, &b));
    (both / (all.0 * all.1).sqrt().max(1.), (all.0.min(all.1) / (n * n) as f64).sqrt())
}

/// Mean and largest difference of sixteen parts, each moved by up to two dots to where it fits best. The camera moves a little between two shots, so comparing dot by dot says little.
fn moved(a: &[u8], b: &[u8]) -> (f64, f64) {
    const N: i32 = SIDE as i32;
    const PART: i32 = N / 4;
    let mean = |l: &[u8]| l.iter().map(|&v| v as f64).sum::<f64>() / l.len() as f64;
    let (ma, mb, by) = (mean(a), mean(b), (busy(a) / busy(b).max(1.)).clamp(0.8, 1.25));
    let a: Vec<f64> = a.iter().map(|&v| v as f64 - ma).collect();
    let b: Vec<f64> = b.iter().map(|&v| (v as f64 - mb) * by).collect();
    let (mut sum, mut top) = (0., 0f64);
    for part in 0..16 {
        let (px, py) = (part % 4 * PART, part / 4 * PART);
        let mut best = f64::MAX;
        for (dx, dy) in (-2..=2).flat_map(|dy| (-2..=2).map(move |dx| (dx, dy))) {
            let (mut off, mut n) = (0., 0);
            for y in py.max(-dy)..(py + PART).min(N - dy) {
                for x in px.max(-dx)..(px + PART).min(N - dx) {
                    off += (a[(y * N + x) as usize] - b[((y + dy) * N + x + dx) as usize]).abs();
                    n += 1;
                }
            }
            best = best.min(off / n as f64);
        }
        sum += best;
        top = top.max(best);
    }
    (sum / 16., top)
}

fn alike(a: &Pic, b: &Pic) -> bool {
    if a.shot != b.shot {
        return false;
    }
    // A preview differs a little from the photo itself, so accept more. `near` looks at those again.
    let (more, by, less) = if a.seen.sharp < 0. || b.seen.sharp < 0. { (4, 1.5, 0.05) } else { (0, 1., 0.) };
    let bits = (a.seen.gist ^ b.seen.gist).count_ones().saturating_sub(more);
    let near = !a.shot && (a.t - b.t).abs() <= 120_000; // Taken right after another
    if bits > if near { 18 } else { 12 } {
        return false;
    }
    let (mean, top) = apart(&a.seen.gray, &b.seen.gray);
    let (mean, top) = (mean / by, top / by);
    // Screenshots of one app share most of the screen, so only accept the very same one
    if a.shot || busy(&a.seen.gray) < 9. {
        return bits <= 2 && mean <= 1.2 && top <= 14.;
    }
    let (same, form) = shapes(&a.seen.gray, &b.seen.gray);
    let same = same + less;
    // What `near` accepts was measured on 336 photos, each cropped, turned and lit as if taken again, and against another part of the same scene
    if near && form >= 5. && same >= 0.3 {
        let (mean, top) = moved(&a.seen.gray, &b.seen.gray);
        return mean / by <= form * 0.45 && top / by <= form * 1.1;
    }
    // A copy is almost exactly the same. In a calm picture, the bits may differ even so.
    same >= 0.97 && if bits > 6 { mean <= 1. && top <= 6. } else { mean <= 3. && top <= 20. }
}

/// Groups the photos that are nearly the same, the best one first: the largest, then the original, then the sharpest
fn group(mut l: Vec<Pic>) -> Vec<Vec<i64>> {
    l.sort_by_key(|p| (p.t, p.id));
    // Photos that share a quarter of their bits, or were taken right after another, are compared. Nothing else can be close enough, except by chance.
    let mut band: HashMap<(u8, u16), Vec<usize>> = HashMap::new();
    let (mut heads, mut sets): (Vec<usize>, Vec<Vec<usize>>) = Default::default();
    for (n, p) in l.iter().enumerate() {
        let keys: Vec<(u8, u16)> = (0..4).map(|k| (k, (p.seen.gist >> (16 * k)) as u16)).collect();
        // A set is compared by its first photo, so it can't drift into something else
        let mut near: Vec<usize> = (0..sets.len()).rev().take_while(|&s| p.t - l[*sets[s].last().unwrap()].t <= 120_000).take(12).collect();
        near.extend(keys.iter().filter_map(|k| band.get(k)).flat_map(|v| v.iter().rev().take(60)));
        match near.into_iter().find(|&s| alike(&l[heads[s]], p)) {
            Some(s) => sets[s].push(n),
            None => {
                keys.into_iter().for_each(|k| band.entry(k).or_default().push(sets.len()));
                heads.push(n);
                sets.push(vec![n]);
            }
        }
    }
    sets.into_iter().filter(|s| s.len() > 1).map(|mut s| {
        let top = s.iter().map(|&n| l[n].px).max().unwrap_or(0);
        let rank = |n: usize| (l[n].px * 10 >= top * 9, l[n].exact, l[n].seen.sharp);
        s.sort_by(|&a, &b| rank(b).partial_cmp(&rank(a)).unwrap_or(std::cmp::Ordering::Equal));
        s.into_iter().map(|n| l[n].id).collect()
    }).collect()
}

fn known(keep: &Keep, ids: &[i64]) -> Result<Vec<Pic>, String> {
    (|| -> Sql<Vec<Pic>> {
        let db = keep.db.lock().unwrap();
        let mut q = db.prepare("select f.t, f.w * f.h, f.exact, f.kind = 'shot', s.gist, s.sharp, s.gray from file f join seen s on s.file = f.id and s.stamp = f.mtime where f.id = ?")?;
        let mut l = Vec::new();
        for &id in ids {
            l.extend(q.query_row([id], |r| Ok(Pic { id, t: r.get(0)?, px: r.get::<_, Option<i64>>(1)?.unwrap_or(0), exact: r.get(2)?, shot: r.get(3)?, seen: Seen { gist: r.get(4)?, sharp: r.get(5)?, gray: r.get(6)? } })).optional()?);
        }
        Ok(l)
    })().map_err(|e| e.to_string())
}

/// Which of these files are nearly the same photo
pub fn near(keep: &Keep, ids: &[i64]) -> Result<Vec<Vec<i64>>, String> {
    keep.db.lock().unwrap().execute("delete from seen where file not in (select id from file)", []).map_err(|e| e.to_string())?;
    let l = known(keep, ids)?;
    let quick: HashSet<i64> = l.iter().filter(|p| p.seen.sharp < 0.).map(|p| p.id).collect();
    let g = group(l);
    if !g.iter().flatten().any(|id| quick.contains(id)) {
        return Ok(g);
    }
    // Found by their previews, so look at the photos themselves before saying they're the same
    let some: Vec<i64> = g.into_iter().flatten().collect();
    let (tx, rx) = mpsc::channel();
    for &id in some.iter().filter(|id| quick.contains(id)) {
        let Some((path, stamp)) = keep.db.lock().unwrap().query_row("select path, mtime from file where id = ?", [id], |r| Ok((PathBuf::from(r.get::<_, String>(0)?), r.get(1)?))).optional().map_err(|e| e.to_string())? else { continue };
        let (tx, cache) = (tx.clone(), keep.cache.clone());
        keep.pool.run(move || {
            let i = pics::small(&cache, id, stamp, &path, pics::asset(&path).is_some()).ok().and_then(|b| image::load_from_memory(&b).ok());
            let _ = tx.send(i.map(|i| (id, stamp, measure(&i.into_rgb8(), true))));
        });
    }
    drop(tx);
    remember(&mut keep.db.lock().unwrap(), &rx.iter().flatten().collect::<Vec<_>>()).map_err(|e| e.to_string())?;
    Ok(group(known(keep, &some)?.into_iter().filter(|p| p.seen.sharp >= 0.).collect()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn photo(seed: u32, w: u32, h: u32, by: u32) -> RgbImage {
        RgbImage::from_fn(w, h, |x, y| {
            let (u, v) = ((x + by) as f64 / w as f64, y as f64 / h as f64);
            let s = seed as f64;
            let f = |a: f64| (((u * (3. + s) + a).sin() * (v * (2. + s * 0.7) + a * 2.).cos()) * 90. + 128. + ((x / 3 + y / 3) % 2) as f64 * 24.) as u8;
            Rgb([f(0.3), f(0.8), f(1.4)])
        })
    }
    fn pic(id: i64, t: i64, i: &RgbImage, exact: bool) -> Pic {
        Pic { id, t, px: (i.width() * i.height()) as i64, exact, shot: false, seen: measure(i, true) }
    }

    #[test]
    fn finds_copies_and_repeats() {
        let day = 86_400_000;
        let a = photo(1, 320, 240, 0);
        let soft = imageops::blur(&a, 2.5);
        let small = imageops::resize(&a, 160, 120, Triangle);
        let l = vec![
            pic(1, 0, &a, true),
            pic(2, 4_000, &soft, true),           // The same moment, out of focus
            pic(3, 30 * day, &small, false),      // A smaller copy sent through a messenger
            pic(4, 9_000, &photo(5, 320, 240, 0), true), // Something else at the same time
            pic(5, 60 * day, &photo(9, 320, 240, 0), true),
        ];
        let g = group(l);
        assert_eq!(g.len(), 1, "{g:?}");
        assert_eq!(g[0], [1, 2, 3], "the largest and sharpest comes first");
    }

    #[test]
    fn different_skies_are_not_alike() {
        // The same colors from top to bottom, with something small in another place
        let sky = |at: u32| RgbImage::from_fn(320, 240, |x, y| if x.abs_diff(at) < 22 && y.abs_diff(170) < 16 { Rgb([20; 3]) } else { Rgb([(60 + y / 2) as u8; 3]) });
        let day = 86_400_000;
        let g = group(vec![pic(1, 0, &sky(60), true), pic(2, 40 * day, &sky(250), true), pic(3, 90 * day, &imageops::resize(&sky(60), 200, 150, Triangle), false)]);
        assert_eq!(g, [vec![1, 3]]);
    }

    #[test]
    fn a_scene_taken_again_is_alike() {
        let a = photo(2, 480, 360, 0);
        let moved = imageops::crop_imm(&a, 18, 12, 440, 330).to_image();
        // The same hill from another spot: the left and the right of one wide photo
        let wide = RgbImage::from_fn(640, 240, |x, y| if y > 200 - x / 5 { Rgb([(40 + (x / 9 + y / 7) % 3 * 30) as u8; 3]) } else { Rgb([if x > 420 && y > 60 { 90 } else { 225 }; 3]) });
        let half = |x: u32| imageops::crop_imm(&wide, x, 0, 320, 240).to_image();
        let l = vec![pic(1, 0, &a, true), pic(2, 40_000, &moved, true), pic(3, 500_000, &half(0), true), pic(4, 540_000, &half(320), true)];
        assert_eq!(group(l).into_iter().map(|mut g| { g.sort(); g }).collect::<Vec<_>>(), [vec![1, 2]]);
    }

    #[test]
    fn empty_pictures_are_not_alike() {
        let flat = |v: u8, dot: u32| RgbImage::from_fn(320, 240, |x, y| if x / 40 == dot && y / 40 == 2 { Rgb([0; 3]) } else { Rgb([v; 3]) });
        let l = (0..4).map(|n| pic(n, n * 86_400_000, &flat(240, n as u32 * 2), true)).collect();
        assert!(group(l).is_empty());
    }
}

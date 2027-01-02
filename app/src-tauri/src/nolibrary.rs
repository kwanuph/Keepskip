//! Computers: there's no photo library, only files. Tests put photos in a pretend one.

use crate::pics::Miss;
use crate::scan::{Found, Meta};
use image::RgbImage;
use std::collections::HashSet;
use std::path::PathBuf;

#[cfg(test)]
pub mod pretend {
    use super::*;
    use std::sync::Mutex;

    /// Photos as (id, kind, time)
    pub static PHOTOS: Mutex<Vec<(String, &str, i64)>> = Mutex::new(Vec::new());
    /// What the user answers when asked about deleting
    pub static ANSWER: Mutex<Result<(), &str>> = Mutex::new(Ok(()));
    /// How many times the user was asked
    pub static ASKED: Mutex<usize> = Mutex::new(0);

    /// Albums as (id, name, ids of the photos in it)
    pub static ALBUMS: Mutex<Vec<(String, String, Vec<String>)>> = Mutex::new(Vec::new());
    /// Whether only some of the photos are allowed
    pub static SOME: Mutex<bool> = Mutex::new(false);
    /// Tests that use the library go one at a time
    pub static TURN: Mutex<()> = Mutex::new(());

    pub fn list(want: &dyn Fn(&str) -> bool) -> Vec<Found> {
        PHOTOS.lock().unwrap().iter().filter(|p| want(p.1)).map(|p| Found { path: crate::pics::in_library(&p.0), size: 0, mtime: p.2, born: p.2, kind: p.1, cloud: false, note: None }).collect()
    }
}

pub fn allowed() -> bool {
    cfg!(test)
}

/// Nothing to ask for here
pub fn leave() -> &'static str {
    ""
}

pub fn full() -> bool {
    #[cfg(test)]
    return !*pretend::SOME.lock().unwrap();
    #[cfg(not(test))]
    false
}

pub fn list(_want: &dyn Fn(&str) -> bool, _go: &mut dyn FnMut(usize, f64) -> bool) -> Result<Vec<Found>, &'static str> {
    #[cfg(test)]
    return Ok(pretend::list(_want));
    #[cfg(not(test))]
    Err("off")
}

pub fn recent(_per: usize) -> Vec<Found> {
    Vec::new()
}

pub fn there(_id: &str) -> bool {
    #[cfg(test)]
    return pretend::PHOTOS.lock().unwrap().iter().any(|p| p.0 == _id);
    #[cfg(not(test))]
    false
}

pub fn closed() -> bool {
    false
}

pub fn here(ids: &[&str]) -> Result<HashSet<String>, &'static str> {
    Ok(ids.iter().filter(|i| there(i)).map(|i| i.to_string()).collect())
}

pub fn facts(ids: &[String]) -> Vec<Meta> {
    #[cfg(test)]
    let one = |id: &String| pretend::PHOTOS.lock().unwrap().iter().find(|p| p.0 == *id).map(|p| Meta { t: p.2, exact: true, w: 3024, h: 4032, ..Default::default() });
    #[cfg(not(test))]
    let one = |_: &String| None;
    ids.iter().map(|id| one(id).unwrap_or(Meta { skip: true, ..Default::default() })).collect()
}

pub fn name(_id: &str) -> Option<String> {
    #[cfg(test)]
    return there(_id).then(|| format!("IMG_{}.HEIC", &_id[..4]));
    #[cfg(not(test))]
    None
}

pub fn calm() {}

pub fn image(_id: &str, _size: u32, _online: bool) -> Result<RgbImage, Miss> {
    Err(Miss::Never)
}

pub fn movie(_id: &str, _stamp: i64, _online: bool) -> Result<PathBuf, Miss> {
    Err(Miss::Never)
}

pub fn delete(_ids: &[String]) -> Result<(), &'static str> {
    #[cfg(test)]
    {
        *pretend::ASKED.lock().unwrap() += 1;
        (*pretend::ANSWER.lock().unwrap())?;
        pretend::PHOTOS.lock().unwrap().retain(|p| !_ids.contains(&p.0));
        return Ok(());
    }
    #[cfg(not(test))]
    Err("off")
}

/* ---------- Albums ---------- */

pub struct Album {
    pub id: String,
    pub name: String,
    pub files: Vec<String>,
}

#[cfg_attr(not(test), allow(dead_code))]
pub struct Step {
    pub id: Option<String>,
    pub name: Option<String>,
    pub add: Vec<String>,
    pub drop: Vec<String>,
}

pub fn albums() -> Vec<Album> {
    #[cfg(test)]
    return pretend::ALBUMS.lock().unwrap().iter().map(|a| Album { id: a.0.clone(), name: a.1.clone(), files: a.2.clone() }).collect();
    #[cfg(not(test))]
    Vec::new()
}

pub fn arrange(_steps: &[Step]) -> Result<Vec<Option<String>>, &'static str> {
    #[cfg(test)]
    {
        let mut all = pretend::ALBUMS.lock().unwrap();
        return Ok(_steps.iter().map(|s| {
            let id = s.id.clone().unwrap_or_else(|| format!("{}-new/L0/040", s.name.as_ref().unwrap()));
            if s.id.is_none() {
                all.push((id.clone(), String::new(), Vec::new()));
            }
            let a = all.iter_mut().find(|a| a.0 == id)?;
            a.1 = s.name.clone().unwrap_or(a.1.clone());
            a.2.retain(|f| !s.drop.contains(f));
            a.2.extend(s.add.iter().cloned());
            Some(id)
        }).collect());
    }
    #[cfg(not(test))]
    Err("off")
}

pub fn remove(_ids: &[String]) -> Result<(), &'static str> {
    #[cfg(test)]
    {
        *pretend::ASKED.lock().unwrap() += 1;
        (*pretend::ANSWER.lock().unwrap())?;
        pretend::ALBUMS.lock().unwrap().retain(|a| !_ids.contains(&a.0));
        return Ok(());
    }
    #[cfg(not(test))]
    Err("off")
}

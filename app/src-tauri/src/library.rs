//! iPhone: the photo library. Its photos have no path, so each one is known by the library's own id (see `asset` in pics.rs).

use crate::apple::copy;
use crate::pics::{self, Miss};
use crate::scan::{self, Found, Meta};
use block2::RcBlock;
use image::metadata::Orientation;
use image::{DynamicImage, RgbImage};
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::{msg_send, sel};
use objc2_core_foundation::CGSize;
use objc2_core_graphics::CGImage;
use objc2_foundation::{NSArray, NSDate, NSDictionary, NSError, NSNumber, NSSortDescriptor, NSString, NSURL};
use objc2_photos::*;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Condvar, Mutex, mpsc};
use std::time::Duration;

fn status() -> PHAuthorizationStatus {
    unsafe { PHPhotoLibrary::authorizationStatusForAccessLevel(PHAccessLevel::ReadWrite) }
}

/// Whether the library can be read, all of it or the photos the user picked
fn fine(s: PHAuthorizationStatus) -> bool {
    s == PHAuthorizationStatus::Authorized || s == PHAuthorizationStatus::Limited
}

pub fn allowed() -> bool {
    fine(status())
}

/// Whether all of the library can be read. Without that iOS keeps albums out of reach.
pub fn full() -> bool {
    status() == PHAuthorizationStatus::Authorized
}

/// What the user has allowed: nothing decided yet, all photos, only some or none
pub fn leave() -> &'static str {
    match status() {
        PHAuthorizationStatus::NotDetermined => "ask",
        PHAuthorizationStatus::Authorized => "all",
        PHAuthorizationStatus::Limited => "some",
        _ => "no",
    }
}

/// The first time, iOS asks for permission and this waits for the answer
pub fn ask() -> bool {
    if status() != PHAuthorizationStatus::NotDetermined {
        return allowed();
    }
    let (tx, rx) = mpsc::channel();
    let done = RcBlock::new(move |s: PHAuthorizationStatus| {
        let _ = tx.send(s);
    });
    unsafe { PHPhotoLibrary::requestAuthorizationForAccessLevel_handler(PHAccessLevel::ReadWrite, &done) };
    rx.recv().is_ok_and(fine)
}

fn assets<'a>(ids: impl IntoIterator<Item = &'a str>) -> Retained<PHFetchResult<PHAsset>> {
    let ids: Vec<_> = ids.into_iter().map(NSString::from_str).collect();
    unsafe { PHAsset::fetchAssetsWithLocalIdentifiers_options(&NSArray::from_retained_slice(&ids), None) }
}

fn asset(id: &str) -> Option<Retained<PHAsset>> {
    unsafe { assets([id]).firstObject() }
}

pub fn there(id: &str) -> bool {
    autoreleasepool(|_| asset(id).is_some())
}

/// Whether iOS can't open the library right now, as while it's being updated or repaired. It then looks empty, which doesn't mean the photos were deleted.
pub fn closed() -> bool {
    let why: Option<Retained<NSError>> = unsafe { msg_send![&*PHPhotoLibrary::sharedPhotoLibrary(), unavailabilityReason] };
    why.is_some()
}

/// Which of these are still in the library
pub fn here(ids: &[&str]) -> Result<HashSet<String>, &'static str> {
    if ids.is_empty() {
        return Ok(HashSet::new());
    }
    if closed() {
        return Err("busy");
    }
    Ok(ids.chunks(500).flat_map(|c| autoreleasepool(|_| {
        let all = assets(c.iter().copied());
        (0..unsafe { all.count() }).map(|i| unsafe { all.objectAtIndex(i).localIdentifier() }.to_string()).collect::<Vec<_>>()
    })).collect())
}

fn kind(a: &PHAsset) -> Option<&'static str> {
    match unsafe { a.mediaType() } {
        PHAssetMediaType::Video => Some("video"),
        PHAssetMediaType::Image if unsafe { a.mediaSubtypes() }.contains(PHAssetMediaSubtype::PhotoScreenshot) => Some("shot"),
        PHAssetMediaType::Image => Some("photo"),
        _ => None,
    }
}

fn millis(d: Option<Retained<NSDate>>) -> i64 {
    d.map_or(0, |d| (d.timeIntervalSince1970() * 1000.).round() as i64)
}

fn found(a: &PHAsset, kind: &'static str) -> Found {
    let (id, made, edit) = unsafe { (a.localIdentifier(), a.creationDate(), a.modificationDate()) };
    Found { path: pics::in_library(&id.to_string()), size: 0, mtime: millis(edit), born: millis(made), kind, cloud: false, note: None }
}

/// The newest photos, videos and screenshots, up to `per` of each, for the slabs on the first screens. Never asks for permission, and only goes back so far.
pub fn recent(per: usize) -> Vec<Found> {
    if !allowed() {
        return Vec::new();
    }
    autoreleasepool(|_| {
        let all = unsafe {
            let with = PHFetchOptions::new();
            with.setIncludeAssetSourceTypes(PHAssetSourceType::TypeUserLibrary);
            let newest = NSSortDescriptor::sortDescriptorWithKey_ascending(Some(&NSString::from_str("creationDate")), false);
            with.setSortDescriptors(Some(&NSArray::from_retained_slice(&[newest])));
            PHAsset::fetchAssetsWithOptions(Some(&with))
        };
        let mut out: Vec<Found> = Vec::new();
        for i in 0..unsafe { all.count() }.min(4000) {
            let a = unsafe { all.objectAtIndex(i) };
            let Some(k) = kind(&a) else { continue };
            if out.iter().filter(|f| f.kind == k).count() < per {
                out.push(found(&a, k));
            }
            if out.len() >= per * 3 {
                break;
            }
        }
        out
    })
}

/// Every photo of the chosen kinds. Hidden ones, shared albums and all but the main shot of a burst are left out. `go` is the same as in scan::walk.
pub fn list(want: &dyn Fn(&str) -> bool, go: &mut dyn FnMut(usize, f64) -> bool) -> Result<Vec<Found>, &'static str> {
    if !ask() {
        return Err("denied");
    }
    if closed() {
        return Err("busy");
    }
    let all = unsafe {
        let with = PHFetchOptions::new();
        with.setIncludeAssetSourceTypes(PHAssetSourceType::TypeUserLibrary);
        PHAsset::fetchAssetsWithOptions(Some(&with))
    };
    let n = unsafe { all.count() };
    let mut out = Vec::new();
    for i in 0..n {
        if i % 64 == 0 && !go(out.len(), i as f64 / n as f64) {
            return Err("stop");
        }
        out.extend(autoreleasepool(|_| {
            let a = unsafe { all.objectAtIndex(i) };
            let kind = kind(&a).filter(|k| want(k))?;
            Some(found(&a, kind))
        }));
    }
    Ok(out)
}

/// Everything about each photo but its name. Looking up many at once takes about as long as one.
pub fn facts(ids: &[String]) -> Vec<Meta> {
    let read = |a: &PHAsset| unsafe {
        let at = a.location().map(|l| l.coordinate());
        Meta {
            t: scan::wall(millis(a.creationDate().or_else(|| a.modificationDate()))),
            exact: a.creationDate().is_some(),
            w: a.pixelWidth() as i64,
            h: a.pixelHeight() as i64,
            lat: at.map(|c| c.latitude),
            lon: at.map(|c| c.longitude),
            secs: Some(a.duration()).filter(|s| *s > 0.),
            ..Default::default()
        }
    };
    let mut got: HashMap<String, Meta> = autoreleasepool(|_| {
        let all = assets(ids.iter().map(String::as_str));
        (0..unsafe { all.count() }).map(|i| unsafe { all.objectAtIndex(i) }).map(|a| (unsafe { a.localIdentifier() }.to_string(), read(&a))).collect()
    });
    ids.iter().map(|id| got.remove(id).unwrap_or(Meta { skip: true, ..Default::default() })).collect() // Skipped if it was deleted while the library was being read
}

/// The name a photo's file had when it came into the library, or nothing if iOS can't tell it now. It asks another process, which sometimes never answers, so nothing may wait for this.
pub fn name(id: &str) -> Option<String> {
    autoreleasepool(|_| unsafe {
        let all = PHAssetResource::assetResourcesForAsset(&*asset(id)?);
        Some(scan::joined(&all.firstObject()?.originalFilename().to_string()))
    })
}

/// Lets everything else on the phone go before what this thread does
pub fn calm() {
    unsafe { libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_UTILITY, 0) };
}

/// A photo, or a frame from a video. Fetched from iCloud only if there's no copy on this device and `online` is on. Without a connection, or if the library is out of reach for a moment, the page asks again later.
pub fn image(id: &str, size: u32, online: bool) -> Result<RgbImage, Miss> {
    autoreleasepool(|_| {
        let a = asset(id).ok_or(Miss::Never)?;
        draw(&a, size, online).ok_or(if online { Miss::Later } else { Miss::Far })
    })
}

/// Something the photo library hands over on a thread of its own
struct Given(Option<Retained<AnyObject>>);
unsafe impl Send for Given {} // UIImage can be used from any thread

fn draw(a: &PHAsset, size: u32, online: bool) -> Option<RgbImage> {
    let (tx, rx) = mpsc::channel();
    let done = RcBlock::new(move |i: *mut AnyObject, _: *mut NSDictionary| {
        let _ = tx.send(Given(unsafe { Retained::retain(i) }));
    });
    let side = CGSize::new(size as f64, size as f64);
    let all = unsafe { PHImageManager::defaultManager() };
    let ask: PHImageRequestID = unsafe {
        let with = PHImageRequestOptions::new();
        with.setSynchronous(!online); // Waiting this way can't be given up on, so a download is waited for below
        with.setDeliveryMode(PHImageRequestOptionsDeliveryMode::HighQualityFormat);
        with.setResizeMode(PHImageRequestOptionsResizeMode::Exact);
        with.setNetworkAccessAllowed(online);
        msg_send![&*all, requestImageForAsset: a, targetSize: side, contentMode: PHImageContentMode::AspectFit, options: &*with, resultHandler: &*done]
    };
    match rx.recv_timeout(Duration::from_secs(if online { 25 } else { 60 })) {
        Ok(i) => upright(&*i.0?),
        Err(_) => {
            unsafe { all.cancelImageRequest(ask) };
            None
        }
    }
}

/// The pixels of a UIImage, turned the way it's shown
fn upright(i: &AnyObject) -> Option<RgbImage> {
    let (bits, turn): (*const CGImage, isize) = unsafe { (msg_send![i, CGImage], msg_send![i, imageOrientation]) };
    let exif = [1, 3, 8, 6, 2, 4, 5, 7].get(turn as usize)?; // UIImageOrientation counts them in another order
    let mut out = DynamicImage::ImageRgb8(copy(unsafe { bits.as_ref() }?)?);
    out.apply_orientation(Orientation::from_exif(*exif)?);
    Some(out.into_rgb8())
}

/// A video being played, and where its file is. The file can only be read while the asset is around.
struct Film {
    id: String,
    /// When it was last edited
    stamp: i64,
    path: PathBuf,
    _asset: Retained<AnyObject>,
}
unsafe impl Send for Film {} // An AVAsset can be used from any thread

/// The page asks for a video piece by piece, so the last few stay open
static FILMS: Mutex<Vec<Film>> = Mutex::new(Vec::new());

/// Where a video's file is, so it can be played. As edited in the Photos app, if that was saved as a file. Slow motion isn't, so it plays as it was shot.
///
/// With `online` off, a video that's only in iCloud isn't downloaded.
pub fn movie(id: &str, stamp: i64, online: bool) -> Result<PathBuf, Miss> {
    let ready = || FILMS.lock().unwrap().iter().find(|f| f.id == id && f.stamp == stamp).map(|f| f.path.clone());
    if let Some(p) = ready() {
        return Ok(p);
    }
    // The page asks for several pieces at once. The first one fetches the video and the others wait for it.
    static COMING: (Mutex<Vec<String>>, Condvar) = (Mutex::new(Vec::new()), Condvar::new());
    let mut coming = COMING.0.lock().unwrap();
    if coming.iter().any(|c| c == id) {
        if !online {
            return Err(Miss::Far); // It may take long, so don't wait here
        }
        while coming.iter().any(|c| c == id) {
            coming = COMING.1.wait(coming).unwrap();
        }
        return ready().ok_or(Miss::Never);
    }
    coming.push(id.into());
    drop(coming);
    let got = film(id, PHVideoRequestOptionsVersion::Current, online).or_else(|e| if matches!(e, Miss::Far) { Err(e) } else { film(id, PHVideoRequestOptionsVersion::Original, online) });
    let got = got.map(|f| {
        let path = f.path.clone();
        let mut list = FILMS.lock().unwrap();
        list.retain(|f| f.id != id);
        if list.len() > 3 {
            list.remove(0);
        }
        list.push(Film { id: id.into(), stamp, ..f });
        path
    });
    COMING.0.lock().unwrap().retain(|c| c != id);
    COMING.1.notify_all();
    got
}

fn film(id: &str, version: PHVideoRequestOptionsVersion, online: bool) -> Result<Film, Miss> {
    let (tx, rx) = mpsc::channel();
    let done = RcBlock::new(move |v: *mut AnyObject, _: *mut AnyObject, info: *mut NSDictionary| {
        let url = || unsafe {
            let v = Retained::retain(v)?;
            let file: bool = msg_send![&*v, respondsToSelector: sel!(URL)]; // Only AVURLAsset has one
            let url: Option<Retained<NSURL>> = if file { msg_send![&*v, URL] } else { None };
            Some(Film { id: String::new(), stamp: 0, path: PathBuf::from(url?.path()?.to_string()), _asset: v })
        };
        let far = || unsafe {
            let yes: Option<Retained<NSNumber>> = msg_send![info.as_ref()?, objectForKey: PHImageResultIsInCloudKey];
            yes
        };
        let _ = tx.send(url().ok_or(if far().is_some_and(|y| y.boolValue()) { Miss::Far } else { Miss::Never }));
    });
    let all = unsafe { PHImageManager::defaultManager() };
    let ask: PHImageRequestID = autoreleasepool(|_| unsafe {
        let a = asset(id)?;
        let with = PHVideoRequestOptions::new();
        with.setVersion(version);
        with.setDeliveryMode(PHVideoRequestOptionsDeliveryMode::HighQualityFormat);
        with.setNetworkAccessAllowed(online);
        Some(msg_send![&*all, requestAVAssetForVideo: &*a, options: &*with, resultHandler: &*done])
    }).ok_or(Miss::Never)?;
    match rx.recv_timeout(Duration::from_secs(if online { 900 } else { 20 })) {
        Ok(Err(Miss::Far)) if online => Err(Miss::Never), // No connection
        Ok(f) => f,
        Err(_) => {
            unsafe { all.cancelImageRequest(ask) };
            Err(Miss::Never)
        }
    }
}

/// Moves photos to the library's Recently Deleted album. iOS asks the user each time this is called, so pass them all at once.
pub fn delete(ids: &[String]) -> Result<(), &'static str> {
    autoreleasepool(|_| {
        let all = assets(ids.iter().map(String::as_str));
        let go = RcBlock::new(move || unsafe { PHAssetChangeRequest::deleteAssets(ProtocolObject::from_ref(&*all)) });
        change(&go)
    })
}

fn change(go: &RcBlock<dyn Fn()>) -> Result<(), &'static str> {
    unsafe { PHPhotoLibrary::sharedPhotoLibrary().performChangesAndWait_error(RcBlock::as_ptr(go)) }.map_err(|e| if e.code() == PHPhotosError::UserCancelled.0 { "cancel" } else { "busy" })
}

/* ---------- Albums ---------- */

pub struct Album {
    pub id: String,
    pub name: String,
    /// The library's ids for the photos in it
    pub files: Vec<String>,
}

/// One album to make or change
pub struct Step {
    /// Nothing for a new one
    pub id: Option<String>,
    pub name: Option<String>,
    pub add: Vec<String>,
    pub drop: Vec<String>,
}

fn collections(ids: &[String]) -> Retained<PHFetchResult<PHAssetCollection>> {
    let ids: Vec<_> = ids.iter().map(|i| NSString::from_str(i)).collect();
    unsafe { PHAssetCollection::fetchAssetCollectionsWithLocalIdentifiers_options(&NSArray::from_retained_slice(&ids), None) }
}

/// The albums photos can be added to: the user's own and the ones other apps made
pub fn albums() -> Vec<Album> {
    let all = unsafe { PHAssetCollection::fetchAssetCollectionsWithType_subtype_options(PHAssetCollectionType::Album, PHAssetCollectionSubtype::AlbumRegular, None) };
    let one = |i| unsafe {
        let a = all.objectAtIndex(i);
        let name = a.localizedTitle()?.to_string();
        if name.trim().is_empty() || !a.canPerformEditOperation(PHCollectionEditOperation::AddContent) {
            return None;
        }
        let files = PHAsset::fetchAssetsInAssetCollection_options(&a, None);
        Some(Album { id: a.localIdentifier().to_string(), name, files: (0..files.count()).map(|n| files.objectAtIndex(n).localIdentifier().to_string()).collect() })
    };
    (0..unsafe { all.count() }).filter_map(|i| autoreleasepool(|_| one(i))).collect()
}

/// Makes and changes albums, all of them or none. Returns the id of each, or nothing for one that no longer exists.
pub fn arrange(steps: &[Step]) -> Result<Vec<Option<String>>, &'static str> {
    struct Do { at: Option<Retained<PHAssetCollection>>, name: Option<Retained<NSString>>, add: Retained<PHFetchResult<PHAsset>>, drop: Retained<PHFetchResult<PHAsset>> }
    autoreleasepool(|_| {
        let list: Vec<Option<Do>> = steps.iter().map(|s| {
            let at = s.id.as_ref().map(|id| unsafe { collections(std::slice::from_ref(id)).firstObject() });
            let ids = |l: &[String]| assets(l.iter().map(String::as_str));
            (at != Some(None)).then(|| Do { at: at.flatten(), name: s.name.as_deref().map(NSString::from_str), add: ids(&s.add), drop: ids(&s.drop) })
        }).collect();
        let out: Rc<RefCell<Vec<Option<String>>>> = Rc::default();
        let made = out.clone();
        let go = RcBlock::new(move || {
            let one = |d: &Do| unsafe {
                let (to, id) = match &d.at {
                    Some(a) => {
                        let to = PHAssetCollectionChangeRequest::changeRequestForAssetCollection(a)?;
                        if let Some(n) = &d.name {
                            to.setTitle(n);
                        }
                        (to, a.localIdentifier())
                    }
                    None => {
                        let to = PHAssetCollectionChangeRequest::creationRequestForAssetCollectionWithTitle(d.name.as_ref()?);
                        let id = to.placeholderForCreatedAssetCollection().localIdentifier();
                        (to, id)
                    }
                };
                if d.drop.count() > 0 {
                    to.removeAssets(ProtocolObject::from_ref(&*d.drop));
                }
                if d.add.count() > 0 {
                    to.addAssets(ProtocolObject::from_ref(&*d.add));
                }
                Some(id.to_string())
            };
            *made.borrow_mut() = list.iter().map(|d| d.as_ref().and_then(one)).collect();
        });
        change(&go)?;
        Ok(out.take())
    })
}

/// Deletes albums and leaves the photos in them. iOS asks the user each time this is called.
pub fn remove(ids: &[String]) -> Result<(), &'static str> {
    autoreleasepool(|_| {
        let all = collections(ids);
        if unsafe { all.count() } == 0 {
            return Ok(());
        }
        let go = RcBlock::new(move || unsafe { PHAssetCollectionChangeRequest::deleteAssetCollections(ProtocolObject::from_ref(&*all)) });
        change(&go)
    })
}

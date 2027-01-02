//! iPhone only: what a phone has instead of drives, a Trash and other apps' files

pub use crate::apple::{hidden, online_only, page, pages, rename_new};

use crate::apple::{local, still};
use crate::files::Fate;
use crate::pics::Miss;
use image::RgbImage;
use block2::{Block, RcBlock};
use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyObject, Bool, NSObject};
use objc2::{AllocAnyThread, DefinedClass, class, define_class, msg_send};
use objc2_core_foundation::CGRect;
use objc2_foundation::{NSArray, NSData, NSDictionary, NSFileManager, NSLocale, NSString, NSURL, NSURLBookmarkCreationOptions, NSURLBookmarkResolutionOptions};
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;

pub const NAME: &str = "iPhone";

pub fn enter() {}

pub fn thumb(path: &Path, size: u32) -> Result<RgbImage, Miss> {
    if local(path) { still(path, size).ok_or(Miss::Never) } else { Err(Miss::Never) }
}

/// Files in iCloud Drive go to Recently Deleted in the Files app. Folders kept on the phone itself have no such place, and then "nobin" is returned.
fn trash_one(path: &Path) -> Fate {
    const NO_TRASH: isize = 3328; // NSFeatureUnsupportedError
    let mut to: Option<Retained<NSURL>> = None;
    let from = NSURL::fileURLWithPath(&NSString::from_str(path.to_str().ok_or("busy")?));
    match NSFileManager::defaultManager().trashItemAtURL_resultingItemURL_error(&from, Some(&mut to)) {
        Ok(()) => Ok(to.and_then(|u| u.path()).map(|p| PathBuf::from(p.to_string()))),
        Err(e) if e.code() == NO_TRASH => Err("nobin"),
        Err(_) => Err("busy"),
    }
}

/// Runs on a thread of its own (see `files::aside`). Photos in the library don't come here: `files::delete_photos` deletes them all at once.
pub fn trash(paths: &[PathBuf], tell: &Sender<(usize, Fate)>, quit: &AtomicBool) {
    for (i, p) in paths.iter().enumerate() {
        if quit.load(Ordering::Relaxed) || tell.send((i, trash_one(p))).is_err() {
            break;
        }
    }
}

/// Where iCloud Drive and the folders of apps that sync with it are
const ICLOUD: &str = "/private/var/mobile/Library/Mobile Documents";

pub fn has_bin(p: &Path) -> bool {
    p.starts_with(ICLOUD)
}

pub fn apart(_: &Path) -> bool {
    false
}

pub fn drives() -> Vec<(PathBuf, String)> {
    Vec::new()
}

pub fn clouds() -> Vec<(&'static str, PathBuf)> {
    vec![("iCloud Drive", ICLOUD.into())]
}

pub fn synced() -> Vec<(&'static str, PathBuf)> {
    Vec::new()
}

pub fn fixed() -> Vec<PathBuf> {
    Vec::new()
}

/// Screenshots are in the photo library
pub fn screenshots() -> Option<PathBuf> {
    None
}

pub fn steam() -> Option<PathBuf> {
    None
}

/// An app can't show another app's files, so these always fail
pub fn open(_: &Path) -> bool {
    false
}

pub fn reveal(_: &Path) -> bool {
    false
}

pub fn has_notes() -> bool {
    false
}

pub fn notes_open() -> bool {
    false
}

pub fn apple_notes(_: &AtomicBool) -> Result<String, &'static str> {
    Err("off")
}

/// The page only sees the languages the app is translated into
pub fn languages() -> Vec<String> {
    NSLocale::preferredLanguages().iter().map(|l| l.to_string()).collect()
}

/* ---------- Folders in the Files app ---------- */

/// A folder the user picked: where it is, what it's called and the pass that opens it again next time
pub type Picked = (PathBuf, String, Vec<u8>);

define_class!(
    /// Hears which folder was picked
    #[unsafe(super(NSObject))]
    #[name = "KeepskipPicker"]
    #[ivars = Sender<Option<Picked>>]
    struct Picker;

    impl Picker {
        #[unsafe(method(documentPicker:didPickDocumentsAtURLs:))]
        fn picked(&self, _: &AnyObject, urls: &NSArray<NSURL>) {
            let _ = self.ivars().send(urls.firstObject().and_then(|u| enter_folder(&u)));
        }

        #[unsafe(method(documentPickerWasCancelled:))]
        fn cancelled(&self, _: &AnyObject) {
            let _ = self.ivars().send(None);
        }
    }
);

/// Shows the folder picker over a UIViewController. Call on the main thread. `tell` gets nothing if the user cancels.
pub fn pick(over: *mut c_void, tell: Sender<Option<Picked>>) {
    unsafe {
        let Some(over) = over.cast::<AnyObject>().as_ref() else { return };
        let kind: Option<Retained<AnyObject>> = msg_send![class!(UTType), typeWithIdentifier: &*NSString::from_str("public.folder")];
        let Some(kind) = kind else { return };
        let page: Allocated<AnyObject> = msg_send![class!(UIDocumentPickerViewController), alloc];
        let page: Retained<AnyObject> = msg_send![page, initForOpeningContentTypes: &*NSArray::from_retained_slice(&[kind])];
        let ear = Picker::alloc().set_ivars(tell);
        let ear: Retained<Picker> = msg_send![super(ear), init];
        let _: () = msg_send![&*page, setDelegate: &*ear];
        std::mem::forget(ear); // The picker doesn't hold on to it
        let _: () = msg_send![over, presentViewController: &*page, animated: true, completion: None::<&Block<dyn Fn()>>];
    }
}

/// Starts using a folder outside the app, and keeps using it until the app closes
fn enter_folder(url: &Retained<NSURL>) -> Option<Picked> {
    if !unsafe { url.startAccessingSecurityScopedResource() } {
        return None;
    }
    std::mem::forget(url.clone());
    let path = PathBuf::from(url.path()?.to_string());
    let _ = std::fs::read_dir(&path).map(|l| l.count()); // The first look at a folder in iCloud Drive can come back empty
    let pass = url.bookmarkDataWithOptions_includingResourceValuesForKeys_relativeToURL_error(NSURLBookmarkCreationOptions::MinimalBookmark, None, None).ok()?;
    let name = NSFileManager::defaultManager().displayNameAtPath(&*url.path()?).to_string();
    Some((path, name, pass.to_vec()))
}

/// Opens a folder picked earlier. It may be somewhere else by now, because an app's folder moves when that app is updated.
pub fn again(pass: &[u8]) -> Option<Picked> {
    let mut old = Bool::NO;
    let url = unsafe { NSURL::URLByResolvingBookmarkData_options_relativeToURL_bookmarkDataIsStale_error(&NSData::with_bytes(pass), NSURLBookmarkResolutionOptions::empty(), None, &mut old) }.ok()?;
    enter_folder(&url)
}

/// Opens this app's page in the Settings app, where the user can change what it's allowed to see. Call on the main thread.
pub fn permit() {
    unsafe {
        let app: *mut AnyObject = msg_send![class!(UIApplication), sharedApplication];
        let Some(url) = NSURL::URLWithString(&NSString::from_str("app-settings:")) else { return };
        if let Some(app) = app.as_ref() {
            let _: () = msg_send![app, openURL: &*url, options: &*NSDictionary::<NSString, AnyObject>::new(), completionHandler: None::<&Block<dyn Fn(Bool)>>];
        }
    }
}

/// Lets the page fill the whole screen and stay still when it's pulled. Call on the main thread with a WKWebView.
pub fn settle(web: *mut c_void) {
    const NEVER: isize = 2; // UIScrollViewContentInsetAdjustmentNever
    unsafe {
        let Some(web) = web.cast::<AnyObject>().as_ref() else { return };
        let roll: *mut AnyObject = msg_send![web, scrollView];
        let Some(roll) = roll.as_ref() else { return };
        let _: () = msg_send![roll, setBounces: false];
        let _: () = msg_send![roll, setScrollEnabled: false];
        let _: () = msg_send![roll, setContentInsetAdjustmentBehavior: NEVER];
    }
}

const VEIL: isize = 0x6b73; // Marks the view below

/// Puts the launch screen's picture over the page, so the screen doesn't go blank between the two. Call on the main thread with a UIViewController.
pub fn veil(page: *mut c_void) {
    unsafe {
        let Some(page) = page.cast::<AnyObject>().as_ref() else { return };
        let name = NSString::from_str("LaunchScreen");
        let all: Retained<AnyObject> = msg_send![class!(NSBundle), mainBundle];
        let there: Option<Retained<NSString>> = msg_send![&*all, pathForResource: &*name, ofType: &*NSString::from_str("storyboardc")];
        if there.is_none() {
            return; // Opening one that isn't there would close the app
        }
        let board: Retained<AnyObject> = msg_send![class!(UIStoryboard), storyboardWithName: &*name, bundle: &*all];
        let front: Option<Retained<AnyObject>> = msg_send![&*board, instantiateInitialViewController];
        let under: Option<Retained<AnyObject>> = msg_send![page, view];
        let (Some(front), Some(under)) = (front, under) else { return };
        let over: Retained<AnyObject> = msg_send![&*front, view];
        let size: CGRect = msg_send![&*under, bounds];
        let _: () = msg_send![&*over, setFrame: size];
        let _: () = msg_send![&*over, setAutoresizingMask: 18usize]; // Keeps to the width and height of the page
        let _: () = msg_send![&*over, setTag: VEIL];
        let _: () = msg_send![&*under, addSubview: &*over];
    }
}

/// Takes that picture away. Call on the main thread with a UIViewController.
pub fn unveil(page: *mut c_void) {
    unsafe {
        let Some(page) = page.cast::<AnyObject>().as_ref() else { return };
        let under: Option<Retained<AnyObject>> = msg_send![page, view];
        let over: Option<Retained<AnyObject>> = under.and_then(|v| msg_send![&*v, viewWithTag: VEIL]);
        let Some(over) = over else { return };
        let _: () = msg_send![&*over, setTag: 0isize];
        let same = over.clone();
        let fade = RcBlock::new(move || {
            let _: () = msg_send![&*same, setAlpha: 0f64];
        });
        let end = RcBlock::new(move |_: Bool| {
            let _: () = msg_send![&*over, removeFromSuperview];
        });
        let _: () = msg_send![class!(UIView), animateWithDuration: 0.18f64, animations: &*fade, completion: &*end];
    }
}

/// A light or firm tap felt in the hand. Does nothing on phones without the hardware or with System Haptics off. Call on the main thread.
pub fn buzz(firm: bool) {
    thread_local!(static TAPS: [Option<Retained<AnyObject>>; 2] = [0isize, 1].map(|style| unsafe { // UIImpactFeedbackStyle: light, medium
        let new: Allocated<AnyObject> = msg_send![class!(UIImpactFeedbackGenerator), alloc];
        msg_send![new, initWithStyle: style]
    }));
    TAPS.with(|t| {
        if let Some(tap) = &t[usize::from(firm)] {
            let _: () = unsafe { msg_send![&**tap, impactOccurred] };
            let _: () = unsafe { msg_send![&**tap, prepare] }; // So the next one comes without a delay
        }
    });
}

/// Keeps the clock at the top readable on the theme chosen in Settings. Call on the main thread with a UIViewController.
pub fn shade(page: *mut c_void, dark: Option<bool>) {
    let style: isize = dark.map_or(0, |d| if d { 2 } else { 1 }); // UIUserInterfaceStyle: whatever the phone uses, light, dark
    unsafe {
        if let Some(page) = page.cast::<AnyObject>().as_ref() {
            let _: () = msg_send![page, setOverrideUserInterfaceStyle: style];
        }
    }
}

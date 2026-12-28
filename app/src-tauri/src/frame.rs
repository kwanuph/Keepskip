//! The window on Windows. There's no title bar; the page draws the window buttons.
//! The page (base.js) reports drags and double-clicks. tao handles the shadow and resizing.
//! A small invisible window sits over the maximize button so Windows recognizes it and offers snap layouts.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering::Relaxed};
use tauri::WebviewWindow;
use tauri::ipc::Channel;
use windows::Win32::Foundation::*;
use windows::Win32::UI::Input::KeyboardAndMouse::{TME_LEAVE, TME_NONCLIENT, TRACKMOUSEEVENT, TrackMouseEvent};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;

/// Where to send events, and the maximize button measured from the right edge: [right margin, width, height]
static SPOT: Mutex<Option<(Channel<&'static str>, [f64; 3])>> = Mutex::new(None);
static OVER: AtomicIsize = AtomicIsize::new(0);
static INSIDE: AtomicBool = AtomicBool::new(false);
static HELD: AtomicBool = AtomicBool::new(false);
static BIG: AtomicBool = AtomicBool::new(false);

fn tell(what: &'static str) {
    if let Some((c, _)) = &*SPOT.lock().unwrap() {
        let _ = c.send(what);
    }
}

fn top(win: &WebviewWindow) -> Option<HWND> {
    win.hwnd().ok().map(|h| HWND(h.0 as _))
}

/// The page reports where it drew the maximize button, and we cover that spot
pub fn cover(win: &WebviewWindow, at: [f64; 3], to: Channel<&'static str>) {
    let Some(parent) = top(win) else { return };
    *SPOT.lock().unwrap() = Some((to, at));
    if OVER.load(Relaxed) == 0 {
        let class = WNDCLASSW { lpfnWndProc: Some(on), lpszClassName: w!("KeepskipMaximize"), ..Default::default() };
        unsafe {
            RegisterClassW(&class);
            let Ok(h) = CreateWindowExW(WS_EX_LAYERED, class.lpszClassName, w!(""), WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS, 0, 0, 0, 0, Some(parent), None, None, None) else { return };
            // A fully transparent window lets the mouse fall through
            let _ = SetLayeredWindowAttributes(h, COLORREF(0), 1, LWA_ALPHA);
            OVER.store(h.0 as isize, Relaxed);
        }
    }
    BIG.store(unsafe { IsZoomed(parent) }.as_bool(), Relaxed);
    place(win);
}

/// Moves the cover when the display scale changes
pub fn spot(win: &WebviewWindow, at: [f64; 3]) {
    if let Some(s) = SPOT.lock().unwrap().as_mut() {
        s.1 = at;
    }
    place(win);
}

/// Called whenever the window's size or scale changes
pub fn place(win: &WebviewWindow) {
    let Some(parent) = top(win) else { return };
    let over = HWND(OVER.load(Relaxed) as _);
    let Some([right, w, h]) = SPOT.lock().unwrap().as_ref().map(|s| s.1) else { return };
    if over.is_invalid() {
        return;
    }
    let k = win.scale_factor().unwrap_or(1.);
    let mut r = RECT::default();
    unsafe {
        if GetClientRect(parent, &mut r).is_ok() && r.right > 0 {
            let _ = SetWindowPos(over, Some(HWND_TOP), r.right - ((right + w) * k).round() as i32, 0, (w * k).round() as i32, (h * k).round() as i32, SWP_NOACTIVATE | SWP_NOOWNERZORDER);
        }
        let big = IsZoomed(parent).as_bool();
        if !IsIconic(parent).as_bool() && BIG.swap(big, Relaxed) != big {
            tell(if big { "big" } else { "small" });
        }
    }
}

pub fn is_big(win: &WebviewWindow) -> bool {
    top(win).is_some_and(|h| unsafe { IsZoomed(h) }.as_bool())
}

pub fn menu(win: &WebviewWindow) {
    if let Some(h) = top(win) {
        unsafe { popup(h) }
    }
}

/// The window menu shown on right-clicking the title bar. Windows picks the wording and order.
unsafe fn popup(win: HWND) {
    unsafe {
        let m = GetSystemMenu(win, false);
        let big = IsZoomed(win).as_bool();
        for (id, on) in [(SC_RESTORE, big), (SC_MOVE, !big), (SC_SIZE, !big), (SC_MAXIMIZE, !big)] {
            let _ = EnableMenuItem(m, id, MF_BYCOMMAND | if on { MF_ENABLED } else { MF_GRAYED });
        }
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        let act = TrackPopupMenu(m, TPM_RETURNCMD, p.x, p.y, None, win, None).0;
        if act != 0 {
            let _ = PostMessageW(Some(win), WM_SYSCOMMAND, WPARAM(act as usize), LPARAM(0));
        }
    }
}

unsafe extern "system" fn on(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_NCHITTEST => return LRESULT(HTMAXBUTTON as _),
            WM_NCMOUSEMOVE if !INSIDE.swap(true, Relaxed) => {
                tell("over");
                let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE | TME_NONCLIENT, hwndTrack: h, dwHoverTime: 0 };
                let _ = TrackMouseEvent(&mut t);
            }
            WM_NCMOUSELEAVE => {
                INSIDE.store(false, Relaxed);
                HELD.store(false, Relaxed);
                tell("out");
            }
            WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK => {
                HELD.store(true, Relaxed);
                tell("down");
                return LRESULT(0);
            }
            WM_NCLBUTTONUP => {
                if HELD.swap(false, Relaxed) {
                    tell("up");
                    if let Ok(p) = GetParent(h) {
                        let _ = PostMessageW(Some(p), WM_SYSCOMMAND, WPARAM(if IsZoomed(p).as_bool() { SC_RESTORE } else { SC_MAXIMIZE } as usize), LPARAM(0));
                    }
                }
                return LRESULT(0);
            }
            WM_NCRBUTTONUP => {
                if let Ok(p) = GetParent(h) {
                    popup(p);
                }
                return LRESULT(0);
            }
            _ => {}
        }
        DefWindowProcW(h, msg, wp, lp)
    }
}

//! Windows의 창. 제목 표시줄 없이 창 단추를 화면 안에 그린다.
//! 끌기와 두 번 누르기는 화면(base.js)이 알려 주고, 그림자와 크기 조절은 tao가 맡는다.
//! 최대화 단추 위에는 보이지 않는 작은 창을 둔다. 그래야 Windows가 최대화 단추로 알고 창 배치를 보여 준다.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering::Relaxed};
use tauri::WebviewWindow;
use tauri::ipc::Channel;
use windows::Win32::Foundation::*;
use windows::Win32::UI::Input::KeyboardAndMouse::{TME_LEAVE, TME_NONCLIENT, TRACKMOUSEEVENT, TrackMouseEvent};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;

/// 화면에 알릴 곳과, 창의 오른쪽 끝에서 잰 최대화 단추의 자리 [오른쪽 여백, 너비, 높이]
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

/// 화면이 최대화 단추를 그린 자리를 알려 주면 그 위에 덮는다
pub fn cover(win: &WebviewWindow, at: [f64; 3], to: Channel<&'static str>) {
    let Some(parent) = top(win) else { return };
    *SPOT.lock().unwrap() = Some((to, at));
    if OVER.load(Relaxed) == 0 {
        let class = WNDCLASSW { lpfnWndProc: Some(on), lpszClassName: w!("KeepskipMaximize"), ..Default::default() };
        unsafe {
            RegisterClassW(&class);
            let Ok(h) = CreateWindowExW(WS_EX_LAYERED, class.lpszClassName, w!(""), WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS, 0, 0, 0, 0, Some(parent), None, None, None) else { return };
            // 완전히 투명하면 마우스가 지나쳐 버린다
            let _ = SetLayeredWindowAttributes(h, COLORREF(0), 1, LWA_ALPHA);
            OVER.store(h.0 as isize, Relaxed);
        }
    }
    BIG.store(unsafe { IsZoomed(parent) }.as_bool(), Relaxed);
    place(win);
}

/// 창의 크기나 배율이 바뀔 때마다 부른다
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

/// 제목 표시줄을 오른쪽 단추로 눌렀을 때 나오는 창 메뉴. 말과 순서는 Windows가 정한다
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

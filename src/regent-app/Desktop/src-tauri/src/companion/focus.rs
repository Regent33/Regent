//! Typing to Regent anywhere (W1 step 3): Ctrl + Alt + Space lends the
//! overlay the keyboard while the owner types, and hands it straight back to
//! the app they were in once the question is sent or dropped. The only time
//! the overlay ever takes focus.

use crate::overlay::LABEL;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use tauri::{AppHandle, Manager};

/// The overlay is a text box right now: it takes clicks everywhere (read by
/// the hit tick) and has the keyboard.
pub static TYPING: AtomicBool = AtomicBool::new(false);
/// The window the keyboard goes back to.
static PREVIOUS: AtomicIsize = AtomicIsize::new(0);
/// The overlay, once it has had the keyboard.
static LENT: AtomicIsize = AtomicIsize::new(0);

fn overlay(app: &AppHandle) -> Option<isize> {
    let window = app.get_webview_window(LABEL)?;
    #[cfg(windows)]
    let hwnd = window.hwnd().ok().map(|h| h.0 as isize);
    // Only Windows lends the overlay the keyboard.
    #[cfg(not(windows))]
    let hwnd = {
        drop(window);
        None
    };
    hwnd
}

/// Lend the overlay the keyboard.
pub fn take(app: &AppHandle) {
    let Some(hwnd) = overlay(app) else { return };
    if TYPING.swap(true, Ordering::Relaxed) {
        return;
    }
    PREVIOUS.store(win::take(hwnd), Ordering::Relaxed);
    LENT.store(hwnd, Ordering::Relaxed);
}

/// Give the keyboard back to the app the owner was in. A no-op when not typing.
pub fn give_back(app: &AppHandle) {
    if !TYPING.load(Ordering::Relaxed) {
        return;
    }
    if let Some(hwnd) = overlay(app) {
        win::give_back(hwnd, PREVIOUS.swap(0, Ordering::Relaxed));
    }
    TYPING.store(false, Ordering::Relaxed);
}

/// Every tick: never leave the keyboard with the overlay. When the app in
/// front closes, Windows goes back to the window that had the keyboard before
/// it. After a typed question that is the overlay, WS_EX_NOACTIVATE or not, and
/// the owner's keys went nowhere (live, 2026-12-22).
pub fn tick() {
    let lent = LENT.load(Ordering::Relaxed);
    if lent != 0 && !TYPING.load(Ordering::Relaxed) {
        win::pass_on(lent);
    }
}

#[cfg(windows)]
mod win {
    use crate::overlay::win::CLICK_THROUGH;
    use std::ffi::c_void;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetForegroundWindow() -> isize;
        fn SetForegroundWindow(hwnd: isize) -> i32;
        fn BringWindowToTop(hwnd: isize) -> i32;
        fn GetWindowThreadProcessId(hwnd: isize, pid: *mut c_void) -> u32;
        fn AttachThreadInput(from: u32, to: u32, attach: i32) -> i32;
        fn GetWindowLongPtrW(hwnd: isize, index: i32) -> isize;
        fn SetWindowLongPtrW(hwnd: isize, index: i32, value: isize) -> isize;
        fn GetWindow(hwnd: isize, which: u32) -> isize;
        fn GetShellWindow() -> isize;
        fn IsWindowVisible(hwnd: isize) -> i32;
        fn IsWindowEnabled(hwnd: isize) -> i32;
        fn IsIconic(hwnd: isize) -> i32;
    }
    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmGetWindowAttribute(hwnd: isize, what: u32, out: *mut u32, size: u32) -> i32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThreadId() -> u32;
    }
    const GWL_EXSTYLE: i32 = -20;
    const WS_EX_NOACTIVATE: isize = 0x0800_0000;
    /// Never what the owner was working in: WS_EX_TOPMOST | TOOLWINDOW.
    const ASIDE: isize = 0x8 | 0x80 | WS_EX_NOACTIVATE;
    const QUIET: isize = WS_EX_NOACTIVATE | CLICK_THROUGH;

    /// Windows lets only the thread that owns the foreground hand it over,
    /// so this thread borrows that thread's input queue for the call.
    fn foreground(target: isize) {
        // SAFETY: plain Win32 calls on live window handles; the input queues
        // are detached again before returning.
        unsafe {
            let owner = GetWindowThreadProcessId(GetForegroundWindow(), std::ptr::null_mut());
            let me = GetCurrentThreadId();
            let attached = owner != 0 && owner != me && AttachThreadInput(me, owner, 1) != 0;
            BringWindowToTop(target);
            SetForegroundWindow(target);
            if attached {
                AttachThreadInput(me, owner, 0);
            }
        }
    }

    /// Returns the window that had the keyboard.
    pub(super) fn take(hwnd: isize) -> isize {
        // SAFETY: the overlay is a live window this process owns.
        let previous = unsafe { GetForegroundWindow() };
        unsafe {
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style & !QUIET);
        }
        foreground(hwnd);
        previous
    }

    pub(super) fn give_back(hwnd: isize, previous: isize) {
        // SAFETY: as in `take`.
        unsafe {
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | QUIET);
        }
        if previous != 0 {
            foreground(previous);
        }
    }

    /// The overlay is in front: bring forward the window under it instead, or
    /// the desktop when there is none.
    pub(super) fn pass_on(hwnd: isize) {
        const GW_HWNDNEXT: u32 = 2;
        const DWMWA_CLOAKED: u32 = 14;
        // SAFETY: plain questions about handles the OS returns; a stale one
        // yields 0, and the out-buffer is owned and of the stated size.
        unsafe {
            if GetForegroundWindow() != hwnd {
                return;
            }
            let open = |w: isize| {
                let mut cloaked = 0u32;
                IsWindowVisible(w) != 0
                    && IsWindowEnabled(w) != 0
                    && IsIconic(w) == 0
                    && GetWindowLongPtrW(w, GWL_EXSTYLE) & ASIDE == 0
                    && (DwmGetWindowAttribute(w, DWMWA_CLOAKED, &mut cloaked, 4) != 0
                        || cloaked == 0)
            };
            let next = |w: isize| Some(GetWindow(w, GW_HWNDNEXT)).filter(|w| *w != 0);
            let under = std::iter::successors(next(hwnd), |w| next(*w)).find(|w| open(*w));
            foreground(under.unwrap_or_else(|| GetShellWindow()));
        }
    }
}

#[cfg(not(windows))]
mod win {
    pub(super) fn take(_hwnd: isize) -> isize {
        0
    }

    pub(super) fn give_back(_hwnd: isize, _previous: isize) {}

    pub(super) fn pass_on(_hwnd: isize) {}
}

//! The main window's taskbar and title-bar icon, sharp at every display scale.
//! Tauri gives a window one icon image (the first in icons/icon.ico) for all
//! scales, so 125-300% displays stretched it. Native Windows apps instead load
//! their icon from the exe at the size each scale asks for; tauri-build embeds
//! icons/icon.ico, every size, as resource 32512. This does the same at start
//! and again whenever the window lands on a display with another scale.

use tauri::{WebviewWindow, Window, WindowEvent};

#[cfg_attr(not(windows), allow(dead_code))]
const MAIN: &str = "main";

/// Big (taskbar, Alt+Tab) and small (title bar) icon sizes in pixels for a
/// display scale: Windows' 32 and 16 px, times the scale.
#[cfg_attr(not(windows), allow(dead_code))]
fn sizes(scale: f64) -> (i32, i32) {
    let px = |base: f64| (base * scale).round() as i32;
    (px(32.0), px(16.0))
}

/// At start: the main window's icon for the display it opened on.
/// Windows only; elsewhere the OS draws the bundle's icons itself.
pub fn apply(window: &WebviewWindow) {
    #[cfg(windows)]
    if let (Ok(scale), Ok(hwnd)) = (window.scale_factor(), window.hwnd()) {
        win::set(hwnd.0 as isize, sizes(scale));
    }
    #[cfg(not(windows))]
    let _ = window;
}

/// Again after the main window moves to a display with another scale.
pub fn on_window_event(window: &Window, event: &WindowEvent) {
    #[cfg(windows)]
    if window.label() == MAIN {
        if let WindowEvent::ScaleFactorChanged { scale_factor, .. } = event {
            if let Ok(hwnd) = window.hwnd() {
                win::set(hwnd.0 as isize, sizes(*scale_factor));
            }
        }
    }
    #[cfg(not(windows))]
    let _ = (window, event);
}

#[cfg(windows)]
mod win {
    use std::sync::Mutex;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn LoadImageW(
            inst: isize,
            name: *const u16,
            kind: u32,
            cx: i32,
            cy: i32,
            flags: u32,
        ) -> isize;
        fn SendMessageW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize;
        fn DestroyIcon(icon: isize) -> i32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(name: *const u16) -> isize;
    }
    /// tauri-build: `res.set_icon_with_id(icon.ico, "32512")`.
    const APP_ICON: usize = 32512;
    const IMAGE_ICON: u32 = 1;
    const WM_SETICON: u32 = 0x0080;
    const ICON_SMALL: usize = 0;
    const ICON_BIG: usize = 1;

    /// Icons this module loaded, so a later scale change frees the ones it
    /// replaces. Tauri's own first icon is never freed here: tao owns it.
    static OURS: Mutex<Vec<isize>> = Mutex::new(Vec::new());

    /// Best effort: if the exe has no icon resource the window keeps Tauri's.
    pub fn set(hwnd: isize, (big, small): (i32, i32)) {
        // SAFETY: a null name asks for this process's own exe, loaded for its
        // whole life; the handle is borrowed and never freed.
        let exe = unsafe { GetModuleHandleW(std::ptr::null()) };
        for (slot, size) in [(ICON_BIG, big), (ICON_SMALL, small)] {
            // SAFETY: `exe` is this process's module. APP_ICON goes in as
            // MAKEINTRESOURCEW, an id below 0x10000 that Windows reads as a
            // number, never as a pointer. Failure returns 0, checked next.
            let icon =
                unsafe { LoadImageW(exe, APP_ICON as *const u16, IMAGE_ICON, size, size, 0) };
            if icon == 0 {
                continue;
            }
            // SAFETY: `hwnd` is the main window's handle from Tauri and `icon`
            // a valid icon just loaded. WM_SETICON reads no memory of ours; a
            // stale handle only makes the call return 0.
            let old = unsafe { SendMessageW(hwnd, WM_SETICON, slot, icon) };
            let mut ours = OURS.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(i) = ours.iter().position(|&h| h == old) {
                ours.swap_remove(i);
                // SAFETY: `old` was loaded here (it is in OURS) and WM_SETICON just
                // took it off the window; tao's own icon is never in OURS.
                unsafe { DestroyIcon(old) };
            }
            ours.push(icon);
        }
    }
}

#[cfg(test)]
#[path = "tests/window_icon.rs"]
mod tests;

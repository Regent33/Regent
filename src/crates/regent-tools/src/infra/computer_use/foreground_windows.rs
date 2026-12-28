//! The Win32 questions behind `foreground`.

use crate::infra::screen::capture::aware;
use std::ffi::c_void;
use std::path::PathBuf;
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowRect};

#[link(name = "user32")]
unsafe extern "system" {
    fn GetForegroundWindow() -> isize;
    fn GetWindowThreadProcessId(hwnd: isize, pid: *mut u32) -> u32;
    fn WindowFromPoint(point: Point) -> isize;
    fn GetAncestor(hwnd: isize, flags: u32) -> isize;
    fn GetWindow(hwnd: isize, which: u32) -> isize;
    fn IsWindowVisible(hwnd: isize) -> i32;
    fn GetWindowLongPtrW(hwnd: isize, index: i32) -> isize;
    fn GetClassNameW(hwnd: isize, buf: *mut u16, len: i32) -> i32;
    fn GetWindowTextW(hwnd: isize, buf: *mut u16, len: i32) -> i32;
}
#[link(name = "dwmapi")]
unsafe extern "system" {
    pub(crate) fn DwmGetWindowAttribute(hwnd: isize, what: u32, out: *mut c_void, size: u32)
    -> i32;
}
#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}
/// The top-level window an owned popup (a menu, a dropped list) belongs to.
const GA_ROOTOWNER: u32 = 3;
#[link(name = "kernel32")]
unsafe extern "system" {
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
    fn QueryFullProcessImageNameW(h: isize, flags: u32, buf: *mut u16, len: *mut u32) -> i32;
    fn CloseHandle(h: isize) -> i32;
}
const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;

pub(super) fn holds_point(x: i32, y: i32) -> Option<bool> {
    // SAFETY: plain Win32 queries on handles the OS just returned; a
    // stale handle yields 0, which reads as "no window".
    unsafe {
        let front = GetAncestor(GetForegroundWindow(), GA_ROOTOWNER);
        if front == 0 {
            return None;
        }
        let there = window_at(x, y);
        Some(there == front || is_taskbar(there))
    }
}

/// The Windows taskbar, on any monitor. It is on top of every app and never
/// the window in front, so a click on it lands where it was aimed.
fn is_taskbar(hwnd: isize) -> bool {
    let mut buf = [0u16; 64];
    // SAFETY: an owned buffer of the stated size; a stale handle yields 0.
    let len = unsafe { GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    let class = String::from_utf16_lossy(&buf[..len.max(0) as usize]);
    ["Shell_TrayWnd", "Shell_SecondaryTrayWnd"].contains(&class.as_str())
        && process_of(hwnd).is_some_and(|name| name.eq_ignore_ascii_case("explorer"))
}

pub(super) fn front() -> isize {
    // SAFETY: takes nothing and returns a handle or 0.
    unsafe { GetForegroundWindow() }
}

/// The top-level window at a point in physical pixels, as every position in
/// this crate is. Asked without `aware`, Windows takes it for a scaled one and
/// answers for another place.
pub(crate) fn window_at(x: i32, y: i32) -> isize {
    aware(|| {
        // SAFETY: as in `holds_point`.
        let top = unsafe { GetAncestor(WindowFromPoint(Point { x, y }), GA_ROOTOWNER) };
        if is_overlay(top) {
            beneath(top, x, y)
        } else {
            top
        }
    })
}

/// Regent's own overlay: it covers a whole monitor, and all of it takes the
/// mouse while the user's cursor rests on the pill.
fn is_overlay(hwnd: isize) -> bool {
    const GWL_EXSTYLE: i32 = -20;
    const WS_EX_NOACTIVATE: isize = 0x0800_0000;
    // SAFETY: a stale handle yields 0.
    let style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
    style & WS_EX_NOACTIVATE != 0 && process_of(hwnd).is_some_and(|name| super::is_regent(&name))
}

/// The first window under `hwnd` that shows at this point.
fn beneath(hwnd: isize, x: i32, y: i32) -> isize {
    const GW_HWNDNEXT: u32 = 2;
    const DWMWA_CLOAKED: u32 = 14;
    let shows = |w: isize| {
        let mut r = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let mut cloaked = 0u32;
        // SAFETY: owned out-buffers of the stated sizes; a stale handle
        // fails the calls and leaves them zero.
        unsafe {
            IsWindowVisible(w) != 0
                && GetWindowRect(w as *mut _, &mut r) != 0
                && (r.left..r.right).contains(&x)
                && (r.top..r.bottom).contains(&y)
                && (DwmGetWindowAttribute(w, DWMWA_CLOAKED, (&raw mut cloaked).cast(), 4) != 0
                    || cloaked == 0)
        }
    };
    // SAFETY: walks handles the OS returns, 0 at the end.
    let next = |w: isize| Some(unsafe { GetWindow(w, GW_HWNDNEXT) }).filter(|w| *w != 0);
    std::iter::successors(next(hwnd), |w| next(*w))
        .find(|w| shows(*w))
        .map_or(0, owner_of)
}

/// Every window with something to find in it: the one in front, the taskbars,
/// then the others, front to back.
pub(crate) fn app_windows() -> Vec<isize> {
    let front = front();
    let mut all = every(|w| unsafe { IsWindowVisible(w) != 0 });
    all.sort_by_key(|w| match *w {
        w if w == front => 0,
        w if is_taskbar(w) => 1,
        _ => 2,
    });
    all
}

/// What is open over `window` and belongs to it: a menu, a dropped list. Not
/// a dialog, which has a title bar and is one more place to look, nor the
/// window that a dialog in front belongs to: that lies behind it.
pub(crate) fn popups_of(window: isize) -> Vec<isize> {
    const GWL_STYLE: i32 = -16;
    const WS_CAPTION: isize = 0x00C0_0000;
    let owner = owner_of(window);
    // SAFETY: plain lookups; a stale handle yields 0.
    let shown = |w: isize| unsafe {
        IsWindowVisible(w) != 0 && GetWindowLongPtrW(w, GWL_STYLE) & WS_CAPTION != WS_CAPTION
    };
    let mut above = every(|w| w == window || owner_of(w) == owner && shown(w));
    above.truncate(above.iter().position(|w| *w == window).unwrap_or(0));
    above
}

/// The top-level windows that `keep` says yes to, front to back.
fn every(keep: impl Fn(isize) -> bool) -> Vec<isize> {
    unsafe extern "system" fn collect(window: HWND, data: isize) -> i32 {
        // SAFETY: `data` is the vector below, alive for the whole call.
        unsafe { &mut *(data as *mut Vec<isize>) }.push(window as isize);
        1
    }
    let mut all: Vec<isize> = Vec::new();
    // SAFETY: `collect` only pushes into `all`, which outlives the call.
    unsafe { EnumWindows(Some(collect), &raw mut all as isize) };
    all.retain(|w| keep(*w));
    all
}

/// The window a dialog or a menu belongs to; an ordinary window is its own.
pub(crate) fn owner_of(hwnd: isize) -> isize {
    // SAFETY: a stale handle yields 0.
    unsafe { GetAncestor(hwnd, GA_ROOTOWNER) }
}

pub(crate) fn title_of(hwnd: isize) -> String {
    let mut buf = [0u16; 512];
    // SAFETY: an owned buffer of the stated size; a stale handle yields 0.
    let len = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    String::from_utf16_lossy(&buf[..len.max(0) as usize])
}

pub(super) fn process_of(hwnd: isize) -> Option<String> {
    let name = program_of(hwnd)?
        .file_stem()?
        .to_string_lossy()
        .into_owned();
    Some(name)
}

/// The program file a window belongs to.
pub(crate) fn program_of(hwnd: isize) -> Option<PathBuf> {
    // SAFETY: plain Win32 calls with owned out-buffers; the process
    // handle is closed on every path that opened it.
    unsafe {
        let mut pid = 0u32;
        if hwnd == 0 || GetWindowThreadProcessId(hwnd, &mut pid) == 0 || pid == 0 {
            return None;
        }
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle == 0 {
            return None;
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(handle);
        if ok == 0 {
            return None;
        }
        Some(String::from_utf16_lossy(&buf[..len as usize]).into())
    }
}

#[cfg(test)]
#[path = "tests/foreground_windows.rs"]
mod tests;

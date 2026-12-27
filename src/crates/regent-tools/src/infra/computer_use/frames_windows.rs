//! Where windows and screens are, and moving a window. In what is seen of it:
//! Windows counts an invisible border along that a hand can take hold of.

use super::DwmGetWindowAttribute;
use crate::domain::placing;
use crate::domain::pointing::Rect;
use crate::infra::screen::capture::aware;
use windows_sys::Win32::Foundation::{HWND, LPARAM, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO,
};
use windows_sys::Win32::UI::WindowsAndMessaging as wm;

const DWMWA_EXTENDED_FRAME_BOUNDS: u32 = 9;

fn rect(r: RECT) -> Rect {
    Rect {
        x: r.left,
        y: r.top,
        width: r.right - r.left,
        height: r.bottom - r.top,
    }
}

/// All of the window, and what is seen of it. `None` once it is gone.
fn both(window: isize) -> Option<(Rect, Rect)> {
    let (mut whole, mut seen) = (RECT::default(), RECT::default());
    let size = size_of::<RECT>() as u32;
    // SAFETY: owned out-buffers of the stated size; a stale handle fails.
    unsafe {
        if wm::GetWindowRect(window as HWND, &mut whole) == 0 {
            return None;
        }
        let out = (&raw mut seen).cast();
        if DwmGetWindowAttribute(window, DWMWA_EXTENDED_FRAME_BOUNDS, out, size) != 0 {
            seen = whole;
        }
    }
    Some((rect(whole), rect(seen)))
}

/// What is seen of a window, in physical pixels.
pub(super) fn seen(window: isize) -> Option<Rect> {
    aware(|| both(window)).map(|(_, seen)| seen)
}

/// Where a drag from `at` has to start to take hold of the edge it means.
/// `None`: it means no edge, or this window can't be resized there.
pub(super) fn edge(window: isize, at: (i32, i32)) -> Option<(i32, i32)> {
    const LIMIT_MS: u32 = 200;
    aware(|| {
        let (x, y) = placing::edge(&both(window)?.1, at)?;
        let place = (y as u16 as isize) << 16 | x as u16 as isize;
        let (hang, mut part) = (wm::SMTO_ABORTIFHUNG, 0usize);
        // SAFETY: a question without a pointer; one that hangs isn't waited for.
        let window = window as HWND;
        let told = unsafe {
            wm::SendMessageTimeoutW(
                window,
                wm::WM_NCHITTEST,
                0,
                place,
                hang,
                LIMIT_MS,
                &mut part,
            )
        };
        let edges = wm::HTLEFT as usize..=wm::HTBOTTOMRIGHT as usize;
        (told != 0 && edges.contains(&part)).then_some((x, y))
    })
}

/// Whether it is as large as the screen or down in the taskbar, and so in no
/// place of its own.
pub(super) fn is_full_or_away(window: isize) -> bool {
    // SAFETY: plain lookups; a stale handle yields 0.
    unsafe { wm::IsZoomed(window as HWND) != 0 || wm::IsIconic(window as HWND) != 0 }
}

pub(super) fn restore(window: isize) {
    // SAFETY: posted to the window's own thread, never waited for.
    unsafe { wm::ShowWindowAsync(window as HWND, wm::SW_RESTORE) };
}

/// Moves a window so that `to` is what is seen of it. Its program does it, in
/// its own time.
pub(super) fn put(window: isize, to: Rect) -> Result<(), String> {
    let how = wm::SWP_NOZORDER | wm::SWP_NOACTIVATE | wm::SWP_ASYNCWINDOWPOS;
    let moved = aware(|| {
        let (whole, seen) = both(window)?;
        let (x, y) = (to.x - (seen.x - whole.x), to.y - (seen.y - whole.y));
        let width = to.width + whole.width - seen.width;
        let height = to.height + whole.height - seen.height;
        // SAFETY: a plain call; a stale handle fails it.
        let ok = unsafe {
            wm::SetWindowPos(
                window as HWND,
                std::ptr::null_mut(),
                x,
                y,
                width,
                height,
                how,
            )
        };
        (ok != 0).then_some(())
    });
    moved.ok_or_else(|| {
        "Windows does not let Regent move this window: its program may run as administrator".into()
    })
}

/// SAFETY: EnumDisplayMonitors calls this with the `data` it was given, a live
/// `&mut Vec<HMONITOR>` for the length of the call.
unsafe extern "system" fn collect(monitor: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> i32 {
    unsafe { &mut *(data as *mut Vec<HMONITOR>) }.push(monitor);
    1
}

pub(super) fn monitors() -> Vec<HMONITOR> {
    let mut found: Vec<HMONITOR> = Vec::new();
    // SAFETY: `collect` only pushes into `found`, which outlives the call.
    unsafe {
        let data = &raw mut found as LPARAM;
        EnumDisplayMonitors(std::ptr::null_mut(), std::ptr::null(), Some(collect), data);
    }
    found
}

/// What the taskbar leaves of each screen, left to right.
pub(super) fn screens() -> Vec<Rect> {
    let mut found: Vec<Rect> = aware(|| {
        let work = |monitor: HMONITOR| {
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            // SAFETY: an owned out-buffer that says its own size.
            let ok = unsafe { GetMonitorInfoW(monitor, &mut info) };
            (ok != 0).then(|| rect(info.rcWork))
        };
        monitors().into_iter().filter_map(work).collect()
    });
    found.sort_by_key(|s| (s.x, s.y));
    found
}

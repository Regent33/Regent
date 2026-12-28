//! A small greyscale picture of the window in front, for telling whether an
//! action's result is still changing. Raw bytes, no JPEG round trip: it is
//! taken ten times a second while an action settles.
//!
//! The window in front, not its whole monitor: the monitor also holds
//! everything else that animates (a playing video, a streaming terminal, the
//! Claude Code spinner during the live sync test), which kept every action at
//! the 2 s settle cap (measured 2026-11-03: 20 of 20 trials).

use super::win::{aware, bounds_of, cursor, grab, monitors};
use super::{Frame, to_frame};
use crate::domain::pointing::Rect;

#[repr(C)]
#[derive(Default)]
struct WinRect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn GetForegroundWindow() -> isize;
    fn GetWindowRect(hwnd: isize, rect: *mut WinRect) -> i32;
    fn IsIconic(hwnd: isize) -> i32;
}

pub(super) fn luma(max_width: u32) -> Result<Frame, String> {
    aware(|| {
        let places = monitors()?
            .into_iter()
            .zip(1..)
            .map(|(handle, index)| bounds_of(index, handle))
            .collect::<Result<Vec<Rect>, String>>()?;
        let holds = |b: &&Rect, (x, y): (i32, i32)| {
            x >= b.x && x < b.x + b.width && y >= b.y && y < b.y + b.height
        };
        // The cursor's monitor, as `capture_monitors` marks it; else primary.
        let monitor = *cursor()
            .and_then(|at| places.iter().find(|b| holds(b, at)))
            .or_else(|| places.iter().find(|b| b.x == 0 && b.y == 0))
            .unwrap_or(&places[0]);
        let here = foreground()
            .and_then(|w| clip(w, &places))
            .unwrap_or(monitor);
        let size = (here.width as u32, here.height as u32);
        to_frame(grab(here, false)?, size, max_width)
    })
}

/// The middle of the window in front, in physical pixels.
pub(super) fn front_centre() -> Option<(i32, i32)> {
    aware(|| foreground().map(|w| (w.x + w.width / 2, w.y + w.height / 2)))
}

/// The part of the window in front that is on the monitor at `place`, when its
/// middle is on it (the caller is DPI aware).
pub(in crate::infra::screen) fn front_on(place: Rect) -> Option<Rect> {
    foreground().and_then(|w| clip(w, &[place]))
}

/// The window in front, in physical pixels (the caller is DPI aware), or
/// `None` when there is none or it is minimised.
fn foreground() -> Option<Rect> {
    // SAFETY: plain Win32 queries on a handle the OS just returned; a stale
    // handle makes GetWindowRect fail, which is checked.
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd == 0 || IsIconic(hwnd) != 0 {
            return None;
        }
        let mut r = WinRect::default();
        (GetWindowRect(hwnd, &raw mut r) != 0).then(|| Rect {
            x: r.left,
            y: r.top,
            width: r.right - r.left,
            height: r.bottom - r.top,
        })
    }
}

/// `window` cut to the monitor holding its centre, so nothing off-screen is
/// grabbed; `None` when that leaves nothing worth comparing.
fn clip(window: Rect, places: &[Rect]) -> Option<Rect> {
    let centre = (window.x + window.width / 2, window.y + window.height / 2);
    let m = places.iter().find(|b| {
        centre.0 >= b.x && centre.0 < b.x + b.width && centre.1 >= b.y && centre.1 < b.y + b.height
    })?;
    let (x0, y0) = (window.x.max(m.x), window.y.max(m.y));
    let x1 = (window.x + window.width).min(m.x + m.width);
    let y1 = (window.y + window.height).min(m.y + m.height);
    (x1 - x0 >= 16 && y1 - y0 >= 16).then_some(Rect {
        x: x0,
        y: y0,
        width: x1 - x0,
        height: y1 - y0,
    })
}

#[cfg(test)]
#[path = "tests/capture_luma.rs"]
mod tests;

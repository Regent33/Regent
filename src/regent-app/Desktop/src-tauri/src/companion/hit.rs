//! The overlay ignores the mouse, so nothing on it could be clicked: not even
//! a close button. While the page has one up, the hold worker's tick lets the
//! overlay take clicks only while the cursor is over it (Hermes's HUD does the
//! same) and goes back to click-through the moment it leaves. The overlay
//! still never takes focus (WS_EX_NOACTIVATE).

use crate::overlay::{covering, win, Monitor};
use serde::Deserialize;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// A clickable area in the overlay page's CSS pixels.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

static BUTTON: Mutex<Option<Rect>> = Mutex::new(None);

/// Is the cursor (physical screen pixels) over `r` on the overlay covering `m`?
pub fn over(cursor: (i32, i32), m: Monitor, r: Rect) -> bool {
    let (x, y) = m.logical(cursor);
    (r.x..=r.x + r.width).contains(&x) && (r.y..=r.y + r.height).contains(&y)
}

/// The page's close button moved, appeared (`Some`) or went (`None`).
pub fn set_rect(rect: Option<Rect>) {
    if let Ok(mut button) = BUTTON.lock() {
        *button = rect;
    }
}

/// As long as Regent's own click or drag takes, flight included.
const HAND: Duration = Duration::from_millis(700);
static HAND_UNTIL: Mutex<Option<Instant>> = Mutex::new(None);

/// Regent is about to click. Taking clicks is all of the overlay or none of
/// it, so while the user's cursor rested on the pill, or they had its box
/// open, Regent's click anywhere on that monitor would hit Regent's overlay.
pub fn let_through() {
    if let Ok(mut until) = HAND_UNTIL.lock() {
        *until = Some(Instant::now() + HAND);
    }
    win::take_clicks(false);
}

/// Every tick: take clicks only while the cursor is over the button. Also
/// puts click-through back if anything else ever took it away.
pub fn tick() {
    let button = BUTTON.lock().ok().and_then(|b| *b);
    // A box being typed in takes clicks anywhere on the overlay.
    let typing = super::focus::TYPING.load(std::sync::atomic::Ordering::Relaxed);
    let user = typing
        || match (covering(), button) {
            (Some(m), Some(r)) => cursor().is_some_and(|c| over(c, m, r)),
            _ => false,
        };
    let until = HAND_UNTIL.lock().ok().and_then(|t| *t);
    win::take_clicks(user && until.is_none_or(|t| Instant::now() > t));
}

#[cfg(windows)]
fn cursor() -> Option<(i32, i32)> {
    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetCursorPos(p: *mut Point) -> i32;
    }
    let mut p = Point { x: 0, y: 0 };
    // SAFETY: writes one POINT; physical pixels (the App is per-monitor aware).
    (unsafe { GetCursorPos(&mut p) } != 0).then_some((p.x, p.y))
}

#[cfg(not(windows))]
fn cursor() -> Option<(i32, i32)> {
    None
}

#[cfg(test)]
#[path = "tests/hit.rs"]
mod tests;

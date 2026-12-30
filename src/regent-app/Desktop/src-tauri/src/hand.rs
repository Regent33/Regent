//! Regent's own cursor: when Regent clicks, drags, scrolls or types in another
//! app, the overlay page draws it doing so and the user's mouse stays where it
//! is. The deacon posts one message an action to a hidden window here
//! (regent-tools' computer_use/hand.rs) and waits for the cursor to fly there.

use crate::overlay::{self, LABEL};
use crate::pointer::{place, PointerState};
use serde::Serialize;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager};

const WM_APP: u32 = 0x8000;
/// The first is `WM_APP + 1`; the deacon's numbers.
/// The last only shows where something is.
const ACTS: [&str; 8] = [
    "click", "double", "right", "scroll", "drag", "type", "key", "point",
];
/// How long the deacon waits for the cursor to get there, by its speed setting
/// (normal, slow, fast): sixteen message numbers further each.
const FLIGHTS: [u64; 3] = [180, 600, 90];

#[derive(Debug, PartialEq)]
struct Act {
    name: &'static str,
    /// Physical pixels; none for the keyboard.
    at: Option<(i32, i32)>,
    /// A drag's end, or a scroll's direction.
    to: (i32, i32),
    fly_ms: u64,
}

/// What the page draws, in the overlay's logical pixels.
#[derive(Clone, Serialize)]
struct Shown {
    act: &'static str,
    at: Option<(f64, f64)>,
    to: (f64, f64),
    from: (f64, f64),
    moved: bool,
    sent_ms: u64,
    fly_ms: u64,
}

/// A posted message as an action; anything else is not ours.
fn read(message: u32, at: usize, to: isize) -> Option<Act> {
    let code = message.checked_sub(WM_APP)? as usize;
    let name = ACTS.get((code % 16).checked_sub(1)?)?;
    let fly_ms = *FLIGHTS.get(code / 16)?;
    let point = |word: i64| ((word >> 32) as i32, word as i32);
    let at = point(at as i64);
    Some(Act {
        name,
        at: (at.0 != i32::MIN).then_some(at),
        to: point(to as i64),
        fly_ms,
    })
}

fn show(app: &AppHandle, act: &Act) -> Result<(), String> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let mut shown = Shown {
        act: act.name,
        at: None,
        to: (act.to.0.into(), act.to.1.into()),
        from: (0.0, 0.0),
        moved: false,
        sent_ms: now.map_or(0, |t| t.as_millis() as u64),
        fly_ms: act.fly_ms,
    };
    let window = overlay::window(app)?;
    if let Some(at) = act.at {
        // Regent's click must never land on Regent's own pill.
        crate::companion::let_through();
        let monitors = overlay::monitors(app);
        let placed = place(at, None, &monitors).ok_or("that point is on no monitor")?;
        let monitor = monitors[placed.monitor];
        shown.moved = overlay::covering() != Some(monitor);
        (shown.at, shown.from) = (Some(placed.to), placed.from);
        if act.name == "drag" {
            shown.to = monitor.logical(act.to);
        }
        // It stops pointing, and with it the watch that hides the overlay when
        // another window comes forward: this click may be what brings it.
        *app.state::<PointerState>().0.lock().unwrap() = None;
        overlay::cover(&window, monitor)?;
    }
    window
        .emit_to(LABEL, "hand", &shown)
        .map_err(|e| e.to_string())
}

/// Listens for the App's life. A message-only window: nothing to see, and only
/// programs of this user can post to it, which draws a cursor and no more.
#[cfg(windows)]
pub fn start(app: AppHandle) {
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};
    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }
    #[repr(C)]
    struct Msg {
        hwnd: *mut c_void,
        message: u32,
        wparam: usize,
        lparam: isize,
        time: u32,
        pt: Point,
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn CreateWindowExW(
            ex_style: u32,
            class: *const u16,
            title: *const u16,
            style: u32,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
            parent: isize,
            menu: isize,
            instance: isize,
            param: *const u8,
        ) -> isize;
        fn GetMessageW(msg: *mut Msg, hwnd: *mut c_void, min: u32, max: u32) -> i32;
        fn DispatchMessageW(msg: *const Msg) -> isize;
    }
    const HWND_MESSAGE: isize = -3;
    std::thread::spawn(move || {
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let (class, title) = (wide("Static"), wide("RegentHand"));
        // SAFETY: live, terminated strings and a built-in class; the window
        // belongs to this thread, which reads its messages below.
        let window = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                title.as_ptr(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                0,
                0,
                null(),
            )
        };
        if window == 0 {
            eprintln!("[hand] Regent's cursor will not show: no window for it");
            return;
        }
        // SAFETY: plain integers, all valid as zero; GetMessageW fills it.
        let mut msg: Msg = unsafe { std::mem::zeroed() };
        // SAFETY: a live window of this thread; 0 is WM_QUIT and -1 an error.
        while unsafe { GetMessageW(&mut msg, null_mut(), 0, 0) } > 0 {
            match read(msg.message, msg.wparam, msg.lparam) {
                Some(act) => {
                    if let Err(e) = show(&app, &act) {
                        eprintln!("[hand] {} not shown: {e}", act.name);
                    }
                }
                // SAFETY: the message just read.
                None => _ = unsafe { DispatchMessageW(&msg) },
            }
        }
    });
}

#[cfg(not(windows))]
pub fn start(_app: AppHandle) {}

#[cfg(test)]
#[path = "tests/hand.rs"]
mod tests;

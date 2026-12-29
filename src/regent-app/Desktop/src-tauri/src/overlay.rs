//! The overlay: one transparent, click-through, always-on-top window that
//! never takes focus and is kept out of Regent's own screen captures (a
//! screen recording shows it; see `capture_guard`). It loads the
//! `/pointer` page, which draws Butler Point's arrow and Regent anywhere's
//! pill. Built at startup (hidden) so the page is already listening, and
//! allowed the mic like the App's own window: it can never answer a prompt.

use crate::companion::Cue;
use serde::Serialize;
use std::sync::Mutex;
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

pub const LABEL: &str = "pointer";

/// The monitor the overlay was last spread over.
static COVERING: Mutex<Option<Monitor>> = Mutex::new(None);

/// One monitor in physical pixels, with its scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Monitor {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale: f64,
}

impl Monitor {
    /// A physical point in the page's pixels when the overlay covers this.
    pub fn logical(&self, (x, y): (i32, i32)) -> (f64, f64) {
        (
            f64::from(x - self.x) / self.scale,
            f64::from(y - self.y) / self.scale,
        )
    }
}

pub fn monitors(app: &AppHandle) -> Vec<Monitor> {
    app.available_monitors()
        .unwrap_or_default()
        .iter()
        .map(|m| Monitor {
            x: m.position().x,
            y: m.position().y,
            width: m.size().width,
            height: m.size().height,
            scale: m.scale_factor(),
        })
        .collect()
}

/// The overlay window, built on first use. Never call this from a
/// synchronous command: building a window on the main thread deadlocks.
pub fn window(app: &AppHandle) -> Result<WebviewWindow, String> {
    if let Some(window) = app.get_webview_window(LABEL) {
        return Ok(window);
    }
    let mut builder = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("pointer".into()));
    // WebView2 will not make a second webview whose browser arguments differ
    // from the main window's in the same profile, and it fails silently: Tauri
    // knew a "pointer" window that Windows never created. Copy main's.
    let main_args = app.config().app.windows.iter().find(|w| w.label == "main");
    if let Some(args) = main_args.and_then(|w| w.additional_browser_args.as_deref()) {
        builder = builder.additional_browser_args(args);
    }
    let window = builder
        .title("Regent pointer")
        .transparent(true)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .resizable(false)
        .shadow(false)
        .visible(false)
        .build()
        .map_err(|e| e.to_string())?;
    crate::media_permissions::allow_own_media(&window);
    // Screen-sized already: the first thing drawn does not wait for a resize.
    if let Some(m) = monitors(app).first() {
        let _ = spread(&window, *m);
    }
    Ok(window)
}

fn spread(window: &WebviewWindow, m: Monitor) -> tauri::Result<()> {
    window.set_position(PhysicalPosition::new(m.x, m.y))?;
    window.set_size(PhysicalSize::new(m.width, m.height))
}

/// Spread the overlay over `m` and show it without taking focus.
pub fn cover(window: &WebviewWindow, m: Monitor) -> Result<(), String> {
    spread(window, m)
        .and_then(|()| window.set_ignore_cursor_events(true))
        .map_err(|e| e.to_string())?;
    win::show_quietly(window);
    if let Ok(mut covering) = COVERING.lock() {
        *covering = Some(m);
    }
    Ok(())
}

/// Where the overlay is: its page's pixel (0, 0) is this monitor's corner.
pub fn covering() -> Option<Monitor> {
    COVERING.lock().ok().and_then(|m| *m)
}

#[derive(Clone, Serialize)]
struct CompanionCue {
    cue: Cue,
    /// The cursor, in the overlay's logical pixels, when listening starts.
    x: f64,
    y: f64,
}

/// Regent anywhere: on "listen", cover the monitor the cursor is on so the
/// pill can sit beside it; every cue then goes to the overlay page.
pub fn companion_cue(app: &AppHandle, cue: Cue) {
    let Ok(window) = window(app) else { return };
    let mut at = (0.0, 0.0);
    if matches!(cue, Cue::Listen | Cue::Type | Cue::Wake) {
        let monitors = monitors(app);
        let cursor = app.cursor_position().ok().map(|p| (p.x as i32, p.y as i32));
        if let Some(placed) = cursor.and_then(|c| crate::pointer::place(c, None, &monitors)) {
            at = placed.to;
            if cover(&window, monitors[placed.monitor]).is_err() {
                return;
            }
        }
    }
    let _ = window.emit_to(
        LABEL,
        "companion",
        CompanionCue {
            cue,
            x: at.0,
            y: at.1,
        },
    );
}

#[cfg(windows)]
pub mod win {
    use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

    #[link(name = "user32")]
    unsafe extern "system" {
        fn SetWindowDisplayAffinity(hwnd: isize, affinity: u32) -> i32;
        fn GetWindowLongPtrW(hwnd: isize, index: i32) -> isize;
        fn SetWindowLongPtrW(hwnd: isize, index: i32, value: isize) -> isize;
        fn SetWindowPos(hwnd: isize, after: isize, x: i32, y: i32, w: i32, h: i32, f: u32) -> i32;
        fn GetForegroundWindow() -> isize;
    }
    const WDA_NONE: u32 = 0;
    const WDA_EXCLUDEFROMCAPTURE: u32 = 0x11;
    const GWL_EXSTYLE: i32 = -20;
    const WS_EX_NOACTIVATE: isize = 0x0800_0000;
    /// What the toolkit's own click-through sets: WS_EX_TRANSPARENT | LAYERED.
    pub const CLICK_THROUGH: isize = 0x20 | 0x0008_0000;
    const HWND_TOPMOST: isize = -1;
    /// SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE | SWP_SHOWWINDOW.
    const RAISE: u32 = 0x1 | 0x2 | 0x10 | 0x40;

    /// The overlay, once shown: the close button's click-through switch.
    static OVERLAY: AtomicIsize = AtomicIsize::new(0);
    /// Regent is capturing the screen: keep the overlay out of it (see
    /// `capture_guard`). Otherwise a screen recording shows it.
    static HIDDEN: AtomicBool = AtomicBool::new(false);

    fn affinity(hwnd: isize) {
        let wda = if HIDDEN.load(Ordering::Relaxed) {
            WDA_EXCLUDEFROMCAPTURE
        } else {
            WDA_NONE
        };
        // SAFETY: a live top-level window this process owns.
        unsafe { SetWindowDisplayAffinity(hwnd, wda) };
    }

    /// Out of Regent's own screenshots (`true`) or in everyone's again.
    pub fn hide_from_capture(hide: bool) {
        HIDDEN.store(hide, Ordering::Relaxed);
        let hwnd = OVERLAY.load(Ordering::Relaxed);
        if hwnd != 0 {
            affinity(hwnd);
        }
    }

    /// Out of Regent's screenshots while it takes one, never activated,
    /// click-through, and on top of every window, the app you called Regent
    /// from included. A style bit alone does not keep it there: live,
    /// 2026-10-18, it sat under Brave.
    pub fn show_quietly(window: &tauri::WebviewWindow) {
        let Ok(hwnd) = window.hwnd() else { return };
        let hwnd = hwnd.0 as isize;
        OVERLAY.store(hwnd, Ordering::Relaxed);
        affinity(hwnd);
        // SAFETY: a live top-level window this process owns.
        unsafe {
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | WS_EX_NOACTIVATE | CLICK_THROUGH);
            SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, RAISE);
        }
    }

    /// The overlay takes clicks (`true`) or lets them through. Straight on the
    /// window: the toolkit's switch never saw `show_quietly` show it.
    pub fn take_clicks(take: bool) {
        let hwnd = OVERLAY.load(Ordering::Relaxed);
        if hwnd == 0 {
            return;
        }
        // SAFETY: the overlay lives as long as the App.
        unsafe {
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let next = if take {
                style & !CLICK_THROUGH
            } else {
                style | CLICK_THROUGH
            };
            if next != style {
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next);
            }
        }
    }

    pub fn foreground() -> Option<isize> {
        // SAFETY: no arguments; returns 0 when no window has focus.
        let hwnd = unsafe { GetForegroundWindow() };
        (hwnd != 0).then_some(hwnd)
    }
}

#[cfg(not(windows))]
pub mod win {
    pub fn show_quietly(window: &tauri::WebviewWindow) {
        let _ = window.show();
    }

    pub fn take_clicks(_take: bool) {}

    pub fn hide_from_capture(_hide: bool) {}

    pub fn foreground() -> Option<isize> {
        None
    }
}

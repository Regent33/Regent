//! Butler Point's pointer: where the arrow flies, on which monitor, and
//! handing the shot to the overlay (see `overlay`), whose `/pointer` page
//! flies it.

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

pub(crate) use crate::overlay::Monitor;
use crate::overlay::{self, win, LABEL};
/// Where the arrow starts when the cursor is on another monitor: just beside
/// the target, so it still visibly flies in (logical pixels).
const FLY_IN: (f64, f64) = (-140.0, 90.0);
/// Lines of a passage underlined at most (`point_at` sends no more).
const MAX_LINES: usize = 8;
/// Watch the foreground window for the arrow's whole life: up to the
/// overlay's 60 s cap for notes (NOTE_DWELL.maxMs in
/// features/pointer/domain/flight.ts).
const WATCH_EVERY: Duration = Duration::from_millis(250);
const WATCH_POLLS: u32 = 248;

/// Where the arrow goes on a monitor, in that monitor's logical pixels.
#[derive(Debug, PartialEq)]
pub struct Placed {
    pub monitor: usize,
    pub to: (f64, f64),
    pub from: (f64, f64),
}

/// What the page animates.
#[derive(Clone, Debug, Serialize)]
pub struct Shot {
    pub seq: u64,
    pub x: f64,
    pub y: f64,
    pub from_x: f64,
    pub from_y: f64,
    pub label: String,
    /// The thing's size (0 when unknown): what a mark is drawn round.
    pub w: f64,
    pub h: f64,
    /// "arrow", or a mark: "circle", "box", "underline", or "trace" along `line`.
    pub mark: String,
    /// A line or an edge's two ends, logical pixels like `x`/`y`.
    pub line: Option<[f64; 4]>,
    /// Text over several lines: `[left, top, width, height]` of each.
    pub lines: Vec<[f64; 4]>,
    /// What to write beside it; empty for none.
    pub note: String,
    /// The answer's first: the last answer's notes go.
    pub first: bool,
    /// "slow" or "fast", the owner's setting; empty for normal.
    pub speed: String,
}

/// What `point_at` says about the thing's shape (physical pixels) and what to
/// write beside it, all optional.
#[derive(Debug, Default, Deserialize)]
pub struct Shape {
    pub w: Option<i32>,
    pub h: Option<i32>,
    pub mark: Option<String>,
    pub line: Option<[i32; 4]>,
    pub lines: Option<Vec<[i32; 4]>>,
    pub note: Option<String>,
    pub first: Option<bool>,
    pub speed: Option<String>,
}

/// The latest shot, for a page that loads after it was sent.
#[derive(Default)]
pub struct PointerState(pub(crate) Mutex<Option<Shot>>);

static SEQ: AtomicU64 = AtomicU64::new(1);

/// The monitor holding `point` (physical pixels) and the flight in its
/// logical pixels: from the cursor when it is on that monitor, else from
/// just beside the target.
#[must_use]
pub fn place(
    point: (i32, i32),
    cursor: Option<(i32, i32)>,
    monitors: &[Monitor],
) -> Option<Placed> {
    let holds = |m: &Monitor, (x, y): (i32, i32)| {
        x >= m.x && y >= m.y && x < m.x + m.width as i32 && y < m.y + m.height as i32
    };
    let monitor = monitors.iter().position(|m| holds(m, point))?;
    let m = monitors[monitor];
    let to = m.logical(point);
    let (w, h) = (f64::from(m.width) / m.scale, f64::from(m.height) / m.scale);
    let from = match cursor.filter(|c| holds(&m, *c)) {
        Some(c) => m.logical(c),
        None => (
            (to.0 + FLY_IN.0).clamp(0.0, w - 1.0),
            (to.1 + FLY_IN.1).clamp(0.0, h - 1.0),
        ),
    };
    Some(Placed { monitor, to, from })
}

/// Flies the pointer to `x`,`y` (physical pixels on the virtual desktop).
/// `async` on purpose: a synchronous command runs on the main thread, and
/// building a window there deadlocks the whole App on Windows (wry#583; it
/// froze the App the first time Butler pointed).
#[tauri::command]
pub async fn show_pointer(
    app: AppHandle,
    x: i32,
    y: i32,
    label: String,
    shape: Option<Shape>,
) -> Result<(), String> {
    let shape = shape.unwrap_or_default();
    let monitors = overlay::monitors(&app);
    let cursor = app.cursor_position().ok().map(|p| (p.x as i32, p.y as i32));
    let placed = place((x, y), cursor, &monitors).ok_or("that point is on no monitor")?;
    let m = monitors[placed.monitor];
    let shot = Shot {
        seq: SEQ.fetch_add(1, Ordering::Relaxed),
        x: placed.to.0,
        y: placed.to.1,
        from_x: placed.from.0,
        from_y: placed.from.1,
        label: label.chars().take(40).collect(),
        w: size(shape.w, m.scale),
        h: size(shape.h, m.scale),
        line: shape.line.map(|[x1, y1, x2, y2]| {
            let ((ax, ay), (bx, by)) = (m.logical((x1, y1)), m.logical((x2, y2)));
            [ax, ay, bx, by]
        }),
        lines: shape
            .lines
            .unwrap_or_default()
            .into_iter()
            .take(MAX_LINES)
            .map(|[x, y, w, h]| {
                let (left, top) = m.logical((x, y));
                [left, top, size(Some(w), m.scale), size(Some(h), m.scale)]
            })
            .collect(),
        // Only the marks the page draws (a trace needs its line); else the arrow.
        mark: shape
            .mark
            .filter(|k| {
                ["circle", "box", "underline"].contains(&k.as_str())
                    || (k == "trace" && shape.line.is_some())
            })
            .unwrap_or_else(|| "arrow".to_owned()),
        note: shape.note.unwrap_or_default().chars().take(60).collect(),
        first: shape.first.unwrap_or(true),
        speed: shape.speed.unwrap_or_default(),
    };
    *app.state::<PointerState>().0.lock().unwrap() = Some(shot.clone());
    let window = overlay::window(&app)?;
    overlay::cover(&window, m)?;
    window
        .emit_to(LABEL, "pointer", &shot)
        .map_err(|e| e.to_string())?;
    hide_when_focus_moves(app, shot.seq);
    Ok(())
}

/// A physical size in logical pixels, 0 when unknown or absurd.
fn size(v: Option<i32>, scale: f64) -> f64 {
    f64::from(v.unwrap_or(0).clamp(0, 20_000)) / scale
}

/// The target's window can move or close while the arrow points at it, and
/// the owner clicking through to it means they found it. Either way the
/// foreground window changes; the arrow goes with it.
fn hide_when_focus_moves(app: AppHandle, seq: u64) {
    let Some(start) = win::foreground() else {
        return;
    };
    tauri::async_runtime::spawn(async move {
        for _ in 0..WATCH_POLLS {
            tokio::time::sleep(WATCH_EVERY).await;
            let latest = app
                .state::<PointerState>()
                .0
                .lock()
                .unwrap()
                .as_ref()
                .map(|s| s.seq);
            if latest != Some(seq) {
                return; // a newer shot watches for itself
            }
            if win::foreground() != Some(start) {
                if let Some(window) = app.get_webview_window(LABEL) {
                    let _ = window.hide();
                }
                return;
            }
        }
    });
}

/// The latest shot, for the page's first load.
#[tauri::command]
pub fn pointer_pending(state: tauri::State<'_, PointerState>) -> Option<Shot> {
    state.0.lock().unwrap().clone()
}

#[cfg(test)]
#[path = "tests/pointer.rs"]
mod tests;

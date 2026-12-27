//! The open windows: listing them, finding the one a name means, and closing,
//! minimising or maximising one. Never Regent's own, nor one the owner hides.

use super::{foreground, frames, native, open_os};
use crate::domain::hidden::Window;
use crate::domain::instant::is_browser;
use crate::domain::placing::Place;
use crate::domain::pointing::Rect;
pub(super) use crate::domain::windows::{For, Found};
use crate::domain::windows::{wanted as choose, windows_called};
use crate::infra::screen::hidden;
use serde_json::{Value, json};
use std::time::Duration;
use tokio::time::Instant;

/// A window that asks nothing is gone well within this.
const CLOSES: Duration = Duration::from_millis(1200);
const EVERY: Duration = Duration::from_millis(20);

/// The windows of apps, front to back.
fn open() -> Result<Vec<Window>, String> {
    // Tool windows and those that never take focus are not an app's own.
    let own = open_os::windows();
    let mut open = hidden::shown()?;
    open.retain(|w| own.contains(&w.id));
    Ok(open)
}

/// What the model reads: the ids it can act on, front to back.
pub(super) fn list() -> Result<String, String> {
    let rows: Vec<Value> = open()?
        .iter()
        .map(|w| json!({"window_id": w.id, "process": w.program, "title": w.title}))
        .collect();
    Ok(json!(rows).to_string())
}

/// Whether a window of the app called `name` is the one in front.
pub(super) fn is_in_front(name: &str) -> bool {
    let front = foreground::owner(native::front());
    open().is_ok_and(|open| windows_called(&open, name).iter().any(|w| w.id == front))
}

/// The window called `name`, else the one in front.
pub(super) fn wanted(name: Option<&str>, what: For) -> Result<Found, String> {
    choose(&open()?, foreground::owner(native::front()), name, what)
}

/// Whether `window` is one to close or change: open, and not Regent's own, the
/// desktop, or one the owner hides.
fn listed(open: &[Window], window: i64) -> Result<(), String> {
    match open.iter().any(|w| w.id as i64 == window) {
        true => Ok(()),
        false => Err("window_id is not an open app window; call list_windows again".into()),
    }
}

/// Waits until `done`, for `limit` at most; whether it was.
pub(super) async fn until(limit: Duration, mut done: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + limit;
    while !done() {
        if Instant::now() >= end {
            return false;
        }
        tokio::time::sleep(EVERY).await;
    }
    true
}

/// Closes a window the way its own X does, and makes sure of it. A program
/// that asks something first (unsaved work) keeps its window, and that is
/// said: which answer it gets is not Regent's to guess. Only a browser's
/// question whether to close all its tabs is answered.
pub(super) async fn close(window: i64) -> Result<String, String> {
    listed(&open()?, window)?;
    let title = open_os::ask_to_close(window as isize)?;
    let gone = || !open_os::is_shown(window as isize);
    if until(Duration::from_millis(300), gone).await {
        return Ok(format!("closed window: {title}"));
    }
    // An editor may have a "Close all" of its own, for something else.
    let app = foreground::process(window as isize).unwrap_or_default();
    if is_browser(&app.to_lowercase()) {
        super::tabs::close_them_all(window as isize).await;
    }
    if until(CLOSES, gone).await {
        return Ok(format!("closed window: {title}"));
    }
    Err(
        "the window did not close: it may be asking about unsaved work. Look at it, and let \
         the user answer that."
            .into(),
    )
}

/// Makes a window small (to the taskbar) or as large as the screen.
pub(super) async fn resize(window: i64, large: bool) -> Result<String, String> {
    listed(&open()?, window)?;
    open_os::resize(window as isize, large)?;
    let done = || open_os::is_sized(window as isize, large);
    match until(CLOSES, done).await {
        true if large => Ok("maximized".into()),
        true => Ok("minimized".into()),
        false => Err("the window did not change its size".into()),
    }
}

/// Puts a window somewhere else or makes it another size, and makes sure of
/// it. The first line is for the user.
pub(super) async fn place(window: i64, to: Place) -> Result<String, String> {
    const GONE: &str = "the window is gone";
    listed(&open()?, window)?;
    let window = window as isize;
    if frames::is_full_or_away(window) {
        frames::restore(window);
        until(CLOSES, || !frames::is_full_or_away(window)).await;
    }
    let was = frames::seen(window).ok_or(GONE)?;
    let wanted = to.rect(was, &frames::screens())?;
    // On a screen with another scale a window changes its size as it arrives,
    // so it may take a second time.
    for _ in 0..3 {
        frames::put(window, wanted)?;
        let there = || frames::seen(window).is_some_and(|now| near(now, wanted));
        if until(Duration::from_millis(400), there).await {
            break;
        }
    }
    let now = frames::seen(window).ok_or(GONE)?;
    let Rect {
        x,
        y,
        width,
        height,
    } = now;
    let numbers = format!("window {window} is {width}x{height} at ({x}, {y})");
    match near(now, wanted) {
        true => Ok(format!("{}\n{numbers}", to.told())),
        false if near(now, was) => {
            Err("the window stayed where it was; it may not allow it".into())
        }
        false => Ok(format!(
            "It moved, but this window has a size of its own.\n{numbers}"
        )),
    }
}

/// The same place, but for the rounding on a scaled screen.
fn near(a: Rect, b: Rect) -> bool {
    let same = |a: i32, b: i32| a.abs_diff(b) <= 3;
    same(a.x, b.x) && same(a.y, b.y) && same(a.width, b.width) && same(a.height, b.height)
}

#[cfg(test)]
#[path = "tests/windows.rs"]
mod tests;

//! The apps the owner keeps from Regent are left alone as well as unseen: no
//! window of theirs is listed, brought forward, clicked or typed into. Asked
//! by each backend right before it acts, as what is in front can change.

use super::{Action, foreground, native};
use crate::domain::strokes::pixel;
use crate::infra::screen::hidden;

const ALONE: &str = "the owner hides this app from Regent (Settings, Safety); leave it alone, and \
                     tell them if the task needs it";

/// Why `action` must not run: it would see or touch a hidden app.
pub(super) fn refusal(action: &Action) -> Option<String> {
    if !hidden::any() {
        return None;
    }
    // Pictures Regent makes itself have the app blacked out; a backend's own
    // would show it.
    if matches!(action, Action::Screenshot) {
        return Some(
            "no picture: the owner hides some apps from Regent, and this one would show them"
                .to_owned(),
        );
    }
    let kept = match hidden::windows() {
        Ok(kept) => kept,
        Err(why) => return Some(why),
    };
    let front = native::front();
    touches(action, &kept, front, foreground::window_at).then(|| ALONE.to_owned())
}

/// Whether `action` goes to a window in `kept`: one it names, the one in
/// `front` for a key, or what is `at` the point it is made.
fn touches(action: &Action, kept: &[isize], front: isize, at: fn(i32, i32) -> isize) -> bool {
    let there = |(x, y): (i32, i32)| kept.contains(&at(x, y));
    match action {
        Action::Screenshot | Action::ListWindows | Action::Open { .. } | Action::Level { .. } => {
            false
        }
        Action::FocusWindow { window_id }
        | Action::CloseWindow { window_id }
        | Action::Resize { window_id, .. }
        | Action::Place { window_id, .. }
        | Action::ListTabs { window_id }
        | Action::SelectTab { window_id, .. }
        | Action::CloseTab { window_id, .. } => kept.contains(&(*window_id as isize)),
        Action::Click { x, y, .. } | Action::Show { x, y } => there((*x, *y)),
        Action::Scroll { at: Some(at), .. } => there(*at),
        Action::Drag { from, to, .. } => there(*from) || there(*to),
        Action::Trace { lines, .. } => lines.iter().flatten().any(|at| there(pixel(*at))),
        Action::Scroll { at: None, .. }
        | Action::Set { .. }
        | Action::Type { .. }
        | Action::Key { .. } => kept.contains(&front),
    }
}

/// Whether a hidden app is in front (or that can't be told).
pub(super) fn in_front() -> bool {
    hidden::windows().map_or(true, |kept| kept.contains(&native::front()))
}

#[cfg(test)]
#[path = "tests/kept.rs"]
mod tests;

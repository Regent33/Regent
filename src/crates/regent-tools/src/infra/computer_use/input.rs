//! Mouse and keyboard for the native-Windows backend, sent from this process.
//! Each click used to start a PowerShell first: 0.5 to 1.1 seconds, against
//! well under a millisecond here.
//!
//! There is one mouse, and it is the user's. It is borrowed for the click and
//! put back in the same breath; what shows is Regent's own cursor (`hand`).

use super::contract::Action;
use super::plan::{Event, TYPE_CHUNK, plan, track};
use super::watch::Watch;
use super::{foreground, frames, hand, kept, native};
use crate::domain::strokes::pixel;
use crate::infra::screen::capture::cursor_position;
use std::time::Duration;

/// After letting go of a drag, before the mouse goes back: a drop asks where
/// the cursor is a moment after the button comes up.
const DROP_SETTLE: Duration = Duration::from_millis(60);
/// A hold as long as this is watched over (`watch`); a shorter one ends before
/// the watch has even begun.
const WATCHED_MS: u32 = 500;
/// How long a drag of the user's own is waited for.
const HAND_FREE: Duration = Duration::from_secs(3);

/// Whatever is pressed right now, and where the user's mouse was. Let go and
/// put back on the way out, however this ends: a stopped turn drops the future
/// between two batches, and a Windows key or a mouse button left down would be
/// the user's problem.
struct Held {
    down: Vec<Event>,
    home: Option<Event>,
}

impl Held {
    fn send(&mut self, batch: &[Event]) -> Result<(), String> {
        for event in batch {
            track(&mut self.down, *event);
        }
        // Clicks and scrolls end with the way home; a drag goes on.
        if batch.last() == self.home.as_ref() {
            self.home = None;
        }
        native::send(batch)
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        let mut last: Vec<Event> = self.down.drain(..).rev().collect();
        last.extend(self.home.take());
        let _ = native::send(&last);
    }
}

/// The window input will land in, or why it must not be sent. The user
/// outranks the agent: never Regent's own window, and with a pinned target
/// (the last `focus_window`) only that window's process. Switching apps
/// changes the process; the app's own dialog does not, and `list_windows`
/// cannot address a dialog to focus it again.
pub(super) fn target(action: &Action, pinned: Option<i64>) -> Result<isize, String> {
    if let Some(refused) = foreground::refusal(action, foreground::process_name().as_deref()) {
        return Err(refused);
    }
    if let Some(refused) = kept::refusal(action) {
        return Err(refused);
    }
    let front = native::front();
    if let Some(pinned) = pinned {
        let pid = native::pid(pinned as isize);
        if pid == 0 || pid != native::pid(front) {
            return Err(
                "the target window is not in the foreground (the user switched away); \
                        call focus_window again, or wait for them"
                    .into(),
            );
        }
    }
    Ok(front)
}

/// Waits while the user is dragging something of their own.
async fn hand_free() -> Result<(), String> {
    let wait = async {
        while native::mouse_held() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    tokio::time::timeout(HAND_FREE, wait).await.map_err(|_| {
        "the user is holding a mouse button down; wait for them to finish, then try again".into()
    })
}

fn hold_ms(action: &Action) -> u32 {
    match action {
        Action::Key { hold_ms, .. } => *hold_ms,
        Action::Click { kind, .. } => kind.hold_ms,
        _ => 0,
    }
}

/// For an action that goes on for a while in one window: what was done of it
/// once the lots before number `lot` went out.
fn follows_the_front(action: &Action, lot: usize) -> Option<String> {
    match action {
        Action::Type { text, .. } => Some(format!(
            "typing stopped after {} of {} characters",
            lot * TYPE_CHUNK,
            text.chars().count()
        )),
        Action::Trace { .. } => Some("the drag stopped partway".to_owned()),
        Action::Key { combo, hold_ms } if *hold_ms > 0 => {
            Some(format!("{combo} was let go before its time"))
        }
        _ => None,
    }
}

/// Do `action` in the window in front; the note says what was done.
pub(super) async fn run(action: &Action, pinned: Option<i64>) -> Result<String, String> {
    let mut front = target(action, pinned)?;
    let middle = native::middle(front);
    let mouse = matches!(
        action,
        Action::Click { .. } | Action::Scroll { .. } | Action::Drag { .. } | Action::Trace { .. }
    );
    // Where one begins in another window, that window comes forward and gets
    // the rest of them.
    if let Action::Trace { lines, .. } = action
        && let Some((x, y)) = lines
            .iter()
            .filter_map(|line| line.first().copied().map(pixel))
            .find(|(x, y)| foreground::holds_point(*x, *y) == Some(false))
    {
        return Err(format!(
            "nothing was done: a stroke begins at ({x}, {y}), outside the window in front"
        ));
    }
    loop {
        if mouse {
            hand_free().await?;
        }
        let flight = hand::show(action, middle);
        if flight.is_zero() {
            break;
        }
        tokio::time::sleep(flight).await;
        front = target(action, pinned)?;
        // They may have picked something up while the cursor flew.
        if !(mouse && native::mouse_held()) {
            break;
        }
    }
    #[cfg(windows)]
    if let Action::Type { text, html } = action
        && super::paste::instead(text, html.as_deref(), front).await?
    {
        return Ok(format!("typed {} characters", text.chars().count()));
    }
    // Hovering is staying there.
    let stays = matches!(action, Action::Click { kind, .. } if kind.times == 0);
    let home = (mouse && !stays).then(cursor_position).flatten();
    let mut action = action.clone();
    // A window is resized by an edge that is hardly to be seen.
    if let Action::Drag { from, .. } = &mut action
        && let Some(edge) = frames::edge(front, *from)
    {
        *from = edge;
    }
    let action = &action;
    let plan = plan(action, middle, home)?;
    // Before `held`, so it is dropped after it: nothing is down any more then.
    let _watch = (hold_ms(action) >= WATCHED_MS).then(|| {
        let down = plan.batches.first().into_iter().flatten();
        Watch::over(&down.filter_map(|e| e.release()).collect::<Vec<_>>())
    });
    let mut held = Held {
        down: Vec::new(),
        home: home.map(|(x, y)| Event::Move { x, y }),
    };
    for (i, batch) in plan.batches.iter().enumerate() {
        if i > 0 {
            tokio::time::sleep(plan.gap).await;
            // Not a shortcut or a single drag: those may bring one forward.
            if let Some(what) = follows_the_front(action, i)
                && native::front() != front
            {
                return Err(format!(
                    "{what}: another window took the foreground (the user has the keyboard); do \
                     not retry until they say so"
                ));
            }
        }
        held.send(batch)?;
    }
    if matches!(action, Action::Drag { .. } | Action::Trace { .. }) {
        tokio::time::sleep(DROP_SETTLE).await;
    }
    drop(held);
    Ok(match action {
        Action::Type {
            text,
            html: Some(_),
        } => format!(
            "typed {} characters, without the formatting: this box doesn't take it",
            text.chars().count()
        ),
        Action::Type { text, .. } => format!("typed {} characters", text.chars().count()),
        done => format!("done: {}", done.label()),
    })
}

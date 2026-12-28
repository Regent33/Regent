//! Asking the user first. Either about every action, as Auto mode decides, or
//! only about what cannot be undone (`tools.ask_before_final`).

use super::aim::Aim;
use super::contract::Button;
use super::{Action, ClickKind, ComputerUseTool, foreground, keys};
use crate::domain::entities::ToolContext;
use crate::domain::irreversible::{self as undo, Final, Place};
use crate::domain::strokes::pixel;
use regent_kernel::tool_error_json;

impl ComputerUseTool {
    /// What `action` does for good, as far as can be told before it runs. A
    /// target that must first be found is looked at again once it is.
    pub(super) async fn for_good(&self, action: &Action, aim: Option<&Aim>) -> Option<Final> {
        let front = self.front.as_ref();
        match action {
            Action::Click { kind, .. } if opens_or_shows(kind) => None,
            Action::Click { x, y, .. } => match aim {
                Some(aim) => {
                    let name = aim.name.as_deref();
                    name.and_then(|name| undo::pressed(name, None))
                        .or_else(|| undo::described(&aim.target))
                }
                None => pressed_at(front, *x, *y).await,
            },
            Action::Drag { to: (x, y), .. } => match aim.and_then(|aim| aim.to.as_deref()) {
                Some(bin) => undo::dropped_on(bin),
                None => undo::dropped_on(&front.thing_at(*x, *y).await?.name),
            },
            Action::Trace { lines, .. } => {
                let (x, y) = pixel(*lines.last()?.last()?);
                undo::dropped_on(&front.thing_at(x, y).await?.name)
            }
            Action::Key { combo, .. } if keys::moves(combo) => None,
            Action::Key { combo, .. } => {
                let place = self.place().await;
                // Plain keys held together: each does what it does alone.
                let mut each = keys::plain(combo).into_iter();
                undo::keyed(combo, &place).or_else(|| each.find_map(|k| undo::keyed(k, &place)))
            }
            Action::Set { target, .. } => undo::pressed(target, None),
            Action::Type { text, .. } => undo::typed(text, &self.place().await),
            Action::CloseWindow { window_id } => undo::closed(&front.title(*window_id as isize)),
            // The current tab names the window.
            Action::CloseTab { window_id, target } if target.is_empty() => {
                undo::closed(&front.title(*window_id as isize))
            }
            Action::CloseTab { target, .. } => undo::closed(target),
            _ => None,
        }
    }

    async fn place(&self) -> Place {
        Place {
            app: self.front.process().unwrap_or_default(),
            title: self.front.title(self.front.window()),
            focus: self.front.focus().await,
        }
    }

    /// Asks about `action`; `Some` is the result to give when the answer is
    /// no. `what` is what it does for good, when that is why it is asked.
    pub(super) async fn refused(
        &self,
        action: &Action,
        label: &str,
        what: Option<Final>,
        ctx: &ToolContext,
    ) -> Option<String> {
        let before = self.front.window();
        let decision = match what {
            Some(what) => {
                // The words typed are the password itself: not on a card.
                let card = match what {
                    Final::Password => "type a password".to_owned(),
                    _ => format!("{label} ({})", what.why()),
                };
                let why = what.why();
                if minor(what, ctx.outside().source()) {
                    let approval = &ctx.approval;
                    approval.request_final("computer_use", &card, why).await
                } else {
                    ctx.ask_final_of("computer_use", &card, label, why).await
                }
            }
            None => {
                ctx.approval
                    .request("computer_use", label, "desktop control")
                    .await
            }
        };
        if decision.denied() {
            return Some(tool_error_json(match decision.feedback() {
                Some(feedback) => format!("computer_use denied: {feedback}"),
                None => "computer_use denied by approval policy".to_owned(),
            }));
        }
        // Answering in one of Regent's windows put that window in front.
        if foreground::lands_on_focus(action) {
            self.back_to(before).await;
        }
        None
    }

    /// Brings `window` to the front again. If it has gone, the next look, or
    /// the check before the next action, says so.
    pub(super) async fn back_to(&self, window: isize) {
        if self.front.window() != window {
            let back = Action::FocusWindow {
                window_id: window as i64,
            };
            let _ = self.backend.act(&back).await;
        }
    }
}

/// Whether Auto mode may still answer for it: what a person would do over
/// again, when only the shared screen was looked at. On a call the screen is
/// always from outside, and a card for every message sent would be too many.
/// A page, a document or a mail that was read is another matter, and so is
/// money, anything deleted and any password.
fn minor(what: Final, from: Option<&str>) -> bool {
    matches!(what, Final::Send | Final::Unsaved) && from.is_none_or(|from| from == "the screen")
}

/// A click that presses nothing: it opens the menu, or only goes there.
pub(super) fn opens_or_shows(kind: &ClickKind) -> bool {
    kind.times == 0 || kind.button == Button::Right
}

/// What a click at `(x, y)` does for good, by the name of what is there.
pub(super) async fn pressed_at(front: &dyn foreground::Front, x: i32, y: i32) -> Option<Final> {
    let thing = front.thing_at(x, y).await.filter(|thing| thing.pressed)?;
    undo::pressed(&thing.name, front.focus().await.as_ref())
}

#[cfg(test)]
#[path = "tests/confirm.rs"]
mod tests;

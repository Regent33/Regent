//! Did it really happen? A few words done without a model, and a last action
//! whose answer the model has already given, are checked by this computer: the
//! picture of the window before and after, or what Windows says. No model.

use super::contract::Action;
use super::settle::same;
use super::{ComputerUseTool, native, open, windows};
use crate::domain::entities::ToolContext;
use crate::domain::steps::Steps;
use crate::infra::screen::capture::Frame;
use serde_json::{Value, json};
use std::time::Duration;
use tokio::time::Instant;

/// The first change shows within this, or there was none to see.
const SHOWS: Duration = Duration::from_millis(400);
const EVERY: Duration = Duration::from_millis(30);
/// A box that asks something opens a moment after the click.
const DIALOG: Duration = Duration::from_millis(250);

/// How it was before.
pub(super) enum Before {
    Picture(Frame),
    Clipboard(u32),
    /// The action says itself whether it worked.
    Nothing,
}

/// Whether these are a few words the user said, understood without a model:
/// nothing is guessed then, and what can't be told goes to the model.
pub(super) fn sure(args: &Value) -> bool {
    args["sure"].as_bool() == Some(true)
}

/// The answer the model gives with its last action.
fn answer(args: &Value) -> Option<&str> {
    args["say"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

impl ComputerUseTool {
    /// Why the words alone don't settle where `action` goes.
    pub(super) async fn not_sure(&self, action: &Action) -> Option<String> {
        if !matches!(action, Action::Type { .. }) {
            return None;
        }
        let focus = self.front.focus().await;
        let writes = focus.is_some_and(|f| f.text && !f.password);
        (!writes).then(|| "no text box has the keyboard, so nothing was typed".into())
    }

    /// Taken right before `action`, when it is to be checked after.
    pub(super) async fn before(
        &self,
        action: &Action,
        args: &Value,
        ctx: &ToolContext,
    ) -> Option<Before> {
        let last = !ctx.steps().is_some_and(Steps::more_follow);
        let says = answer(args).is_some() && last && args["question"].is_null();
        if !(sure(args) || says) || !action.is_mutating() {
            return None;
        }
        Some(match action {
            Action::Key { combo, .. } if ["ctrl+c", "ctrl+x"].contains(&combo.as_str()) => {
                Before::Clipboard(native::clipboard_changes())
            }
            // Its light or its sound is somewhere else than in this window.
            Action::Key { combo, .. } if super::keys::everywhere(combo) => Before::Nothing,
            Action::Click { kind, .. } if kind.times == 0 => Before::Nothing,
            Action::Click { .. }
            | Action::Scroll { .. }
            | Action::Drag { .. }
            | Action::Trace { .. }
            | Action::Type { .. }
            | Action::Key { .. } => {
                let _hidden = self.eyes.hide_popups().await;
                Before::Picture(self.eyes.frame().await.ok()?)
            }
            _ => Before::Nothing,
        })
    }

    /// Adds to `result` what came of `action`. For the user's own words: what
    /// to tell them when nothing did. For the model's answer: that it stands
    /// (`done`), and then nothing more is looked at. Whether it stands.
    pub(super) async fn proved(
        &self,
        action: &Action,
        before: Before,
        window: isize,
        result: &mut Value,
        args: &Value,
    ) -> bool {
        let note = result["note"].as_str().unwrap_or_default();
        let (happened, nothing) = match before {
            Before::Nothing => (
                !note.contains(open::NOT_YET),
                "It started, but no window opened yet.",
            ),
            Before::Clipboard(was) => {
                let copied = windows::until(SHOWS, || native::clipboard_changes() != was).await;
                (copied, "Nothing was copied: nothing is selected.")
            }
            Before::Picture(was) => (self.changed(&was).await, unchanged(action)),
        };
        if sure(args) {
            // These tell themselves what came of it.
            let tells = matches!(action, Action::Level { .. } | Action::Place { .. });
            if tells && let Some(told) = note.lines().next().map(str::to_owned) {
                result["said"] = json!(told);
            } else if !happened {
                result["said"] = json!(nothing);
            } else if result["box_reads"].is_string() {
                result["said"] = json!("I typed it, but it doesn't read right. Please check it.");
            }
            return true;
        }
        let asks = match action {
            Action::Key { combo, .. } => !super::keys::moves(combo),
            _ => matches!(action, Action::Click { .. }),
        };
        if happened && asks {
            // The answer was written before anything asked a question.
            tokio::time::sleep(DIALOG).await;
        }
        // Words that aren't there are not done, whatever else has changed.
        let reads = result["box_reads"].is_null();
        let stands = happened && reads && (self.front.window() == window || !stays(action));
        if stands {
            result["done"] = json!(true);
        }
        stands
    }

    async fn changed(&self, was: &Frame) -> bool {
        // Else Regent's own cursor, just come to press it, is the change.
        let _hidden = self.eyes.hide_popups().await;
        let end = Instant::now() + SHOWS;
        while Instant::now() < end {
            match self.eyes.frame().await {
                Ok(now) if !same(was, &now) => return true,
                // `Err`: perhaps the click closed the window, and the next
                // one is not in front yet.
                Ok(_) | Err(_) => tokio::time::sleep(EVERY).await,
            }
        }
        false
    }
}

/// Whether `action` leaves the same window in front, unless something came up.
fn stays(action: &Action) -> bool {
    super::foreground::lands_on_focus(action)
}

fn unchanged(action: &Action) -> &'static str {
    match action {
        Action::Scroll { .. } => "Nothing moved: this may be the end of it.",
        Action::Type { .. } => "I typed it, but nothing on the screen changed.",
        Action::Click { .. } => "I clicked it, but nothing on the screen changed.",
        _ => "I pressed it, but nothing on the screen changed.",
    }
}

#[cfg(test)]
#[path = "tests/proof.rs"]
mod tests;

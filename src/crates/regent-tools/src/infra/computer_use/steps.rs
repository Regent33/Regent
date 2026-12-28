//! Several actions in one answer. The model planned them from one look, so
//! before each the tool waits for what the last one set off, and stops the
//! list when another window has come to the front.

use super::settle::{same, settle};
use super::{Action, ComputerUseTool, foreground, keys};
use crate::domain::entities::ToolContext;
use crate::domain::pressable::Thing;
use crate::domain::steps::{Left, Steps, Wait};
use crate::infra::screen::capture::Frame;
use serde_json::{Value, json};
use std::sync::{MutexGuard, PoisonError};
use std::time::Duration;
use tokio::time::Instant;

/// Between two steps the screen has to hold still this long, and is waited
/// for this long at most: shorter than before a look, which must not miss
/// the last repaint.
const STILL: Duration = Duration::from_millis(150);
/// Taking the picture is most of the time between two of them.
const OFTEN: Duration = Duration::from_millis(10);
const CAP: Duration = Duration::from_millis(1000);
/// Once it never held still: long enough for the app to take the last step in.
const RESTLESS: Duration = Duration::from_millis(250);

/// The moving keys pressed one after the other, and the window at the last look.
#[derive(Default)]
pub(super) struct Keys {
    pressed: u32,
    seen: Option<Frame>,
}

impl ComputerUseTool {
    /// The result to give instead of acting, when `action` was planned for a
    /// screen that is no longer there. It carries a fresh look: the model
    /// needs one to plan the rest, and this saves it the call.
    pub(super) async fn out_of_step(
        &self,
        action: &Action,
        label: &str,
        ctx: &ToolContext,
    ) -> Option<Value> {
        let steps = ctx.steps()?;
        let Some(left) = steps.left() else {
            *self.keys() = Keys::default();
            return None;
        };
        if let Some(why) = self.offered(action, ctx).await {
            return Some(self.not_done(label, &why, ctx).await);
        }
        if let Some(why) = self.nowhere(action).await {
            return Some(self.not_done(label, &why, ctx).await);
        }
        // Window and tab actions name their window.
        if !foreground::lands_on_focus(action) {
            return None;
        }
        let why = match left {
            Left::Unknown => "the app or page this answer opened may not be ready".to_owned(),
            Left::Window { id, wait } => {
                let at_once = match wait {
                    Wait::Always => false,
                    Wait::Never => true,
                    Wait::UnlessKeys => matches!(action, Action::Key { .. } | Action::Type { .. }),
                    Wait::UnlessDrag => {
                        matches!(action, Action::Drag { .. } | Action::Trace { .. })
                    }
                };
                // It waits for its own control to be there.
                let at_once = at_once || matches!(action, Action::Set { .. });
                if !at_once {
                    let cap = if steps.restless() { RESTLESS } else { CAP };
                    if !settle(|| self.eyes.frame(), STILL, cap, OFTEN)
                        .await
                        .settled
                    {
                        steps.never_still();
                    }
                }
                if self.front.window() == id {
                    return None;
                }
                let app = self.front.process().unwrap_or("another app".into());
                format!("a different window ({app}) came to the front")
            }
        };
        Some(self.not_done(label, &why, ctx).await)
    }

    /// Keys that move something and move nothing any more: the end of a list, a
    /// game that is stuck. Fifty more were pressed into one (2026-12-28).
    async fn nowhere(&self, action: &Action) -> Option<String> {
        const LOOKS_EVERY: u32 = 4;
        if !matches!(action, Action::Key { combo, .. } if keys::moves(combo)) {
            *self.keys() = Keys::default();
            return None;
        }
        let pressed = {
            let mut keys = self.keys();
            keys.pressed += 1;
            keys.pressed - 1
        };
        if !pressed.is_multiple_of(LOOKS_EVERY) {
            return None;
        }
        let now = self.eyes.frame().await.ok()?;
        let stuck = self.keys().seen.replace(now.clone());
        stuck.filter(|was| same(was, &now)).map(|_| {
            format!(
                "the last {LOOKS_EVERY} keys changed nothing on the screen, so more of them \
                 won't either"
            )
        })
    }

    fn keys(&self) -> MutexGuard<'_, Keys> {
        self.keys.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// An app that was just opened shows an empty window first. What was typed
    /// then was lost, and a look showed nothing yet (2026-12-28).
    pub(super) async fn shows_itself(&self) {
        /// A title bar has three buttons and a name.
        const BAR: usize = 4;
        const COMES: Duration = Duration::from_millis(1500);
        /// Some programs name nothing at all.
        const NAMELESS: Duration = Duration::from_millis(300);
        let began = Instant::now();
        loop {
            let things = self.eyes.pressable().await;
            let named = |t: &&Thing| !t.group && !t.name.trim().is_empty();
            let wait = if things.is_empty() { NAMELESS } else { COMES };
            if things.iter().filter(named).count() > BAR || began.elapsed() >= wait {
                return;
            }
            tokio::time::sleep(Duration::from_millis(60)).await;
        }
    }

    pub(super) async fn not_done(&self, label: &str, why: &str, ctx: &ToolContext) -> Value {
        let mut result = json!({
            "not_done": format!("{label} not done: {why}. Plan the rest from what is there now."),
        });
        self.look(&json!({}), ctx, &mut result).await;
        result
    }

    /// Notes what `action` leaves in front, for the next step to be checked
    /// against. `before` was in front when it ran.
    pub(super) fn leave(&self, action: &Action, before: isize, ctx: &ToolContext) {
        let Some(steps) = ctx.steps() else { return };
        let wait = match action {
            Action::Type { text, .. } if !text.contains(['\n', '\r']) => Wait::Never,
            Action::Key { combo, .. } if keys::moves(combo) || keys::erases(combo) => {
                Wait::UnlessKeys
            }
            Action::Drag { .. } | Action::Trace { .. } => Wait::UnlessDrag,
            _ => Wait::Always,
        };
        // Focusing or closing a window is meant to change what is in front.
        // For the rest, a window that comes forward is a surprise, even one
        // that got there before this line.
        let id = if foreground::lands_on_focus(action) {
            before
        } else {
            self.front.window()
        };
        self.has_acted(id);
        steps.leave(Left::Window { id, wait });
    }

    /// After a mutating action: a look at the screen, unless the caller
    /// passed `look: false` or another action follows in this answer. The
    /// model gets both results together, so a look between them is only
    /// taken when it asked about this one.
    pub(super) async fn look_after(&self, args: &Value, ctx: &ToolContext, result: &mut Value) {
        let more = ctx.steps().is_some_and(Steps::more_follow) && args["question"].is_null();
        if args["look"].as_bool() == Some(false) || more {
            return unseen(result);
        }
        self.look(args, ctx, result).await;
    }
}

/// With nothing to read there is nothing to settle for.
pub(super) fn unseen(result: &mut Value) {
    result["settled"] = json!(false);
    result["waited_ms"] = json!(0);
}

#[cfg(test)]
#[path = "tests/steps.rs"]
mod tests;

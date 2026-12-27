//! Several actions in one answer. The model planned them from one look, so
//! before each the tool waits for what the last one set off, and stops the
//! list when another window has come to the front.

use super::settle::settle;
use super::{Action, ComputerUseTool, foreground, keys};
use crate::domain::entities::ToolContext;
use crate::domain::steps::{Left, Steps, Wait};
use serde_json::{Value, json};
use std::time::Duration;

/// Between two steps the screen has to hold still this long, and is waited
/// for this long at most: shorter than before a look, which must not miss
/// the last repaint.
const STILL: Duration = Duration::from_millis(150);
/// Taking the picture is most of the time between two of them.
const OFTEN: Duration = Duration::from_millis(10);
const CAP: Duration = Duration::from_millis(1000);
/// Once it never held still: long enough for the app to take the last step in.
const RESTLESS: Duration = Duration::from_millis(250);

impl ComputerUseTool {
    /// The result to give instead of acting, when `action` was planned for a
    /// screen that is no longer there. It carries a fresh look: the model
    /// needs one to plan the rest, and this saves it the call.
    pub(super) async fn out_of_step(&self, action: &Action, ctx: &ToolContext) -> Option<Value> {
        let steps = ctx.steps()?;
        let left = steps.left()?;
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
                    Wait::UnlessDrag => matches!(action, Action::Drag { .. }),
                };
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
        let mut result = json!({
            "not_done": format!("{} not done: {why}. Plan the rest from what is there now.", action.label()),
        });
        self.look(&json!({}), ctx, &mut result).await;
        Some(result)
    }

    /// Notes what `action` leaves in front, for the next step to be checked
    /// against. `before` was in front when it ran.
    pub(super) fn leave(&self, action: &Action, before: isize, ctx: &ToolContext) {
        let Some(steps) = ctx.steps() else { return };
        let wait = match action {
            Action::Type { text } if !text.contains(['\n', '\r']) => Wait::Never,
            Action::Key { combo, .. } if keys::moves(combo) || keys::erases(combo) => {
                Wait::UnlessKeys
            }
            Action::Drag { .. } => Wait::UnlessDrag,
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

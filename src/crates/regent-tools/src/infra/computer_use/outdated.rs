//! A click planned from a look that no longer holds: what it was for is gone,
//! or has come already.

use super::aim::Aim;
use super::{Action, ClickKind, ComputerUseTool};
use crate::domain::entities::ToolContext;
use crate::domain::named::{names_in, speaks_of};
use crate::domain::steps::Steps;
use crate::infra::screen::locate_surely;
use serde_json::{Value, json};

impl ComputerUseTool {
    /// The result to give instead of clicking. A menu that was open was clicked
    /// shut, and the next click, on "Folder" in it, went to what lay behind
    /// (2026-12-28).
    pub(super) async fn outdated(
        &self,
        action: &Action,
        aim: Option<&Aim>,
        label: &str,
        ctx: &ToolContext,
    ) -> Option<Value> {
        let &Action::Click { x, y, kind } = action else {
            return None;
        };
        let aim = aim.filter(|aim| aim.placed)?;
        let goes_on = ctx.steps().is_some_and(Steps::more_follow);
        if goes_on && kind == ClickKind::LEFT && self.front.is_open(x, y).await {
            return Some(json!({
                "ok": true,
                "action": label,
                "note": "it is open already: one more click would have shut it",
            }));
        }
        let called = aim.name.as_deref().unwrap_or(&aim.target);
        let meant = |name: &str| speaks_of(&aim.target, name) || speaks_of(called, name);
        if !ctx.outside().was_named(&names_in(called)) {
            return None;
        }
        let there = self.front.thing_at(x, y).await?.name;
        if there.is_empty() || meant(&there) {
            return None;
        }
        let eyes = self.eyes.as_ref();
        let found = locate_surely(eyes, &aim.target, aim.name.as_deref(), false).await;
        if found.is_ok() {
            return None;
        }
        let why = format!("{called:?} isn't there any more, {there:?} is in its place");
        Some(self.not_done(label, &why, ctx).await)
    }
}

#[cfg(test)]
#[path = "tests/outdated.rs"]
mod tests;

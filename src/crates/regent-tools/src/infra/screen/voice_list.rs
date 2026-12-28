//! Steps of a call, one or several, and what has to be looked at before a word
//! is said of them: split from `voice.rs` (file-size rule).

use super::super::follow::held;
use super::super::glance::{ATTACH, hand_over};
use super::{SharedScreen, share_off};
use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use crate::domain::steps::Steps;
use crate::infra::computer_use::list;
use crate::infra::computer_use::settle::settle;
use async_trait::async_trait;
use regent_kernel::RegentError;
use serde_json::Value;
use std::path::Path;
use std::sync::PoisonError;
use std::time::Duration;

/// What an action set off has to hold still this long, and is waited for this
/// long at most.
const STILL: Duration = Duration::from_millis(200);
const CAP: Duration = Duration::from_millis(1500);
const EVERY: Duration = Duration::from_millis(50);

/// One step at a time, without looking for a list again: a drag along a path is
/// one by itself, and went round and round.
struct One<'a>(&'a SharedScreen);

#[async_trait]
impl ToolExecutor for One<'_> {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        self.0.one(args, ctx).await
    }
}

impl SharedScreen {
    /// A list of steps. What they drew is looked at before a word is said about
    /// it, by the call's own model when it can see (`show`).
    pub(super) async fn listed(
        &self,
        mut all: Vec<Value>,
        show: bool,
        ctx: &ToolContext,
    ) -> Result<String, RegentError> {
        if !list::draws(&all) {
            return list::run(&One(self), all, ctx).await;
        }
        if let Some(last) = all.last_mut().and_then(Value::as_object_mut)
            && show
        {
            last.remove("question");
            last.insert("look".into(), false.into());
        }
        let said = list::run(&One(self), all, ctx).await?;
        let share = self.shared().filter(|_| show);
        Ok(self.looked_at(said, share.as_deref(), ctx).await)
    }

    /// One action, and what the call's own model has to see of it.
    pub(super) async fn one(
        &self,
        mut args: Value,
        ctx: &ToolContext,
    ) -> Result<String, RegentError> {
        // Their own click can take minutes, so it is not part of a read's budget.
        if let Some(not_yet) = held(ctx).await {
            return Ok(not_yet);
        }
        let Some(path) = self.shared() else {
            return Ok(share_off());
        };
        let last = !ctx.steps().is_some_and(Steps::more_follow);
        let show = args[ATTACH] == true && last;
        let seen = show && self.computer.is_some() && is_seen(&args);
        if let Some(args) = args.as_object_mut().filter(|_| seen) {
            args.insert("look".into(), false.into());
            args.remove("question");
        }
        let looks = is_a_look(&args);
        let said = self.execute_shared(path.clone(), args, ctx).await?;
        if show && self.computer.is_some() {
            let now = ctx.outside().questions();
            let sees = looks || seen;
            let mut looked = self.looked.lock().unwrap_or_else(PoisonError::into_inner);
            let before = std::mem::replace(&mut *looked, sees.then_some(now));
            if looks && before == Some(now) {
                return Ok(again(said));
            }
        }
        // Noted once in an answer, and there for all that follows in it.
        if last && said.contains("\"typed_elsewhere\"") {
            let share = show.then_some(path.as_path());
            return Ok(self.looked_at(said, share, ctx).await);
        }
        Ok(match seen {
            true => self.after(said, &path, ctx).await,
            false => said,
        })
    }

    /// `said`, with a look at what was done: by the call's own model when it
    /// can see (`share`, the sign that it may). What failed carries its own look.
    pub(super) async fn looked_at(
        &self,
        said: String,
        share: Option<&Path>,
        ctx: &ToolContext,
    ) -> String {
        let mut result: Value = serde_json::from_str(&said).unwrap_or_default();
        if result.get("error").is_some() || result.get("not_done").is_some() {
            return said;
        }
        if let Some(share) = share {
            self.show(&mut result, share, ctx).await;
        }
        result["look_first"] = list::LOOK_FIRST.into();
        result.to_string()
    }

    /// What an action left on the screen, for the call's own model to see: one
    /// that describes a picture to it took 9.8 s over "is Thursday bold?"
    /// (2026-12-28). An action that ended the answer needs none.
    pub(super) async fn after(&self, said: String, share: &Path, ctx: &ToolContext) -> String {
        let mut result: Value = serde_json::from_str(&said).unwrap_or_default();
        if !result.is_object() || result["done"] == true || result.get("not_done").is_some() {
            return said;
        }
        let settled = settle(|| self.eyes.frame(), STILL, CAP, EVERY).await;
        result["settled"] = settled.settled.into();
        result["waited_ms"] = settled.waited_ms.into();
        self.show(&mut result, share, ctx).await;
        result.to_string()
    }

    async fn show(&self, result: &mut Value, share: &Path, ctx: &ToolContext) {
        let shown = hand_over(self.eyes.as_ref(), None, share, ctx).await;
        let shown = shown.and_then(|s| serde_json::from_str::<Value>(&s).ok());
        for key in ["note", "text_on_screen", "can_press"] {
            if let Some(value) = shown.as_ref().and_then(|s| s.get(key)) {
                result[key] = value.clone();
            }
        }
    }
}

fn is_a_look(args: &Value) -> bool {
    ["screenshot", "look"].iter().any(|a| args["action"] == *a)
}

/// A look right after a look, with nothing done in between. Nine of them stood
/// in a row in one turn, each with an order in its question (2026-12-28).
pub(super) fn again(said: String) -> String {
    let mut result: Value = serde_json::from_str(&said).unwrap_or_default();
    if !result.is_object() {
        return said;
    }
    let note = result["note"].as_str().unwrap_or_default();
    result["note"] = format!(
        "NOTHING WAS DONE since your last look, and this is the same screen. Nobody else acts \
         on a question: do the next step now, yourself, or answer. {note}"
    )
    .into();
    result.to_string()
}

/// What these leave can be told in words, or is nothing to see.
const TOLD: [&str; 10] = [
    "screenshot",
    "look",
    "type",
    "set",
    "volume",
    "brightness",
    "list_windows",
    "list_tabs",
    "hover",
    "show",
];

/// Whether the model wants to see what this action leaves behind: it asks
/// about it, or the action changes what is there.
pub(super) fn is_seen(args: &Value) -> bool {
    let is = |names: &[&str]| names.iter().any(|name| args["action"] == *name);
    let asks = args["question"].is_string() && !is_a_look(args);
    asks || args["look"] != false && !is(&TOLD)
}

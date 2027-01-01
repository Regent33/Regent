//! Partitioned tool dispatch (gap L3): contiguous runs of read-only calls
//! execute in parallel; mutating calls execute serially, in call order — two
//! file_edits on the same file (or an edit racing the build in `terminal`)
//! must never interleave. Results re-attach in original call order either way
//! (runs execute in order; join_all preserves input order within a run).
//! Split from `turn.rs` (file-size rule).

use super::spoken_point;
use crate::application::agent::DeltaSink;
use futures::future::join_all;
use regent_kernel::ToolCall;
use regent_tools::{Steps, ToolCatalog, ToolContext, is_read_only};
use serde_json::{Value, json};
use std::sync::Arc;

/// What a screen action gets when one before it, in the same answer, failed.
const NOT_DONE: &str = "not done: an earlier screen action in this answer did not work out, so the \
     screen is not what you planned for. Read what it says, look at the screen if it says so, then plan the rest.";

/// Tools that may put another window in front of the one a list of screen
/// actions was planned for.
const OPENS: &[&str] = &["control_app", "open_url", "play"];

pub(super) async fn dispatch_partitioned(
    catalog: &Arc<ToolCatalog>,
    ctx: &ToolContext,
    calls: &[ToolCall],
    aloud: Option<&DeltaSink>,
    (steps, mut failed): (Steps, bool),
) -> Vec<String> {
    let mut results: Vec<String> = Vec::with_capacity(calls.len());
    // The model planned an answer's screen actions from one look. The first
    // that fails ends the list: the next would click or type somewhere else.
    let on_screen: Vec<bool> = calls.iter().map(acts_on_screen).collect();
    let mut start = 0;
    while start < calls.len() {
        let read_only = regent_kernel::is_read_only_tool(&calls[start].name);
        let mut end = start + 1;
        while end < calls.len() && regent_kernel::is_read_only_tool(&calls[end].name) == read_only {
            end += 1;
        }
        if read_only {
            let dispatches = calls[start..end]
                .iter()
                .map(|call| catalog.dispatch(&call.name, &call.arguments, ctx));
            results.extend(join_all(dispatches).await);
        } else {
            for (i, call) in calls.iter().enumerate().take(end).skip(start) {
                if failed && (on_screen[i] || aloud.is_some()) {
                    results.push(json!({ "not_done": NOT_DONE }).to_string());
                    continue;
                }
                if !on_screen[i] {
                    let Some(aloud) = aloud else {
                        results.push(catalog.dispatch(&call.name, &call.arguments, ctx).await);
                        continue;
                    };
                    // A walkthrough: this step is said while the next waits.
                    let ctx = ctx.clone().with_steps(steps.then(false));
                    let result = catalog.dispatch(&call.name, &call.arguments, &ctx).await;
                    match spoken_point::step_said(call, &result) {
                        Some(said) => aloud(&said),
                        None => failed = true,
                    }
                    results.push(result);
                    continue;
                }
                let more = on_screen[i + 1..].contains(&true);
                let ctx = ctx.clone().with_steps(steps.then(more));
                let result = catalog.dispatch(&call.name, &call.arguments, &ctx).await;
                failed = is_error(&result) || has(&result, "not_done");
                if OPENS.contains(&call.name.as_str()) {
                    steps.lose_track();
                }
                results.push(result);
            }
        }
        start = end;
    }
    results
}

fn acts_on_screen(call: &ToolCall) -> bool {
    if call.name != "computer_use" {
        return OPENS.contains(&call.name.as_str());
    }
    let args: Value = serde_json::from_str(&call.arguments).unwrap_or_default();
    !is_read_only(&call.name, &args)
}

pub(in crate::application::agent) fn is_error(result: &str) -> bool {
    has(result, "error")
}

pub(super) fn has(result: &str, key: &str) -> bool {
    serde_json::from_str::<Value>(result).is_ok_and(|value| value.get(key).is_some())
}

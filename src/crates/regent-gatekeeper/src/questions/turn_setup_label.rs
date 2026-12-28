//! Automatic labels for turn setup (plan §15.1, step 2.4): what a finished
//! turn actually did, next to what Jev predicted for it. The ledger keeps
//! both, so Phase 2's report can score each question and refit §9's
//! thresholds before anything goes live.

use super::turn_setup::{GROUPS, PREFETCH_CONFIDENCE, PRELOAD, SUPERPOWERS};
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// Where the label came from, for the ledger's `label_source`.
pub const SOURCE: &str = "auto:turn";

/// Which prefetch option a call would have answered.
fn lookup_of(name: &str, args: &Value) -> Option<&'static str> {
    match name {
        "current_time" => Some("current_time"),
        "memory_search" => Some("memory"),
        "session_search" => Some("past_sessions"),
        "computer_use" => match args.get("action").and_then(Value::as_str) {
            Some("list_windows") => Some("windows"),
            Some("screenshot") => Some("screen"),
            _ => None,
        },
        _ => None,
    }
}

/// Tools that mean the turn did software work (the `superpowers` label).
const SOFTWARE_TOOLS: &[&str] = &[
    "file_edit",
    "write_file",
    "apply_patch",
    "terminal",
    "code_task",
];

/// What a turn did, from its tool calls (name and arguments, in order).
#[must_use]
pub fn truth(calls: &[(&str, Value)]) -> Value {
    let groups: BTreeSet<&str> = calls
        .iter()
        .filter_map(|(name, _)| GROUPS.iter().find(|(_, _, tools)| tools.contains(name)))
        .map(|(group, ..)| *group)
        .collect();
    let lookup = calls.iter().find_map(|(name, args)| lookup_of(name, args));
    let software = calls.iter().any(|(name, _)| SOFTWARE_TOOLS.contains(name));
    json!({
        "needs_tools": !calls.is_empty(), "groups": groups,
        "lookup": lookup.unwrap_or("none"), "software": software,
    })
}

/// Jev's answers (the ledger's `answers_json`), read at §9's thresholds into
/// the same shape as [`truth`].
#[must_use]
pub fn predicted(answers: &Value) -> Value {
    let noul = |id: &str| answers[id]["noul"].as_f64().unwrap_or(0.0);
    let groups: BTreeSet<&str> = GROUPS
        .iter()
        .map(|(group, ..)| *group)
        .filter(|group| noul(&format!("grp_{group}")) >= PRELOAD)
        .collect();
    let pick = &answers["prefetch"];
    let lookup = match (pick["choice"].as_str(), pick["confidence"].as_f64()) {
        (Some(choice), Some(confidence)) if confidence >= PREFETCH_CONFIDENCE => choice,
        _ => "none",
    };
    json!({
        "needs_tools": noul("needs_tools") >= 0.5, "groups": groups, "lookup": lookup,
        "software": noul("superpowers") >= SUPERPOWERS,
    })
}

/// The label: what happened, which predictions matched it, and a verdict.
#[must_use]
pub fn label(answers: &Value, calls: &[(&str, Value)]) -> Value {
    let truth = truth(calls);
    let guess = predicted(answers);
    let matched = |key: &str| guess[key] == truth[key];
    let keys = ["needs_tools", "groups", "lookup", "software"];
    let all = keys.iter().all(|k| matched(k));
    json!({
        "truth": truth,
        "match": {
            "needs_tools": matched("needs_tools"), "groups": matched("groups"),
            "lookup": matched("lookup"), "software": matched("software"),
        },
        "verdict": if all { "correct" } else { "wrong" },
    })
}

#[cfg(test)]
#[path = "tests/turn_setup_label.rs"]
mod tests;

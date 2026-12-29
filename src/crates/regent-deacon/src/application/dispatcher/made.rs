//! The files a turn made, for the cards under its answer: what lies in the
//! artifacts folder, was written since the turn began, and is named by the
//! turn's own calls, results or words. The naming matters: another chat, a
//! schedule or an agent may be writing there at the same moment.

use super::artifacts_ops::list_artifacts;
use regent_kernel::Role;
use regent_store::StoredMessage;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::Path;

/// More than anyone looks at under one answer; the Artifacts page has them all.
const MOST: usize = 24;
/// The clock of a file and the one of a message may differ by this much.
const SLACK_S: f64 = 1.0;

/// What the turn that began at `since` made. `messages` is the whole chat.
pub(super) fn since(root: &Path, messages: &[StoredMessage], since: f64) -> Vec<Value> {
    let from = messages.partition_point(|m| m.timestamp < since - SLACK_S);
    let turn = &messages[from..];
    if used_a_tool(turn) {
        named(&files(root), turn, since)
    } else {
        Vec::new()
    }
}

/// The same for a chat that is opened again: the id of each turn's last
/// answer, with what that turn made.
// ponytail: a file changed in a later turn also shows under an earlier one
// that made it. Saving the list with the message would tell them apart.
pub(super) fn by_message(root: &Path, messages: &[StoredMessage]) -> HashMap<i64, Vec<Value>> {
    if !used_a_tool(messages) {
        return HashMap::new();
    }
    let files = files(root);
    let turns = messages.chunk_by(|_, next| next.message.role != Role::User);
    turns
        .filter(|turn| used_a_tool(turn))
        .filter_map(|turn| {
            let answer = turn.iter().rev().find(|m| {
                m.message.role == Role::Assistant
                    && m.message.content.as_deref().is_some_and(|c| !c.is_empty())
            })?;
            let made = named(&files, turn, turn[0].timestamp);
            (!made.is_empty()).then_some((answer.id, made))
        })
        .collect()
}

fn used_a_tool(messages: &[StoredMessage]) -> bool {
    messages.iter().any(|m| !m.message.tool_calls.is_empty())
}

/// Every file of the artifacts folder with its folder's name. Projects of the
/// Create page have a page of their own.
fn files(root: &Path) -> Vec<(String, Value)> {
    let Value::Array(groups) = list_artifacts(root) else {
        return Vec::new();
    };
    let mut all = Vec::new();
    for group in groups {
        let folder = group["name"].as_str().unwrap_or_default().to_owned();
        if folder.starts_with("create/") || folder.starts_with("chat/create/") {
            continue;
        }
        for file in group["files"].as_array().into_iter().flatten() {
            all.push((folder.clone(), file.clone()));
        }
    }
    all
}

fn named(files: &[(String, Value)], turn: &[StoredMessage], since: f64) -> Vec<Value> {
    let fresh = files
        .iter()
        .filter(|(_, file)| file["changed_at"].as_f64().unwrap_or_default() >= since - SLACK_S);
    let fresh: Vec<_> = fresh.collect();
    if fresh.is_empty() {
        return Vec::new();
    }
    // One way of writing a path: arguments are JSON, where `\` is doubled.
    let said = turn.iter().filter(|m| m.message.role != Role::User);
    let said: String = said
        .flat_map(|m| {
            let calls = m.message.tool_calls.iter().map(|c| c.arguments.as_str());
            m.message.content.as_deref().into_iter().chain(calls)
        })
        .map(|text| text.replace("\\\\", "/").replace('\\', "/") + "\n")
        .collect();
    fresh
        .into_iter()
        .filter(|(folder, file)| {
            let name = file["name"].as_str().unwrap_or_default();
            said.contains(name) || said.contains(&format!("artifacts/{folder}/"))
        })
        .take(MOST)
        .map(|(_, file)| {
            json!({"name": file["name"], "rel": file["rel"], "bytes": file["bytes"], "kind": file["kind"]})
        })
        .collect()
}

#[cfg(test)]
#[path = "made_tests.rs"]
mod tests;

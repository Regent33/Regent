//! Whether the work was looked at after its last change. A model says "done"
//! right after a change just as surely as after a look (2026-12-31).

use super::Agent;
use super::turn::is_error;
use regent_kernel::{ChatMessage, Role};
use regent_tools::{Step, ToolCatalog};
use serde_json::Value;
use std::collections::HashMap;

impl Agent {
    /// The step that changed something last, if nothing has shown the result since.
    #[must_use]
    pub fn left_unseen(&self) -> Option<String> {
        left_unseen(self.transcript.messages(), &self.catalog)
    }
}

fn left_unseen(messages: &[ChatMessage], catalog: &ToolCatalog) -> Option<String> {
    let mut calls: HashMap<&str, (&str, Value)> = HashMap::new();
    let mut unseen = None;
    for message in messages {
        for call in &message.tool_calls {
            let args = serde_json::from_str(&call.arguments).unwrap_or_default();
            calls.insert(&call.id, (&call.name, args));
        }
        // What failed changed nothing, and showed nothing.
        let failed = message.content.as_deref().is_some_and(is_error);
        if message.role != Role::Tool || failed {
            continue;
        }
        let id = message.tool_call_id.as_deref().unwrap_or_default();
        let Some((name, args)) = calls.get(id) else {
            continue;
        };
        match catalog.step(name, args) {
            Step::Changed => unseen = Some((*name).to_owned()),
            Step::Looked => unseen = None,
            Step::Beside => {}
        }
    }
    unseen
}

#[cfg(test)]
#[path = "tests/unseen.rs"]
mod tests;

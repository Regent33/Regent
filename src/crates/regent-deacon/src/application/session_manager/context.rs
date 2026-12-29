//! `context.budget` (SPL §3.4): what fills a chat's window, part by part.

use super::SessionManager;
use crate::domain::ledger::Tier;
use regent_agent::Agent;
use regent_kernel::SessionId;
use serde_json::{Value, json};
use std::sync::Arc;

impl SessionManager {
    /// Chars and estimated tokens (chars/4) of each part of the instructions
    /// and of each tool, what was said, and how much room there is. Tool
    /// definitions ride Tier 0, same as the cache prefix. While a turn runs
    /// only the instructions are known. `None` for an unknown session.
    pub async fn context_budget(&self, session_id: &SessionId) -> Option<Value> {
        let (ledger, agent) = {
            let entries = self.entries.lock().await;
            let entry = entries.get(session_id)?;
            (Arc::clone(&entry.ledger), Arc::clone(&entry.agent))
        };
        // A running turn holds its agent: waiting for it here would hold the
        // dispatcher, and with it the answer to that turn's own approval.
        let (mut found, defs_chars) = match agent.try_lock() {
            Ok(agent) => of_agent(&agent),
            Err(_) => (json!({ "tool_defs": null, "parts": {} }), 0),
        };
        let (mut t0, mut t1) = (defs_chars, 0usize);
        let segments: Vec<_> = ledger
            .segments()
            .iter()
            .map(|s| {
                match s.tier {
                    Tier::Process => t0 += s.text.len(),
                    Tier::Session => t1 += s.text.len(),
                }
                let part = &mut found["parts"][part_of(s.name)];
                *part = json!(part.as_u64().unwrap_or(0) + s.text.len() as u64 / 4);
                json!({
                    "name": s.name,
                    "tier": s.tier.name(),
                    "chars": s.text.len(),
                    "est_tokens": s.text.len() / 4,
                })
            })
            .collect();
        found["segments"] = Value::Array(segments);
        found["tier0"] = json!({ "chars": t0, "est_tokens": t0 / 4 });
        found["tier1"] = json!({ "chars": t1, "est_tokens": t1 / 4 });
        Some(found)
    }
}

/// The part a person would call it: the short lines are instructions too.
fn part_of(segment: &str) -> &str {
    match segment {
        "persona" | "memory" => segment,
        "skills_index" => "skills",
        _ => "instructions",
    }
}

/// The parts only the agent knows, and the size of its tool definitions.
fn of_agent(agent: &Agent) -> (Value, usize) {
    let defs = agent.tool_definitions();
    let size = |def| serde_json::to_string(def).map_or(0, |text| text.len());
    let mut tools: Vec<(&str, usize)> = (defs.iter())
        .map(|def| (def.name.as_str(), size(def)))
        .collect();
    tools.sort_by_key(|(name, chars)| (std::cmp::Reverse(*chars), *name));
    let chars = tools.iter().map(|(_, chars)| chars).sum();
    let tools: Vec<_> = (tools.iter())
        .map(|(name, chars)| json!({ "name": name, "est_tokens": chars / 4 }))
        .collect();
    let (used, max) = agent.context_usage();
    let (you, regent, results) = agent.said_tokens();
    let found = json!({
        "tool_defs": { "chars": chars, "est_tokens": chars / 4 },
        "tools": tools,
        "parts": { "tools": chars / 4, "you": you, "regent": regent, "results": results },
        "used": used,
        "max": max,
        "compact_at": agent.compaction_threshold(),
    });
    (found, chars)
}

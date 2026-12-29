//! `update_persona` — the agent edits its own identity/behavior (soul) and what
//! it knows about the user (profile) — and `read_persona`, which reads them.
//! Stored in the DB; full effect next session (the system prompt is frozen per
//! session), so the agent should acknowledge. Persona is per-user (per-home),
//! not shared, so no approval gate.

use crate::application::catalog::ToolCatalog;
use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use regent_store::Store;
use serde_json::{Value, json};
use std::sync::Arc;

/// The profile facets, folded into `target` (the store keeps `about.<facet>`).
const USER_TARGETS: [&str; 5] = [
    "user.identity",
    "user.preferences",
    "user.habits",
    "user.constraints",
    "user.goals",
];

pub fn register_persona_tool(
    catalog: &mut ToolCatalog,
    store: Arc<Store>,
) -> Result<(), RegentError> {
    catalog.register(
        persona_definition(),
        Arc::new(PersonaTool {
            store: Arc::clone(&store),
        }),
    )?;
    catalog.register(
        read_persona_definition(),
        Arc::new(ReadPersonaTool { store }),
    )
}

/// Background-review persona writes are deliberately narrower than live-chat
/// writes: only append durable user-profile facts. The reviewer cannot replace
/// a profile section or change Regent's own identity from transcript text, and
/// gets no `read_persona`: append is idempotent, so a read buys it nothing.
pub fn register_review_persona_tool(
    catalog: &mut ToolCatalog,
    store: Arc<Store>,
) -> Result<(), RegentError> {
    let mut definition = persona_definition();
    definition.description = "Append a durable fact or preference to one user profile section, with the fact itself in `text`. Example: update_persona(target='user.preferences', action='append', text='<the fact, in one line>'). Background review cannot replace profile data or change Regent's own persona.".into();
    definition.parameters["properties"]["target"]["enum"] = json!(USER_TARGETS);
    definition.parameters["properties"]["action"]["enum"] = json!(["append"]);
    catalog.register(definition, Arc::new(ReviewPersonaTool { store }))
}

fn all_targets() -> Value {
    json!(["self"].into_iter().chain(USER_TARGETS).collect::<Vec<_>>())
}

fn persona_definition() -> ToolDefinition {
    ToolDefinition {
        name: "update_persona".into(),
        description: "Edit your own persona (target 'self' ONLY for Regent's explicit name, identity, \
                      or core persona) or the user's stable profile (a 'user.*' target). Preferences \
                      about how the user wants answers, tools, tone, formatting, or workflow ALWAYS \
                      use target 'user.preferences'; they are not Regent's own persona. \
                      The profile holds ONLY durable facts \
                      about the person, in five sections: 'user.identity' \
                      (name, role, location), 'user.preferences' (how they like answers/tools), \
                      'user.habits' (recurring behaviour), 'user.constraints' (OS, tooling, hard \
                      limits), 'user.goals' (what they're building). Do NOT put transient state \
                      here — a current download, today's task, a one-off path belong in the \
                      `memory` tool (world/work facts) or just stay in the conversation; what \
                      happened is already in session history. Every call carries `text`: action \
                      'append' adds it as a line, 'set' replaces the whole section with it, \
                      'remove' drops the one line containing it. Example: \
                      update_persona(target='user.preferences', action='append', text='<the \
                      preference, in one line>'). To read, call read_persona. \
                      Changes take full effect next session (/new) — acknowledge the change."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "target": {"type": "string", "enum": all_targets()},
                "action": {"type": "string", "enum": ["set", "append", "remove"]},
                "text": {
                    "type": "string",
                    "description": "append: the line to add; set: the section's full new text; remove: the unique part of the line to drop."
                }
            },
            "required": ["target", "action", "text"]
        }),
        toolset: "persona".into(),
    }
}

fn read_persona_definition() -> ToolDefinition {
    ToolDefinition {
        name: "read_persona".into(),
        description: "Read your own persona (target 'self') or one section of the user's profile \
                      (a 'user.*' target), as it is stored now."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "target": {"type": "string", "enum": all_targets()}
            },
            "required": ["target"]
        }),
        toolset: "persona".into(),
    }
}

struct PersonaTool {
    store: Arc<Store>,
}

struct ReviewPersonaTool {
    store: Arc<Store>,
}

struct ReadPersonaTool {
    store: Arc<Store>,
}

/// The persona rides every system prompt, deacon and gateway alike, so a write
/// from a chat-platform session would be a prompt injection that never leaves.
/// Memory stages such writes for approval; the persona has no staging, so it
/// refuses them. Reads stay allowed.
const OWNER_ONLY: &str = "profile changes from a chat-platform session need the owner: they \
                          can make them in the app or CLI";

#[async_trait]
impl ToolExecutor for ReviewPersonaTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        if ctx.is_untrusted() {
            return Ok(tool_error_json(OWNER_ONLY));
        }
        let arg = |key| text_arg(&args, key).ok().flatten();
        let target = arg("target").unwrap_or_default();
        if !(target == "user" || target.starts_with("user.")) || arg("action") != Some("append") {
            return Ok(tool_error_json(
                "background review may only append to the user profile; self/set/remove are \
                 denied",
            ));
        }
        on_store(&self.store, "update_persona", args, run_persona_action).await
    }
}

#[async_trait]
impl ToolExecutor for PersonaTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        if ctx.is_untrusted() {
            return Ok(tool_error_json(OWNER_ONLY));
        }
        on_store(&self.store, "update_persona", args, run_persona_action).await
    }
}

#[async_trait]
impl ToolExecutor for ReadPersonaTool {
    async fn execute(&self, args: Value, _ctx: &ToolContext) -> Result<String, RegentError> {
        on_store(&self.store, "read_persona", args, read_persona_action).await
    }
}

/// Store calls are blocking SQLite underneath.
async fn on_store(
    store: &Arc<Store>,
    tool: &str,
    args: Value,
    run: fn(&Store, &Value) -> String,
) -> Result<String, RegentError> {
    let store = Arc::clone(store);
    tokio::task::spawn_blocking(move || Ok(run(&store, &args)))
        .await
        .map_err(|e| RegentError::Tool {
            tool: tool.into(),
            message: e.to_string(),
        })?
}

use super::text_arg::text_arg;
use actions::read_persona_action;
pub(crate) use actions::run_persona_action;

mod actions;

#[cfg(test)]
#[path = "tests/persona_tool.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/review_persona.rs"]
mod review_tests;

#[cfg(test)]
#[path = "tests/persona_trust.rs"]
mod trust_tests;

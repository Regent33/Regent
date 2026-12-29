//! `remember`: a named agent writes one short note for its own later tasks
//! (ADR-054). Its own memory only: never the owner's, never another agent's.
//! What may come from something it read waits for the owner's yes; unlike a
//! chat, nobody is there to ask while it works.

use crate::application::catalog::ToolCatalog;
use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use regent_store::{NewNote, NoteSource, Store};
use serde_json::{Value, json};
use std::sync::Arc;

pub const REMEMBER: &str = "remember";

/// For one run of `agent`, on the task called `title`.
pub fn register_remember_tool(
    catalog: &mut ToolCatalog,
    store: Arc<Store>,
    agent: String,
    title: String,
) -> Result<(), RegentError> {
    let definition = ToolDefinition {
        name: REMEMBER.into(),
        description: "Keep one short note for your own later tasks: how the person wants things \
                      done, where something is, a mistake not to repeat. One sentence. Not what \
                      you did, and nothing that holds only today."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {"note": {"type": "string", "description": "The note, in one sentence."}},
            "required": ["note"]
        }),
        toolset: "memory".into(),
    };
    let tool = RememberTool {
        store,
        agent,
        title,
    };
    catalog.register(definition, Arc::new(tool))
}

struct RememberTool {
    store: Arc<Store>,
    agent: String,
    title: String,
}

#[async_trait]
impl ToolExecutor for RememberTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        let Some(text) = args.get("note").and_then(Value::as_str) else {
            return Ok(tool_error_json("missing required parameter: note"));
        };
        let from = ctx.outside().source_of(text);
        let note = NewNote {
            agent: self.agent.clone(),
            content: text.to_owned(),
            source: NoteSource::Task,
            about: Some(self.title.clone()),
            outside: from.map(str::to_owned),
        };
        let store = Arc::clone(&self.store);
        let saved = tokio::task::spawn_blocking(move || store.add_agent_note(&note)).await;
        let saved = saved.map_err(|e| RegentError::Tool {
            tool: REMEMBER.into(),
            message: e.to_string(),
        })?;
        Ok(match (saved, from) {
            (Err(why), _) => tool_error_json(why.to_string()),
            (Ok(_), None) => json!({"remembered": true}).to_string(),
            (Ok(_), Some(from)) => json!({
                "remembered": false,
                "waits": format!("You read {from} in this task, so the person decides about this note. Go on."),
            })
            .to_string(),
        })
    }
}

#[cfg(test)]
#[path = "tests/remember.rs"]
mod tests;

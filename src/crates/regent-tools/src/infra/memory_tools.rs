//! Memory-facing core tools: `memory` (bounded add/replace/remove with
//! budget semantics), `memory_search` (hybrid graph recall),
//! `session_search` (FTS over all past conversations), and `session_list`
//! (time-ordered recall — "what did we do today"). Registered via
//! [`register_memory_tools`] by whoever owns the store handles — the model
//! never sees the difference from any other tool.

use crate::application::catalog::ToolCatalog;
use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use regent_graph::{AddOutcome, GraphError, GraphMemory, MemoryTarget, Provenance, Shelf};
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use regent_store::Store;
use serde_json::{Value, json};
use std::sync::Arc;

pub fn register_memory_tools(
    catalog: &mut ToolCatalog,
    graph: Arc<GraphMemory>,
    store: Arc<Store>,
) -> Result<(), RegentError> {
    catalog.register(
        memory_definition(),
        Arc::new(MemoryTool {
            graph: Arc::clone(&graph),
        }),
    )?;
    catalog.register(
        memory_search_definition(),
        Arc::new(MemorySearchTool { graph }),
    )?;
    catalog.register(
        session_search_definition(),
        Arc::new(SessionSearchTool {
            store: Arc::clone(&store),
        }),
    )?;
    catalog.register(
        session_list_definition(),
        Arc::new(SessionListTool { store }),
    )?;
    Ok(())
}

/// Background-review catalog: discovery stays available, but durable memory
/// is append-only. A transcript is untrusted evidence, so a reviewer may add a
/// learning but can never replace or remove already trusted entries.
pub fn register_review_memory_tools(
    catalog: &mut ToolCatalog,
    graph: Arc<GraphMemory>,
    store: Arc<Store>,
) -> Result<(), RegentError> {
    let mut definition = memory_definition();
    definition.description = "Append one durable learning extracted from the reviewed conversation, with the learning itself in `content`. Example: memory(action='add', target='memory', content='<the learning, in one line>'). Existing memory cannot be replaced or removed by a background review.".into();
    definition.parameters["properties"]["action"]["enum"] = json!(["add"]);
    catalog.register(
        definition,
        Arc::new(ReviewMemoryTool {
            graph: Arc::clone(&graph),
        }),
    )?;
    catalog.register(
        memory_search_definition(),
        Arc::new(MemorySearchTool { graph }),
    )?;
    catalog.register(
        session_search_definition(),
        Arc::new(SessionSearchTool {
            store: Arc::clone(&store),
        }),
    )?;
    catalog.register(
        session_list_definition(),
        Arc::new(SessionListTool { store }),
    )?;
    Ok(())
}

fn memory_definition() -> ToolDefinition {
    ToolDefinition {
        name: "memory".into(),
        description: "Save durable facts across sessions. Targets: 'memory' (environment, \
                      conventions, lessons), 'user' (identity, preferences) and 'project' (this \
                      folder's code: what the next session here would have to find out again). Actions: add, \
                      replace, remove — every call carries `content`: the entry text for add \
                      and replace, the unique text of the entry to drop for remove; replace \
                      also names the entry it changes in `old_text`. Example: memory(action='add', \
                      target='memory', content='<the fact, in one line>'). Stores have hard char \
                      limits; on overflow, consolidate existing entries in this same turn and \
                      retry."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "action": {"type": "string", "enum": ["add", "replace", "remove"]},
                "target": {"type": "string", "enum": ["memory", "user", "project"]},
                "content": {"type": "string", "description": "Entry text (add/replace), or the unique text of the entry to remove."},
                "old_text": {"type": "string", "description": "replace only: unique substring of the entry to change."}
            },
            "required": ["action", "target", "content"]
        }),
        toolset: "memory".into(),
    }
}

/// Writes the session's own project into a call about it, whatever the model
/// put there. It stays in the call when that waits for a yes.
pub(crate) fn in_its_project(mut args: Value, ctx: &ToolContext) -> Value {
    if let Some(all) = args.as_object_mut() {
        all.insert("folder".into(), super::project::name_of(&ctx.cwd).into());
    }
    args
}

struct MemoryTool {
    graph: Arc<GraphMemory>,
}

struct ReviewMemoryTool {
    graph: Arc<GraphMemory>,
}

#[async_trait]
impl ToolExecutor for ReviewMemoryTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        if args.get("action").and_then(Value::as_str).map(str::trim) != Some("add") {
            return Ok(tool_error_json(
                "background review memory is append-only; replace/remove are denied",
            ));
        }
        let graph = Arc::clone(&self.graph);
        // The review runs in its session's context, so the review of a
        // chat-platform session stages for approval exactly as that session's
        // own `memory add` does. It used to pass `false` here: an outside
        // sender reached long-term memory through the reviewer, unapproved.
        let external = ctx.is_untrusted();
        let args = in_its_project(args, ctx);
        tokio::task::spawn_blocking(move || Ok(run_memory_action(&graph, &args, external)))
            .await
            .map_err(|e| RegentError::Tool {
                tool: "memory".into(),
                message: e.to_string(),
            })?
    }
}

#[async_trait]
impl ToolExecutor for MemoryTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        let graph = Arc::clone(&self.graph);
        // An externally-triggered session (platform webhooks / gateway) sends
        // its memory writes through the §10.2 approval gate instead of
        // committing directly. Keys off `is_untrusted()`, NOT `is_sandboxed()`:
        // the path jail is default-on for everyone since `64aad1f`, and reading
        // it as "external" made every ordinary session's `memory add` queue
        // instead of save (see docs/adr/ADR-042).
        let external = ctx.is_untrusted();
        let args = in_its_project(args, ctx);
        // Graph calls are blocking SQLite underneath.
        tokio::task::spawn_blocking(move || Ok(run_memory_action(&graph, &args, external)))
            .await
            .map_err(|e| RegentError::Tool {
                tool: "memory".into(),
                message: e.to_string(),
            })?
    }
}

fn memory_search_definition() -> ToolDefinition {
    ToolDefinition {
        name: "memory_search".into(),
        description: "Search long-term graph memory (facts, entities, episodes) by topic. \
                      Returns provenance-labeled matches as reference data."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "query": {"type": "string"},
                "k": {"type": "integer", "description": "Max results (default 5)."}
            },
            "required": ["query"]
        }),
        toolset: "memory".into(),
    }
}

struct MemorySearchTool {
    graph: Arc<GraphMemory>,
}

#[async_trait]
impl ToolExecutor for MemorySearchTool {
    async fn execute(&self, args: Value, _ctx: &ToolContext) -> Result<String, RegentError> {
        let Some(query) = args
            .get("query")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned)
        else {
            return Ok(tool_error_json("missing required parameter: query"));
        };
        let k = args.get("k").and_then(Value::as_u64).unwrap_or(5) as usize;
        let graph = Arc::clone(&self.graph);
        tokio::task::spawn_blocking(move || match graph.retrieve(&query, k) {
            Ok(results) => Ok(json!({
                "rendered": GraphMemory::render_recall(&results),
                "count": results.len(),
            })
            .to_string()),
            Err(error) => Ok(tool_error_json(error.to_string())),
        })
        .await
        .map_err(|e| RegentError::Tool {
            tool: "memory_search".into(),
            message: e.to_string(),
        })?
    }
}

use session_list::{SessionListTool, session_list_definition};
use session_tools::{SessionSearchTool, session_search_definition};

use super::text_arg::text_arg;
pub(crate) use actions::{run_memory_action, shelf_of};

mod actions;
mod session_list;
mod session_tools;

#[cfg(test)]
#[path = "tests/memory_tools.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/review_memory_trust.rs"]
mod review_trust_tests;

#[cfg(test)]
#[path = "tests/memory_payload.rs"]
mod payload_tests;

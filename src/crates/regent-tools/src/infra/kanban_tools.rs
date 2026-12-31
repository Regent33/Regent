//! `kanban` — the worker toolset over the shared board. The agent creates,
//! claims, and moves tasks; the store guarantees claims are atomic (one
//! winner). Board-scoped at registration so tenants/projects stay isolated.

mod actions;
mod remove;

use crate::application::catalog::ToolCatalog;
use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use actions::run_kanban_action;
use async_trait::async_trait;
use regent_kernel::{RegentError, ToolDefinition};
use regent_store::Store;
use serde_json::{Value, json};
use std::sync::Arc;

/// Told after every call which card may have moved (its id, if one is known).
pub type BoardWatch = Arc<dyn Fn(&str) + Send + Sync>;

/// Told which card the chat's own agent took on: its id, and whether it was
/// made for that.
pub type BoardTaken = Arc<dyn Fn(&str, bool) + Send + Sync>;

/// Registers `kanban`, scoped to `board`. `worker_id` is the default assignee
/// used when claiming (a worker profile identifies itself once, here).
pub fn register_kanban_tool(
    catalog: &mut ToolCatalog,
    store: Arc<Store>,
    board: String,
    worker_id: String,
    watch: BoardWatch,
    taken: BoardTaken,
) -> Result<(), RegentError> {
    catalog.register(
        kanban_definition(),
        Arc::new(KanbanTool {
            store,
            board,
            worker_id,
            watch,
            taken,
        }),
    )
}

fn kanban_definition() -> ToolDefinition {
    ToolDefinition {
        name: "kanban".into(),
        // Terse on purpose: this tool is resident on EVERY turn now, so its
        // schema is paid for every turn and sits against the SPL catalog gate.
        // The categories that earn a card live in the system prompt — repeating
        // them here bought nothing and pushed the catalog over the ceiling.
        description: "The user's task board. create (title, description; now: true when you start \
                      on it yourself: your answer closes it as done; assignee: a named agent does \
                      it), list (status), assign (id, assignee), approve (id), reject (id, \
                      description), block (id, description: what stops it; before you answer, if \
                      stuck or waiting for the user), archive (ids: put away), remove (ids, or \
                      all: true; the user is asked)."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": ["create", "list", "claim", "assign", "submit", "approve", "reject", "block", "archive", "remove"]
                },
                "title": {"type": "string"},
                "description": {"type": "string", "description": "Detail, or what is wrong."},
                "now": {"type": "boolean"},
                "id": {"type": "string"},
                "ids": {"type": "array", "items": {"type": "string"}},
                "all": {"type": "boolean"},
                "assignee": {"type": "string"},
                "status": {"type": "string", "enum": ["todo", "in_progress", "in_review", "done", "blocked"]}
            },
            "required": ["action"]
        }),
        toolset: "kanban".into(),
    }
}

struct KanbanTool {
    store: Arc<Store>,
    board: String,
    worker_id: String,
    watch: BoardWatch,
    taken: BoardTaken,
}

#[async_trait]
impl ToolExecutor for KanbanTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        if args["action"] == "remove" {
            let said = remove::remove(&self.store, &self.board, &args, ctx).await;
            (self.watch)("");
            return Ok(said);
        }
        let store = Arc::clone(&self.store);
        let board = self.board.clone();
        let worker = self.worker_id.clone();
        let watch = Arc::clone(&self.watch);
        let taken = Arc::clone(&self.taken);
        // After a page was read the wish may be the page's. Then a person said
        // yes to a call that starts an agent (`provenance::kept`), and the card
        // says for good where words that aren't the owner's may come from.
        let words = ["title", "description"].map(|key| args[key].as_str().unwrap_or_default());
        let words = words.join("\n");
        let from = match words.trim() {
            "" => None,
            words => ctx.outside().asked_by(words),
        };
        // Store calls are blocking SQLite.
        tokio::task::spawn_blocking(move || {
            let said = run_kanban_action(&store, &board, &worker, &args);
            start_handed_over(&store, &args, &said);
            if let Some(from) = from {
                heard(&store, &args, &said, from);
            }
            if let Some((id, made)) = taken_on(&args, &said) {
                taken(&id, made);
            }
            if args["action"] != "list" {
                watch(args["id"].as_str().unwrap_or_default());
            }
            said
        })
        .await
        .map_err(|e| RegentError::Tool {
            tool: "kanban".into(),
            message: e.to_string(),
        })
    }
}

/// The card this call took on for the chat's own agent, and whether it is new.
fn taken_on(args: &Value, said: &str) -> Option<(String, bool)> {
    let said: Value = serde_json::from_str(said).ok()?;
    let made = args["action"] == "create";
    (said["claimed"] == true).then(|| said["id"].as_str().map(|id| (id.to_owned(), made)))?
}

fn heard(store: &Store, args: &Value, said: &str, from: &str) {
    let said: Value = serde_json::from_str(said).unwrap_or_default();
    let id = said["id"].as_str().or(args["id"].as_str());
    if let Some(Err(error)) = id.map(|id| store.card_heard(id, from)) {
        tracing::warn!(%error, "a card doesn't say where its words come from");
    }
}

/// A card given to a named agent is done now, also while agents don't take
/// cards by themselves: the owner asked for it in the chat.
fn start_handed_over(store: &Store, args: &Value, said: &str) {
    let said: Value = serde_json::from_str(said).unwrap_or_default();
    if !matches!(args["action"].as_str(), Some("create" | "assign"))
        || !said["assignee"].is_string()
    {
        return;
    }
    let id = said["id"].as_str().or(args["id"].as_str());
    if let Some(Err(error)) = id.map(|id| store.want_card(id)) {
        tracing::warn!(%error, "a card given to an agent was not started");
    }
}

#[cfg(test)]
#[path = "tests/kanban_tools.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/kanban_handover.rs"]
mod handover_tests;

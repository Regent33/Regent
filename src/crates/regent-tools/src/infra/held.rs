//! What waits for the owner's OK (ADR-051): a save that may have come from a
//! page, an email or a screen. It sits in the same list as memory proposals
//! (Settings, Memory, `regent memory pending`), as the exact tool call, and
//! runs only when the owner approves it. The model can't: `memory.approve` is
//! the owner's alone (`regent-deacon/src/domain/admin_policy.rs`).

use crate::domain::outside::WaitingList;
use regent_graph::{GraphMemory, Kept, Provenance};
use regent_skills::SkillLibrary;
use regent_store::{PendingWriteRow, Store, now_epoch};
use serde_json::Value;
use std::sync::{Arc, OnceLock};

/// Marks a held call in the pending list; `name` is the tool, `content` its
/// arguments.
pub const HELD_KIND: &str = "held";

/// A week to decide, like every other proposal.
const TTL_SECS: f64 = 7.0 * 86_400.0;
/// A page that asks a thousand times fills no more than this.
const MOST: usize = 50;
const LONGEST: usize = 64 * 1024;
/// A note nobody asked for or pinned is forgotten after three months.
const NOTE_SECS: f64 = 90.0 * 86_400.0;

pub struct HeldCalls {
    store: Arc<Store>,
    /// The chat these come from, once it has an id.
    chat: Arc<OnceLock<String>>,
    told: Arc<dyn Fn() + Send + Sync>,
}

impl HeldCalls {
    #[must_use]
    pub fn new(store: Arc<Store>) -> Self {
        Self {
            store,
            chat: Arc::default(),
            told: Arc::new(|| {}),
        }
    }

    /// Marks each save with its chat, and calls `told` when one waits.
    #[must_use]
    pub fn for_chat(
        mut self,
        chat: Arc<OnceLock<String>>,
        told: Arc<dyn Fn() + Send + Sync>,
    ) -> Self {
        (self.chat, self.told) = (chat, told);
        self
    }
}

impl WaitingList for HeldCalls {
    fn hold(&self, tool: &str, args: &Value, from: &str) -> Result<(), String> {
        let content = args.to_string();
        if content.len() > LONGEST {
            return Err("it is too long to wait for an OK; make it shorter".into());
        }
        let waiting = self
            .store
            .list_pending_writes(500)
            .map_err(|e| e.to_string())?;
        let held = waiting.iter().filter(|row| row.kind == HELD_KIND);
        if held
            .clone()
            .any(|row| row.name == tool && row.content == content)
        {
            return Ok(());
        }
        if held.count() >= MOST {
            return Err("too many saves already wait for the user's OK".into());
        }
        tracing::info!(tool, from, "a save from outside text waits for the owner");
        self.store
            .enqueue_pending_write(&PendingWriteRow {
                id: format!("pw_{}", uuid::Uuid::new_v4().simple()),
                kind: HELD_KIND.to_owned(),
                name: tool.to_owned(),
                content,
                provenance: Provenance::WebContent.as_str().to_owned(),
                trust: Provenance::WebContent.trust(),
                session_id: self.chat.get().cloned(),
                ttl_secs: Some(TTL_SECS),
                created_at: now_epoch(),
            })
            .map_err(|e| e.to_string())?;
        (self.told)();
        Ok(())
    }

    /// Kept as a fact, not as a `memory` entry: those are in every prompt as
    /// the owner's, while a fact only comes back through `memory_search`, with
    /// its source and as quoted data.
    fn note(&self, text: &str, from: &str, for_good: bool) -> Result<(), String> {
        GraphMemory::new(Arc::clone(&self.store))
            .add_node(
                "fact",
                &format!("From {from}"),
                text,
                Provenance::WebContent,
                None,
                (!for_good).then_some(NOTE_SECS),
            )
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    fn known_as(&self, id: &str) -> Option<String> {
        if let Ok(Some(task)) = self.store.find_task(id) {
            let whom = task.assignee.unwrap_or_else(|| "nobody yet".into());
            let says = format!("{} (for {whom})\n\n{}", task.title, task.description);
            return Some(says.trim_end().to_owned());
        }
        self.store.job(id).ok().flatten().map(|job| job.label)
    }
}

/// How a row in the pending list reads to the owner.
#[must_use]
pub fn held_in_words(row: &PendingWriteRow) -> Option<String> {
    let args = (row.kind == HELD_KIND).then(|| serde_json::from_str::<Value>(&row.content))?;
    Some(crate::application::provenance::describe(
        &row.name,
        &args.ok()?,
    ))
}

/// Runs a held call the owner approved, and says where a memory went.
pub fn run_held(
    row: &PendingWriteRow,
    graph: &GraphMemory,
    store: &Store,
    skills: &SkillLibrary,
) -> Result<Kept, String> {
    let args: Value = serde_json::from_str(&row.content).map_err(|e| e.to_string())?;
    if row.name == "memory" && args["action"] == "add" {
        let target = args["target"].as_str().unwrap_or("memory");
        let target = super::memory_tools::shelf_of(target, &args);
        let content = args["content"].as_str().unwrap_or_default();
        return target
            .and_then(|target| graph.keep_entry(target, content))
            .map_err(|e| e.to_string());
    }
    let reply = match row.name.as_str() {
        "memory" => super::memory_tools::run_memory_action(graph, &args, false),
        "update_persona" => super::persona_tool::run_persona_action(store, &args),
        "skill_manage" => super::skill_tools::run_manage(skills, &args),
        other => return Err(format!("'{other}' can't be approved here")),
    };
    let reply: Value = serde_json::from_str(&reply).map_err(|e| e.to_string())?;
    match reply["error"].as_str() {
        Some(error) => Err(error.to_owned()),
        None => Ok(Kept::Entry),
    }
}

#[cfg(test)]
#[path = "tests/held.rs"]
mod tests;

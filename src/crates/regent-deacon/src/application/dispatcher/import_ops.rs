//! `import.*`: the owner's chats in Claude Code and Codex (`regent import`,
//! Settings → Chat). All three read or write a lot, so they answer when they
//! are done and hold nothing up. `tool` is `claude-code` or `codex`.
//!
//! - `import.list {tool}` → `{chats, skipped, undo}`. Copies nothing.
//! - `import.start {tool, ids}` or `{tool, all: true}` → `{added, updated,
//!   already, continued, skipped}`, with `import.progress {tool, done, total}`
//!   on the way.
//! - `import.undo {tool}` → `{removed, kept}`: the newest import only.

use super::Dispatcher;
use crate::domain::entities::{RpcNotification, RpcRequest, err_response};
use regent_import::{Importer, Pick, Tool};
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Two copies at once would only wait for each other.
static BUSY: AtomicBool = AtomicBool::new(false);
struct Turn;

impl Turn {
    fn take() -> Result<Self, String> {
        match BUSY.swap(true, Ordering::AcqRel) {
            true => Err("an import is still running".to_owned()),
            false => Ok(Self),
        }
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        BUSY.store(false, Ordering::Release);
    }
}

impl Dispatcher {
    pub(in crate::application::dispatcher) fn import_list(&self, req: RpcRequest) {
        let Some((chats, tool)) = self.chats_of(&req) else {
            return;
        };
        self.library_reply(req.id, async move {
            off_the_path(move || chats.list(tool).map(|listing| json!(listing))).await
        });
    }

    pub(in crate::application::dispatcher) fn import_start(&self, req: RpcRequest) {
        let Some((chats, tool)) = self.chats_of(&req) else {
            return;
        };
        let pick = match pick(&req.params) {
            Ok(pick) => pick,
            Err(why) => return self.send(err_response(req.id, -32602, why)),
        };
        let out_tx = self.out_tx.clone();
        self.library_reply(req.id, async move {
            let turn = Turn::take()?;
            off_the_path(move || {
                let _turn = turn;
                let last = std::cell::Cell::new(None::<Instant>);
                let progress = |done: usize, total: usize| {
                    let soon = |at: Instant| at.elapsed() < Duration::from_millis(200);
                    if done < total && last.get().is_some_and(soon) {
                        return;
                    }
                    last.set(Some(Instant::now()));
                    let told = json!({"tool": tool.name(), "done": done, "total": total});
                    let told = RpcNotification::new("import.progress", told);
                    if let Ok(line) = serde_json::to_string(&told) {
                        out_tx.send(line).ok();
                    }
                };
                chats.copy(tool, &pick, &progress).map(|r| json!(r))
            })
            .await
        });
    }

    pub(in crate::application::dispatcher) fn import_undo(&self, req: RpcRequest) {
        let Some((chats, tool)) = self.chats_of(&req) else {
            return;
        };
        let sessions = Arc::clone(&self.sessions);
        self.library_reply(req.id, async move {
            let turn = Turn::take()?;
            let undo = move || {
                let _turn = turn;
                chats.undo(tool)
            };
            let undone = off_the_path(undo).await?;
            sessions.forget_chats(&undone.removed).await;
            Ok(json!({"removed": undone.removed.len(), "kept": undone.kept}))
        });
    }

    /// Where the chats are and which tool was meant. `None`: it was answered.
    fn chats_of(&self, req: &RpcRequest) -> Option<(Importer, Tool)> {
        let tool = req.params.get("tool").and_then(Value::as_str);
        let Some(tool) = tool.and_then(Tool::named) else {
            let why = "tool must be claude-code or codex";
            self.send(err_response(req.id.clone(), -32602, why));
            return None;
        };
        let Some(chats) = &self.chats else {
            let why = "importing chats isn't available here";
            self.send(err_response(req.id.clone(), -32000, why));
            return None;
        };
        Some((chats.clone(), tool))
    }
}

/// On a thread of its own: it reads files, for minutes when there are many.
async fn off_the_path<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, regent_store::StoreError> + Send + 'static,
) -> Result<T, String> {
    let done = tokio::task::spawn_blocking(work).await;
    done.map_err(|e| e.to_string())?.map_err(|e| e.to_string())
}

fn pick(params: &Value) -> Result<Pick, &'static str> {
    if params["all"] == true {
        return Ok(None);
    }
    let ids = serde_json::from_value(params["ids"].clone());
    ids.map(Some)
        .map_err(|_| "say which chats: ids, or all: true")
}

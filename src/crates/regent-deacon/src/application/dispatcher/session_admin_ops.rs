//! Session-organization handlers: rename, pin, archive, and delete. Additive
//! surface (M7) — `session.list` gained the matching title/pinned/archived
//! fields; these mutate them. All return `{found}` (or `{deleted}`) so a stale
//! session id is a soft miss, not a JSON-RPC error.

use super::Dispatcher;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use regent_kernel::SessionId;
use serde_json::json;

impl Dispatcher {
    /// `context.budget` (SPL §3.4): the live prompt-composition breakdown for
    /// an open session — chars + est. tokens per Ledger segment and per tier,
    /// plus the serialized tool-definitions size. Makes every future
    /// prompt-size audit a one-call measurement instead of a probe session.
    pub(super) async fn context_budget(&self, req: RpcRequest) {
        let Some(s) = req.params.get("session_id").and_then(|v| v.as_str()) else {
            self.send(err_response(req.id, -32602, "missing session_id"));
            return;
        };
        match self
            .sessions
            .context_budget(&SessionId::from_string(s))
            .await
        {
            Some(v) => self.send(ok_response(req.id, v)),
            None => self.send(err_response(
                req.id,
                -32602,
                format!("unknown session: {s}"),
            )),
        }
    }

    pub(super) fn session_rename(&self, req: RpcRequest) {
        let (Some(s), Some(title)) = (
            req.params.get("session_id").and_then(|v| v.as_str()),
            req.params.get("title").and_then(|v| v.as_str()),
        ) else {
            self.send(err_response(req.id, -32602, "missing session_id or title"));
            return;
        };
        match self
            .sessions
            .rename_session(&SessionId::from_string(s), title)
        {
            Ok(found) => self.send(ok_response(req.id, json!({"found": found}))),
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }

    pub(super) fn session_pin(&self, req: RpcRequest) {
        let Some(s) = req.params.get("session_id").and_then(|v| v.as_str()) else {
            self.send(err_response(req.id, -32602, "missing session_id"));
            return;
        };
        let pinned = req
            .params
            .get("pinned")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        match self
            .sessions
            .set_session_pinned(&SessionId::from_string(s), pinned)
        {
            Ok(found) => self.send(ok_response(
                req.id,
                json!({"found": found, "pinned": pinned}),
            )),
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }

    pub(super) fn session_archive(&self, req: RpcRequest) {
        let Some(s) = req.params.get("session_id").and_then(|v| v.as_str()) else {
            self.send(err_response(req.id, -32602, "missing session_id"));
            return;
        };
        let archived = req
            .params
            .get("archived")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        match self
            .sessions
            .set_session_archived(&SessionId::from_string(s), archived)
        {
            Ok(found) => self.send(ok_response(
                req.id,
                json!({"found": found, "archived": archived}),
            )),
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }

    pub(super) async fn session_delete(&self, req: RpcRequest) {
        let Some(s) = req.params.get("session_id").and_then(|v| v.as_str()) else {
            self.send(err_response(req.id, -32602, "missing session_id"));
            return;
        };
        // First out of memory: an open chat was gone over once more at the end,
        // and remembered after it had been deleted.
        self.sessions.forget_chats(&[s.to_owned()]).await;
        match self.sessions.delete_session(&SessionId::from_string(s)) {
            Ok(deleted) => self.send(ok_response(req.id, json!({"deleted": deleted}))),
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }

    /// One-shot backfill: names untitled sessions that hold a real exchange,
    /// reusing first-turn titling's model call. `limit` (default 50) caps model
    /// calls per sweep. Replies `{started: true}` IMMEDIATELY and runs the
    /// sweep detached: the dispatcher's read loop is serial, so awaiting up to
    /// `limit` model calls here queued every other request behind it (the
    /// desktop's settings froze on loaders). Each titled session is announced
    /// with `session.titled`, so callers watch events instead of the reply.
    pub(super) fn session_backfill_titles(&self, req: RpcRequest) {
        let limit = req
            .params
            .get("limit")
            .and_then(|v| v.as_u64())
            .unwrap_or(50) as usize;
        self.send(ok_response(
            req.id,
            json!({"started": true, "limit": limit}),
        ));
        let sessions = std::sync::Arc::clone(&self.sessions);
        tokio::spawn(async move {
            match sessions.backfill_titles(limit).await {
                Ok(report) => tracing::info!(
                    titled = report.titled,
                    skipped = report.skipped,
                    remaining = report.remaining,
                    "title backfill sweep finished"
                ),
                Err(error) => tracing::warn!(%error, "title backfill sweep failed"),
            }
        });
    }
}

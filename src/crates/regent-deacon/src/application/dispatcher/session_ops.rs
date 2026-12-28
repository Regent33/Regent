//! Session/turn lifecycle handlers: create/resume/list/search, the streamed
//! `prompt.submit` turn, interrupt, and approval response.

use super::Dispatcher;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use regent_kernel::SessionId;
use regent_kernel::contracts::questionnaire::QuestionnaireAnswer;
use serde_json::json;

#[path = "session_history.rs"]
mod history;
#[path = "import_ops.rs"]
mod import_ops;
#[path = "prefetch_ops.rs"]
mod prefetch;
#[path = "rewind_ops.rs"]
mod rewind;

impl Dispatcher {
    /// Additive capability negotiation: a client that can draw a question
    /// card says so once, and structured questions route to it instead of
    /// being flattened to numbered text. Absent → today's behavior. On resume
    /// too: an App that only reopened old chats never said so.
    fn declare_capabilities(&self, req: &RpcRequest) {
        if let Some(capabilities) = req.params.get("capabilities").and_then(|v| v.as_array()) {
            let names: Vec<String> = capabilities
                .iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect();
            self.sessions.declare_capabilities(&names);
        }
    }

    pub(super) async fn session_create(&self, req: RpcRequest) {
        self.declare_capabilities(&req);
        let conversation_key = req
            .params
            .get("conversation_key")
            .and_then(|value| value.as_str())
            .map(str::trim)
            .map(str::to_owned);
        if conversation_key
            .as_deref()
            .is_some_and(|key| key.is_empty() || key.len() > 256)
        {
            self.send(err_response(
                req.id,
                -32602,
                "conversation_key must be 1..=256 bytes",
            ));
            return;
        }
        // Optional workspace: the folder a Desktop coding session opened. Keyed
        // sessions are platform ingress and have no folder picker, so the two
        // are mutually exclusive rather than silently ignoring one.
        let workspace_param = req.params.get("workspace").and_then(|v| v.as_str());
        if workspace_param.is_some() && conversation_key.is_some() {
            self.send(err_response(
                req.id,
                -32602,
                "workspace is not supported together with conversation_key",
            ));
            return;
        }
        let workspace = match workspace_param {
            Some(raw) => match super::git_ops::resolve_workspace_path(raw) {
                Ok(path) => Some(path),
                Err(message) => {
                    self.send(err_response(req.id, -32602, message));
                    return;
                }
            },
            None => None,
        };
        let result = match conversation_key.as_deref() {
            Some(key) => self.sessions.ensure_keyed_session(key).await,
            None => self.sessions.create_session_with_workspace(workspace).await,
        };
        match result {
            Ok(id) => self.send(ok_response(req.id, json!({"session_id": id.to_string()}))),
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }

    pub(super) async fn session_resume(&self, req: RpcRequest) {
        self.declare_capabilities(&req);
        let Some(s) = req.params.get("session_id").and_then(|v| v.as_str()) else {
            self.send(err_response(req.id, -32602, "missing session_id"));
            return;
        };
        match self
            .sessions
            .resume_session(SessionId::from_string(s))
            .await
        {
            Ok(id) => self.send(ok_response(req.id, json!({"session_id": id.to_string()}))),
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }

    pub(super) fn session_list(&self, req: RpcRequest) {
        let limit = req
            .params
            .get("limit")
            .and_then(|v| v.as_u64())
            .unwrap_or(20) as usize;
        // Additive, defaults off, so no existing caller's results change:
        // `user_facing` drops the agent's own sessions (review/background/
        // delegate) and never-used rows SERVER-side. Measured 2026-07-30 — of
        // the 1,000 newest rows on a real store, 833 were internal, so a client
        // that filtered after fetching shipped 315 KB to render 167 rows.
        let user_facing = req
            .params
            .get("user_facing")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false);
        let listed = match user_facing {
            true => self.sessions.store_handle().list_chats(limit),
            false => self.sessions.store_handle().list_sessions(limit),
        };
        match listed {
            Ok(list) => {
                let store = self.sessions.store_handle();
                let items: Vec<_> = list
                    .iter()
                    .map(|m| {
                        // Not named yet, or the model that names chats failed.
                        let title = m.title.clone().or_else(|| {
                            let said = store.opening_words(&m.id).ok().flatten()?;
                            crate::application::session_manager::opening_title(&said)
                        });
                        json!({
                            "session_id": m.id, "source": m.source, "model": m.model,
                            "message_count": m.message_count, "started_at": m.started_at,
                            "last_activity_at": m.last_activity_at,
                            // Additive organization fields (M7): present but
                            // null/false for sessions that were never touched.
                            "title": title, "pinned": m.pinned, "archived": m.archived,
                        })
                    })
                    .collect();
                self.send(ok_response(req.id, json!(items)));
            }
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }

    pub(super) fn session_search(&self, req: RpcRequest) {
        let Some(query) = req.params.get("query").and_then(|v| v.as_str()) else {
            self.send(err_response(req.id, -32602, "missing query"));
            return;
        };
        let limit = req
            .params
            .get("limit")
            .and_then(|v| v.as_u64())
            .unwrap_or(20) as u32;
        // `user_facing`: the App's search over the person's own chats. Without
        // it, every message of every session, as the model searches.
        let own = req.params.get("user_facing").and_then(|v| v.as_bool());
        let found = if own == Some(true) {
            self.sessions.search_chats(query, limit)
        } else {
            self.sessions.search_sessions(query, limit)
        };
        match found {
            Ok(hits) => {
                let items: Vec<_> = hits
                    .iter()
                    .map(|h| {
                        json!({
                            "session_id": h.session_id, "role": h.role,
                            "snippet": h.snippet, "timestamp": h.timestamp,
                        })
                    })
                    .collect();
                self.send(ok_response(req.id, json!(items)));
            }
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }

    /// Submits a prompt and streams the turn: a `turn.started` notification,
    /// then (from a spawned task) `message.complete`/`turn.complete` (or
    /// `turn.interrupted`) followed by the final JSON-RPC response.
    pub(super) async fn turn_interrupt(&self, req: RpcRequest) {
        let Some(s) = req.params.get("session_id").and_then(|v| v.as_str()) else {
            self.send(err_response(req.id, -32602, "missing session_id"));
            return;
        };
        let cancelled = self.sessions.interrupt(&SessionId::from_string(s)).await;
        self.send(ok_response(req.id, json!({"cancelled": cancelled})));
    }

    pub(super) async fn approval_respond(&self, req: RpcRequest) {
        let Some(s) = req.params.get("session_id").and_then(|v| v.as_str()) else {
            self.send(err_response(req.id, -32602, "missing session_id"));
            return;
        };
        let approved = req
            .params
            .get("approved")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        // Additive: free text riding a denial — deny-reason or ask_user answer.
        let feedback = req
            .params
            .get("feedback")
            .and_then(|v| v.as_str())
            .map(str::to_owned);
        let resolved = self
            .sessions
            .resolve_approval(&SessionId::from_string(s), approved, feedback)
            .await;
        self.send(ok_response(req.id, json!({"resolved": resolved})));
    }

    /// `question.respond {session_id, answer}` — hand a typed questionnaire
    /// answer to the waiting turn. A malformed answer is -32602 rather than a
    /// silent skip: the surface can re-render its card, whereas a swallowed
    /// error would leave the user staring at a form that does nothing.
    /// `{"resolved": false}` means nothing was pending — a double submit, or
    /// a card answered after it timed out.
    pub(super) async fn question_respond(&self, req: RpcRequest) {
        let Some(s) = req.params.get("session_id").and_then(|v| v.as_str()) else {
            self.send(err_response(req.id, -32602, "missing session_id"));
            return;
        };
        let Some(raw) = req.params.get("answer") else {
            self.send(err_response(req.id, -32602, "missing answer"));
            return;
        };
        let answer: QuestionnaireAnswer = match serde_json::from_value(raw.clone()) {
            Ok(answer) => answer,
            Err(error) => {
                self.send(err_response(
                    req.id,
                    -32602,
                    format!("malformed answer: {error}"),
                ));
                return;
            }
        };
        let resolved = self
            .sessions
            .resolve_question(&SessionId::from_string(s), answer)
            .await;
        self.send(ok_response(req.id, json!({"resolved": resolved})));
    }
}

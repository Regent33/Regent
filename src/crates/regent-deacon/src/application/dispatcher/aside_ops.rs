//! `session.aside {session_id, text}` → `{answer}`: the CLI's `/btw`. Owner-only,
//! like `prompt.submit`. Detached: the model call must never hold the
//! dispatcher, and it is meant to run while the session's turn does.

use super::Dispatcher;
use super::prompt_ops::humanize_turn_error;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use regent_kernel::SessionId;
use serde_json::{Value, json};
use std::sync::Arc;

/// A side question longer than this is a prompt, not an aside.
const MAX_QUESTION_CHARS: usize = 2_000;

impl Dispatcher {
    pub(super) fn session_aside(&self, req: RpcRequest) {
        let text = |key: &str| req.params.get(key).and_then(Value::as_str).map(str::trim);
        let (Some(sid), Some(question)) = (text("session_id"), text("text")) else {
            self.send(err_response(req.id, -32602, "missing session_id or text"));
            return;
        };
        if question.is_empty() || question.chars().count() > MAX_QUESTION_CHARS {
            let why = format!("text must be 1 to {MAX_QUESTION_CHARS} characters");
            self.send(err_response(req.id, -32602, why));
            return;
        }
        let (sid, question) = (SessionId::from_string(sid.to_owned()), question.to_owned());
        let (sessions, out_tx) = (Arc::clone(&self.sessions), self.out_tx.clone());
        tokio::spawn(async move {
            let reply = match sessions.aside(&sid, &question).await {
                Ok(answer) => ok_response(req.id, json!({ "answer": answer })),
                Err(error) => err_response(req.id, -32000, humanize_turn_error(&error.to_string())),
            };
            if let Ok(line) = serde_json::to_string(&reply) {
                out_tx.send(line).ok();
            }
        });
    }
}

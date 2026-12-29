//! `session.rewind {session_id, turns? | message_id?}`: drop a session's last
//! turns (the CLI's `/undo` and `/retry`), or go back to one message (the
//! App's Edit and Try again; the id is `session.history`'s). Owner-only: the agent never rewrites the
//! history it is being judged on.

use super::super::Dispatcher;
use crate::application::session_manager::Rewind;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use regent_agent::Back;
use regent_kernel::SessionId;
use serde_json::{Value, json};
use std::sync::Arc;

/// At most this many turns in one go.
const MAX_TURNS: u64 = 50;

impl Dispatcher {
    pub(in crate::application::dispatcher) fn session_rewind(&self, req: RpcRequest) {
        let Some(sid) = req.params.get("session_id").and_then(Value::as_str) else {
            self.send(err_response(req.id, -32602, "missing session_id"));
            return;
        };
        let turns = req.params.get("turns").and_then(Value::as_u64).unwrap_or(1);
        let id = req.params.get("message_id").and_then(Value::as_i64);
        let words = req.params.get("newest").and_then(Value::as_str);
        let back = match (id, words) {
            (Some(id), _) => Back::To(id),
            (None, Some(words)) => Back::Newest(words.to_owned()),
            (None, None) => Back::Turns(turns.clamp(1, MAX_TURNS) as usize),
        };
        let sid = SessionId::from_string(sid.to_owned());
        let (sessions, out_tx) = (Arc::clone(&self.sessions), self.out_tx.clone());
        // Detached, like every handler that reaches into a session: the store
        // write must never hold the dispatcher.
        tokio::spawn(async move {
            let reply = match sessions.rewind(&sid, back).await {
                Ok(Rewind::Done(text)) => {
                    ok_response(req.id, json!({"removed": true, "text": text}))
                }
                Ok(Rewind::NoSuchTurn) => ok_response(req.id, json!({"removed": false})),
                Ok(Rewind::Busy) => {
                    err_response(req.id, -32000, "a turn is running; stop it first")
                }
                Err(e) => err_response(req.id, -32000, e.to_string()),
            };
            if let Ok(line) = serde_json::to_string(&reply) {
                out_tx.send(line).ok();
            }
        });
    }
}

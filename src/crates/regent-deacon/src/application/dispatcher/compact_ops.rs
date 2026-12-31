//! `session.compact {session_id}`: the button "Compact" and `/compact`. Owner-only,
//! as it costs a call to the model.

use super::Dispatcher;
use crate::application::session_manager::Compacted;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use regent_kernel::SessionId;
use serde_json::{Value, json};
use std::sync::Arc;

impl Dispatcher {
    pub(super) fn session_compact(&self, req: RpcRequest) {
        let Some(sid) = req.params.get("session_id").and_then(Value::as_str) else {
            self.send(err_response(req.id, -32602, "missing session_id"));
            return;
        };
        let sid = SessionId::from_string(sid);
        let (sessions, out_tx) = (Arc::clone(&self.sessions), self.out_tx.clone());
        // Detached: the model writes the summary, and the dispatcher goes on.
        tokio::spawn(async move {
            let reply = match sessions.compact(&sid).await {
                Ok(Compacted::Done(before, after, goes_on)) => ok_response(
                    req.id,
                    json!({
                        "compacted": true, "before": before, "after": after,
                        "session_id": goes_on.as_str(),
                    }),
                ),
                Ok(Compacted::Nothing) => ok_response(req.id, json!({"compacted": false})),
                Ok(Compacted::Busy) => err_response(
                    req.id,
                    -32000,
                    "an answer is running; compact it after that",
                ),
                Err(e) => err_response(req.id, -32000, e.to_string()),
            };
            if let Ok(line) = serde_json::to_string(&reply) {
                out_tx.send(line).ok();
            }
        });
    }
}

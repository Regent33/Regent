//! `session.prefetch`: run one read-only tool for a session's next turn.
//! Regent anywhere reads the screen while its key is still held, so the
//! question's first model call already has it. Answers at once; the read runs
//! in the background (a long handler must never block the dispatcher).

use super::super::Dispatcher;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use regent_kernel::SessionId;
use serde_json::{Value, json};
use std::sync::Arc;

impl Dispatcher {
    pub(in crate::application::dispatcher) fn session_prefetch(&self, req: RpcRequest) {
        let param = |key: &str| {
            req.params
                .get(key)
                .and_then(Value::as_str)
                .map(str::to_owned)
        };
        let (Some(sid), Some(tool)) = (param("session_id"), param("tool")) else {
            self.send(err_response(req.id, -32602, "missing session_id or tool"));
            return;
        };
        let args = req.params.get("args").cloned().unwrap_or_else(|| json!({}));
        // Checked here too, so a caller hears "no" instead of a silent skip.
        if !regent_tools::is_read_only(&tool, &args) {
            let message = format!("{tool} is not a read-only call code may make");
            self.send(err_response(req.id, -32602, message));
            return;
        }
        let sessions = Arc::clone(&self.sessions);
        tokio::spawn(async move {
            let sid = SessionId::from_string(sid);
            if sessions.prefetch(&sid, &tool, args).await != Some(true) {
                tracing::debug!(tool, "prefetch skipped: no such session or refused");
            }
        });
        self.send(ok_response(req.id, json!({"started": true})));
    }
}

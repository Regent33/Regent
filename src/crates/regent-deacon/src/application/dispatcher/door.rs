//! The door for a client's requests.

use super::Dispatcher;
use crate::domain::entities::{RpcRequest, err_response};
use serde::Deserialize;
use serde_json::Value;
use std::sync::Arc;

/// Requests that wait for a server elsewhere, a download or a whole folder.
/// (Turns, jobs and git step aside by themselves.)
const SLOW: &[&str] = &[
    "gateway.status",
    "gateway.set",
    "mcp.connect",
    "mcp.authorize",
    "mcp.finish",
    "mcp.credential",
    "mcp.disconnect",
    "mcp.remove",
    "sandbox.vm_setup",
    "sandbox.vm_remove",
    "sandbox.unlabel",
    "voice.ensure_models",
    "voice.test",
];

/// Requests that carry somebody's words on to a model, and where they are.
const WORDS_IN: &[&str] = &[
    "text", "task", "prompt", "brief", "question", "words", "goal",
];
const TO_A_MODEL: &[&str] = &[
    "code.plan",
    "code.start",
    "job.steer",
    "kanban.create",
    "kanban.edit",
    "kanban.tell",
    "mom.run",
    "prompt.submit",
    "session.aside",
    "session.steer",
    "turn.ahead",
    "turn.head_start",
    "turn.instant",
    "turn.record",
];

impl Dispatcher {
    /// A key the owner typed is taken out here, the one way in for every client,
    /// before a chat, a log or a model has it.
    pub(super) fn keep_keys_back(&self, req: &mut RpcRequest) {
        if !TO_A_MODEL.contains(&req.method.as_str()) {
            return;
        }
        for field in WORDS_IN {
            if let Some(Value::String(words)) = req.params.get_mut(*field) {
                *words = regent_tools::infra::key_tool::keep_keys_back(words);
            }
        }
    }

    /// One line from a client. One that can't be read is answered too, or the
    /// client waits for ever: half an emoji in a message was enough.
    pub async fn accept_line(self: &Arc<Self>, line: &str) {
        #[derive(Deserialize)]
        struct Asked {
            id: Option<Value>,
        }
        let error = match serde_json::from_str(line) {
            Ok(request) => return self.accept(request).await,
            Err(error) => error,
        };
        // Without the line: it holds their words.
        tracing::warn!(%error, "malformed JSON-RPC request");
        if let Ok(Asked { id: Some(id) }) = serde_json::from_str(line) {
            let words = "Regent couldn't read that message. Please write it again.";
            self.send(err_response(Some(id), -32602, words));
        }
    }

    /// The door for a client's requests: one after the other, in order, but a
    /// slow one never holds up the rest. While a connector took its time, the
    /// App could show nothing and Stop did not get through.
    pub async fn accept(self: &Arc<Self>, req: RpcRequest) {
        if !SLOW.contains(&req.method.as_str()) {
            return self.handle(req).await;
        }
        let this = Arc::clone(self);
        tokio::spawn(async move { this.handle(req).await });
    }
}

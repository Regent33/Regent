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
    "answer", "body", "brief", "feedback", "goal", "prompt", "question", "task", "text", "title",
    "words",
];
const TO_A_MODEL: &[&str] = &[
    "approval.respond",
    "code.plan",
    "code.start",
    "job.steer",
    "kanban.create",
    "kanban.edit",
    "kanban.tell",
    "mom.run",
    "prompt.submit",
    "question.respond",
    "session.aside",
    "session.steer",
    "turn.ahead",
    "turn.head_start",
    "turn.instant",
    "turn.record",
];

/// A key the owner typed is taken out here, the one way in for every client,
/// before a chat, a log or a model has it.
pub(super) fn without_keys(method: &str, params: &mut Value) {
    fn each(words: &mut Value) {
        match words {
            Value::String(text) => *text = regent_tools::infra::key_tool::keep_keys_back(text),
            // An answer to a card: what they typed is in `text`. All else is the
            // card's own numbers, and those look like keys.
            Value::Array(all) => (all.iter_mut())
                .filter(|part| !part.is_string())
                .for_each(each),
            Value::Object(all) => {
                for name in ["answers", "text"] {
                    all.get_mut(name).into_iter().for_each(each);
                }
            }
            _ => {}
        }
    }
    if TO_A_MODEL.contains(&method) {
        let fields = WORDS_IN.iter();
        fields.for_each(|field| params.get_mut(*field).into_iter().for_each(each));
    }
}

impl Dispatcher {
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Regent asks "What is your key?", and that is where people type it.
    #[test]
    fn a_key_is_kept_back_wherever_it_is_typed() {
        let key = "ntn_a1b2c3d4e5f6g7h8i9j0";
        let words = format!("it is {key}");
        for (method, params) in [
            ("prompt.submit", json!({"session_id": "s", "text": words})),
            (
                "question.respond",
                json!({"session_id": "s", "answer": {"questionnaire_id": "q",
                    "answers": [["one", {"kind": "text", "text": words}]]}}),
            ),
            (
                "approval.respond",
                json!({"session_id": "s", "approved": false, "feedback": words}),
            ),
            ("kanban.create", json!({"title": words, "body": words})),
        ] {
            let mut kept = params.clone();
            without_keys(method, &mut kept);
            assert!(!kept.to_string().contains(key), "{method}: {kept}");
            assert!(kept.to_string().contains("Regent kept it"), "{method}");
        }
        // A card's own number looks like a key, and so every Allow and Deny of a
        // call was lost (owner, 2026-12-31). Only what they typed is looked at.
        let id = "approve-3f2a9c1d7e4b4a6f8d5c1b2e9f0a7d3c";
        let answer = json!({"session_id": "s", "answer": {"questionnaire_id": id, "cancelled": false,
            "answers": [[id, {"kind": "selected", "option_ids": [id]}]]}});
        let mut same = answer.clone();
        without_keys("question.respond", &mut same);
        assert_eq!(same, answer);
        // Settings are where a key belongs.
        let mut saved = json!({"key": "TAVILY_API_KEY", "value": key, "text": key});
        without_keys("env.set", &mut saved);
        assert_eq!(saved["value"], key);
        assert_eq!(saved["text"], key);
    }
}

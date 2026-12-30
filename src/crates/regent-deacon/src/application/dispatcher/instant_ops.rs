//! `turn.instant {session_id, text}` → `{done: "Scrolled down." | null}`: act
//! on a spoken command with no model call. Null: nothing happened, send the
//! words as a prompt. `turn.ahead` takes the same and returns `{done, again}`:
//! `text` is the words so far of someone still talking, and `again` says that
//! asking once more, with more of them, can help. `turn.head_start {.., id}` →
//! `{asked}` sends what may be their last words to the model: the answer comes
//! as `turn.words {id, text}` and `turn.words {id, last: true}`, to make ready
//! and not to say; it is the turn's once `prompt.submit` has the same words.
//! `turn.record {.., reply}` → `{recorded}`: a live voice model heard `text`
//! and answered `reply` by itself; the conversation keeps both.
//! All are owner-only like `prompt.submit`, and detached like it.

use super::Dispatcher;
use crate::domain::entities::{RpcNotification, RpcRequest, err_response, ok_response};
use regent_kernel::SessionId;
use serde_json::{Value, json};
use std::sync::Arc;

impl Dispatcher {
    pub(super) fn turn_head_start(&self, req: RpcRequest) {
        let text = |key: &str| {
            let value = req.params.get(key).and_then(Value::as_str);
            value.map(str::to_owned)
        };
        let id = req.params.get("id").and_then(Value::as_u64);
        let (Some(sid), Some(said), Some(id)) = (text("session_id"), text("text"), id) else {
            self.send(err_response(
                req.id,
                -32602,
                "missing session_id, text or id",
            ));
            return;
        };
        let (sessions, out_tx) = (Arc::clone(&self.sessions), self.out_tx.clone());
        tokio::spawn(async move {
            let (words, session) = (out_tx.clone(), sid.clone());
            let heard = Arc::new(move |word: Option<&str>| {
                let params = match word {
                    Some(word) => json!({ "session_id": session, "id": id, "text": word }),
                    None => json!({ "session_id": session, "id": id, "last": true }),
                };
                let note = RpcNotification::new("turn.words", params);
                if let Ok(line) = serde_json::to_string(&note) {
                    words.send(line).ok();
                }
            });
            let sid = SessionId::from_string(sid);
            let asked = sessions.head_start(&sid, &said, heard).await;
            let reply = ok_response(req.id, json!({ "asked": asked }));
            if let Ok(line) = serde_json::to_string(&reply) {
                out_tx.send(line).ok();
            }
        });
    }

    pub(super) fn turn_record(&self, req: RpcRequest) {
        let text = |key: &str| {
            let value = req.params.get(key).and_then(Value::as_str);
            value.map(str::to_owned).filter(|v| !v.trim().is_empty())
        };
        let (Some(sid), Some(said), Some(reply)) =
            (text("session_id"), text("text"), text("reply"))
        else {
            let missing = "missing session_id, text or reply";
            return self.send(err_response(req.id, -32602, missing));
        };
        let (sessions, out_tx) = (Arc::clone(&self.sessions), self.out_tx.clone());
        tokio::spawn(async move {
            let sid = SessionId::from_string(sid);
            let done = sessions.record(&sid, &said, &reply);
            let line = match done.await {
                Ok(()) => ok_response(req.id, json!({ "recorded": true })),
                Err(error) => err_response(req.id, -32000, error.to_string()),
            };
            if let Ok(line) = serde_json::to_string(&line) {
                out_tx.send(line).ok();
            }
        });
    }

    pub(super) fn turn_instant(&self, req: RpcRequest) {
        let text = |key: &str| {
            let value = req.params.get(key).and_then(Value::as_str);
            value.map(str::to_owned)
        };
        let (Some(sid), Some(heard)) = (text("session_id"), text("text")) else {
            self.send(err_response(req.id, -32602, "missing session_id or text"));
            return;
        };
        let (sessions, out_tx) = (Arc::clone(&self.sessions), self.out_tx.clone());
        tokio::spawn(async move {
            let sid = SessionId::from_string(sid);
            let result = if req.method == "turn.ahead" {
                let (done, again) = sessions.ahead(&sid, &heard).await;
                json!({ "done": done, "again": again })
            } else {
                json!({ "done": sessions.instant(&sid, &heard).await })
            };
            if let Ok(line) = serde_json::to_string(&ok_response(req.id, result)) {
                out_tx.send(line).ok();
            }
        });
    }
}

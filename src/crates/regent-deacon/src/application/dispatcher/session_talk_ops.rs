//! Commands about a chat as a whole, all owner-only:
//! - `session.steer {session_id, text}` → `{heard}`: the CLI's `/steer`;
//!   `heard: false` means no turn is running, so send it as a message. With
//!   `goal: true` it is `/subgoal`: also a part of the running goal, and
//!   `heard: false` means there is none.
//! - `session.branch {session_id}` → `{session_id, title}`: `/branch`.
//! - `session.files {session_id}` → `{changes: [{path, change}]}`: what
//!   `/rollback` would put back.
//! - `session.rollback {session_id}` → `{changes}`: puts it back.

use super::Dispatcher;
use crate::application::job_files::FileChange;
use crate::application::session_manager::SessionManager;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use regent_kernel::SessionId;
use serde_json::{Value, json};
use std::sync::Arc;

/// Longer than this is a new task, not a word in passing.
const MAX_STEER_CHARS: usize = 8_000;

impl Dispatcher {
    pub(super) fn session_talk(&self, req: RpcRequest) {
        let text = |key: &str| req.params.get(key).and_then(Value::as_str).map(str::trim);
        let Some(sid) = text("session_id") else {
            self.send(err_response(req.id, -32602, "missing session_id"));
            return;
        };
        let (sid, said) = (
            SessionId::from_string(sid.to_owned()),
            text("text").unwrap_or_default().to_owned(),
        );
        if req.method == "session.steer" && !(1..=MAX_STEER_CHARS).contains(&said.chars().count()) {
            let why = format!("text must be 1 to {MAX_STEER_CHARS} characters");
            self.send(err_response(req.id, -32602, why));
            return;
        }
        // One name, so the policy table and the agent's own list need no second.
        let to_goal = req.params["goal"] == true && req.method == "session.steer";
        let (sessions, out_tx) = (Arc::clone(&self.sessions), self.out_tx.clone());
        // Detached, like every handler that reaches into a session.
        tokio::spawn(async move {
            let method = if to_goal { "goal" } else { &*req.method };
            let reply = match talk(&sessions, method, &sid, &said).await {
                Ok(result) => ok_response(req.id, result),
                Err(why) => err_response(req.id, -32000, why),
            };
            if let Ok(line) = serde_json::to_string(&reply) {
                out_tx.send(line).ok();
            }
        });
    }
}

async fn talk(
    sessions: &SessionManager,
    method: &str,
    sid: &SessionId,
    said: &str,
) -> Result<Value, String> {
    let words = |error: crate::domain::errors::DeaconError| error.to_string();
    Ok(match method {
        "session.steer" => json!({ "heard": sessions.steer(sid, said).await.map_err(words)? }),
        "goal" => json!({ "heard": sessions.add_to_goal(sid, said).await.map_err(words)? }),
        "session.branch" => {
            let copy = sessions.branch(sid).map_err(words)?;
            json!({ "session_id": copy.id.to_string(), "title": copy.title })
        }
        "session.files" => changes(&sessions.turn_changes(sid).await.map_err(words)?),
        _ => changes(&sessions.roll_back(sid).await.map_err(words)??),
    })
}

fn changes(files: &[FileChange]) -> Value {
    let row = |f: &FileChange| json!({ "path": f.path, "change": f.change });
    json!({ "changes": files.iter().map(row).collect::<Vec<_>>() })
}

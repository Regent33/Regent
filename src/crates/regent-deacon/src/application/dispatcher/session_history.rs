//! Stored transcript and export queries; session lifecycle lives in session_ops.
use super::super::artifacts_ops::artifacts_root;
use super::Dispatcher;
use crate::application::session_manager::{code_detail, is_error, summarize};
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use regent_kernel::{Role, SessionId, split_cut_off};
use regent_store::StoredMessage;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

/// The calls of `rows` as their live events told them: what for, and how it
/// went. `within`: the steps of a coding task between two rows.
fn steps(
    rows: &[StoredMessage],
    within: &dyn Fn(i64, i64) -> Vec<Value>,
) -> HashMap<i64, Vec<Value>> {
    let of = |(at, m): (usize, &StoredMessage)| {
        // Its answers stand right behind it; some providers count their calls
        // from one again with every message.
        let answers = rows[at + 1..].iter();
        let answers = answers.take_while(|m| m.message.role == Role::Tool);
        let calls = m.message.tool_calls.iter().map(|call| {
            let its = |m: &&StoredMessage| m.message.tool_call_id.as_ref() == Some(&call.id);
            let answer = answers.clone().find(its);
            let said = answer.and_then(|m| m.message.content.as_deref());
            let args = serde_json::from_str(&call.arguments).unwrap_or_default();
            let mut step = json!({
                "id": call.id,
                "name": call.name,
                "args_detail": code_detail(&call.name, &args),
                "args_summary": summarize(&call.arguments),
                "is_error": said.is_some_and(is_error),
                "result_summary": said.map(summarize),
            });
            if call.name == "code_task" {
                step["steps"] = within(m.id, answer.map_or(i64::MAX, |m| m.id)).into();
            }
            step
        });
        (m.id, calls.collect())
    };
    rows.iter().enumerate().map(of).collect()
}

impl Dispatcher {
    /// Stored transcript for one session (user/assistant text rows only —
    /// tool plumbing stays internal). Additive API: `session.history`. With
    /// `after`, a row's number, it is `{tip, rows}`: the newest row's number and
    /// the rows after that one, or no rows while the newest is still `seen`.
    pub(in crate::application::dispatcher) fn session_history(&self, req: RpcRequest) {
        let Some(s) = req.params.get("session_id").and_then(|v| v.as_str()) else {
            self.send(err_response(req.id, -32602, "missing session_id"));
            return;
        };
        // An open chat asks every other second whether another engine added to it.
        let after = req.params.get("after").and_then(Value::as_i64);
        let tip = after.map(|_| {
            let chat = SessionId::from_string(s);
            self.sessions.newest_row(&chat).unwrap_or_default()
        });
        if let (Some(after), Some(tip)) = (after, tip)
            && (tip <= after || req.params.get("seen").and_then(Value::as_i64) == Some(tip))
        {
            return self.send(ok_response(req.id, json!({"tip": tip, "rows": null})));
        }
        match self.sessions.whole_chat(&SessionId::from_string(s)) {
            Ok(messages) => {
                let shown = self.sessions.shows_thinking();
                let made = super::super::made::by_message(&artifacts_root(), &messages);
                let store = self.sessions.store_handle();
                let coded = |after, before| {
                    let rows = store.work_between(&SessionId::from_string(s), after, before);
                    let rows = rows.unwrap_or_default();
                    let mut its = steps(&rows, &|_, _| Vec::new());
                    let its = rows.iter().filter_map(|m| its.remove(&m.id)).flatten();
                    // A session that got too long goes on with copies of its last rows.
                    let mut seen = HashSet::new();
                    its.filter(|step| seen.insert(step.to_string())).collect()
                };
                let steps = steps(&messages, &coded);
                let items: Vec<_> = messages
                    .iter()
                    .filter(|m| {
                        after.is_none_or(|after| m.id > after) && matches!(
                            m.message.role,
                            Role::User | Role::Assistant
                        ) && (m.message.content.as_deref().is_some_and(|c| !c.is_empty())
                            || !m.message.tool_calls.is_empty())
                            // Regent's own word to himself, not the user's.
                            && !m.message.content.as_deref().is_some_and(regent_agent::ends_a_turn)
                    })
                    .map(|m| {
                        let tools: Vec<&str> = m
                            .message
                            .tool_calls
                            .iter()
                            .map(|c| c.name.as_str())
                            .collect();
                        let text = m.message.content.as_deref().unwrap_or_default();
                        let cut = split_cut_off(text).filter(|_| m.message.role == Role::Assistant);
                        let stopped =
                            cut.map(|(_, by_user)| if by_user { "user" } else { "broke" });
                        json!({
                            "id": m.id,
                            "role": m.message.role.as_str(),
                            "text": cut.map_or(text, |(said, _)| said),
                            "stopped": stopped,
                            "reasoning": m.message.reasoning.as_ref().filter(|_| shown),
                            "reasoning_ms": m.message.reasoning_ms.filter(|_| shown),
                            "tool_calls": tools,
                            "tool_call_details": steps.get(&m.id),
                            "made": made.get(&m.id),
                            "timestamp": m.timestamp,
                        })
                    })
                    .collect();
                let all = match tip {
                    Some(tip) => json!({"tip": tip, "rows": items}),
                    None => json!(items),
                };
                self.send(ok_response(req.id, all));
            }
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }

    /// `session.export` — write the transcript as pretty JSON into
    /// `$REGENT_HOME/artifacts/exports/` and return `{path}`. The webview has
    /// no fs capability BY DESIGN (and a blob-anchor download silently no-ops
    /// in the embedded webview — the bug this replaces), so exports land where
    /// every artifact does and the app reveals the file.
    pub(in crate::application::dispatcher) fn session_export(&self, req: RpcRequest) {
        let Some(s) = req.params.get("session_id").and_then(|v| v.as_str()) else {
            self.send(err_response(req.id, -32602, "missing session_id"));
            return;
        };
        let sid = SessionId::from_string(s);
        let messages = match self.sessions.whole_chat(&sid) {
            Ok(m) => m,
            Err(e) => {
                self.send(err_response(req.id, -32000, e.to_string()));
                return;
            }
        };
        let title = self
            .sessions
            .store_handle()
            .session_meta(&sid)
            .ok()
            .and_then(|m| m.title);
        let items: Vec<_> = messages
            .iter()
            .map(|m| {
                json!({
                    "role": m.message.role.as_str(),
                    "text": m.message.content.as_deref().unwrap_or_default(),
                    "reasoning": m.message.reasoning,
                    "tool_calls": m.message.tool_calls.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(),
                    "timestamp": m.timestamp,
                })
            })
            .collect();
        let body = serde_json::to_string_pretty(&json!({
            "session_id": s,
            "title": title,
            "messages": items,
        }))
        .unwrap_or_default();
        // Filename: sanitized title (same single-component rules attachments
        // use) + a short id suffix so same-titled sessions never overwrite.
        let base = title
            .as_deref()
            .and_then(crate::application::dispatcher::attachment_ops::sanitize_component)
            .unwrap_or_else(|| "session".to_owned());
        let short: String = s
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .take(8)
            .collect();
        let dir = crate::application::http_serve::regent_home()
            .join("artifacts")
            .join("exports");
        let path = dir.join(format!("{base}-{short}.json"));
        if let Err(e) = std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&path, body)) {
            self.send(err_response(
                req.id,
                -32000,
                format!("export write failed: {e}"),
            ));
            return;
        }
        self.send(ok_response(
            req.id,
            json!({ "path": path.display().to_string() }),
        ));
    }
}

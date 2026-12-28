//! JSON-RPC line routing for the deacon's stdio stream — the pure demux
//! behind the agent brain.

use serde_json::{Value, json};

/// What one incoming JSON-RPC line means to the call loop. Streamed events
/// carry their `session_id` (empty when absent) so the call can ignore other
/// sessions' traffic — a detached background job or cron turn streaming
/// through the same deacon must not be spoken into the call.
#[derive(Debug, PartialEq)]
pub enum RpcEvent {
    /// A response to a request we sent, matched by id.
    Response(i64),
    /// A streamed reply fragment (`message.delta`): (session_id, text).
    Delta(String, String),
    /// An advisory, separate from reply text so a non-streamed answer still plays.
    Credit(String, String),
    /// The final assembled reply (`message.complete`) — used when the
    /// provider didn't stream: (session_id, reply).
    Reply(String, String),
    /// The turn ended (`turn.complete` / `turn.interrupted`):
    /// (session_id, error if any).
    End(String, Option<String>),
    /// The agent asked a structured question mid-turn (`question.request`):
    /// (session_id, the questionnaire). Forwarded onto the call's own stream
    /// so Butler can draw a tappable card WITHOUT closing the mic — the caller
    /// can still just answer out loud.
    Question(String, Value),
    /// Something the agent put on screen, forwarded as the App's own line:
    /// (session_id, `{"point": …}` from `point_at` or `{"media": …}` from
    /// `show_media`).
    Show(String, Value),
    /// Something this session wants to remember waits for the owner's yes
    /// (`memory.waiting`): session_id.
    Waiting(String),
    /// The answer to a request made ahead (`turn.words`): (its id, the next
    /// words). `None` = that was all of it.
    Words(u64, Option<String>),
    /// Anything else (notifications the call doesn't care about).
    Ignore,
}

/// Route one parsed JSON-RPC line.
#[must_use]
pub fn classify(msg: &Value) -> RpcEvent {
    if let Some(id) = msg.get("id").and_then(Value::as_i64)
        && (msg.get("result").is_some() || msg.get("error").is_some())
    {
        return RpcEvent::Response(id);
    }
    let params = msg.get("params").cloned().unwrap_or(Value::Null);
    let text = |key: &str| {
        params
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    match msg.get("method").and_then(Value::as_str) {
        Some("model.credit") => RpcEvent::Credit(text("session_id"), text("text")),
        Some("message.delta") => RpcEvent::Delta(text("session_id"), text("text")),
        Some("message.complete") => RpcEvent::Reply(text("session_id"), text("reply")),
        // Without a session it says that one was decided: nothing to ask.
        Some("memory.waiting") if !text("session_id").is_empty() => {
            RpcEvent::Waiting(text("session_id"))
        }
        Some("turn.words") => RpcEvent::Words(
            params.get("id").and_then(Value::as_u64).unwrap_or_default(),
            (params.get("last") != Some(&json!(true))).then(|| text("text")),
        ),
        Some("question.request") => RpcEvent::Question(
            text("session_id"),
            params.get("questionnaire").cloned().unwrap_or(Value::Null),
        ),
        Some("turn.complete" | "turn.interrupted") => RpcEvent::End(
            text("session_id"),
            params
                .get("error")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned),
        ),
        // Only a successful one, whose small result rides whole in the summary;
        // anything that doesn't parse is nothing to show, never an error.
        Some("tool.complete") if params.get("ok").and_then(Value::as_bool) == Some(true) => {
            let key = match text("tool").as_str() {
                "point_at" => "point",
                "show_media" => "media",
                _ => return RpcEvent::Ignore,
            };
            serde_json::from_str::<Value>(&text("result_summary"))
                .ok()
                .and_then(|v| v.get(key).cloned())
                .map_or(RpcEvent::Ignore, |shown| {
                    RpcEvent::Show(text("session_id"), json!({ key: shown }))
                })
        }
        _ => RpcEvent::Ignore,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn routes_every_line_kind_like_the_python_self_check() {
        let c = |v: Value| classify(&v);
        assert_eq!(
            c(json!({"jsonrpc": "2.0", "id": 1, "result": {"session_id": "s1"}})),
            RpcEvent::Response(1)
        );
        assert_eq!(
            c(json!({"jsonrpc": "2.0", "id": 2, "error": {"code": -1}})),
            RpcEvent::Response(2)
        );
        assert_eq!(
            c(json!({"method": "message.delta", "params": {"session_id": "s1", "text": "Hi"}})),
            RpcEvent::Delta("s1".into(), "Hi".into())
        );
        // No session_id (older deacon) → empty sid, still routed.
        assert_eq!(
            c(json!({"method": "message.delta", "params": {"text": "Hi"}})),
            RpcEvent::Delta(String::new(), "Hi".into())
        );
        assert_eq!(
            c(json!({"method": "message.complete", "params": {"reply": "Hi there"}})),
            RpcEvent::Reply(String::new(), "Hi there".into())
        );
        assert_eq!(
            c(json!({"method": "turn.complete", "params": {}})),
            RpcEvent::End(String::new(), None)
        );
        assert_eq!(
            c(json!({"method": "turn.interrupted", "params": {"error": "x"}})),
            RpcEvent::End(String::new(), Some("x".into()))
        );
        assert_eq!(
            c(json!({"method": "turn.started", "params": {}})),
            RpcEvent::Ignore
        );
        // Private: never spoken.
        assert_eq!(
            c(json!({"method": "thinking.delta", "params": {"text": "Hmm", "ms": 1}})),
            RpcEvent::Ignore
        );
    }

    #[test]
    fn a_request_with_id_but_no_result_is_not_a_response() {
        // The deacon echoes requests? No — but a method call WITH an id (our
        // own writes never come back) must not be misread as a response.
        let v = json!({"jsonrpc": "2.0", "id": 3, "method": "prompt.submit", "params": {}});
        assert_eq!(classify(&v), RpcEvent::Ignore);
    }

    /// What a tool put on screen becomes the App's own line; a failed one,
    /// another tool, or an unreadable summary is nothing.
    #[test]
    fn a_point_or_media_result_becomes_a_line_for_the_app() {
        let done = |tool: &str, ok: bool, summary: &str| {
            classify(&json!({"method": "tool.complete", "params": {
                "session_id": "s1", "tool": tool, "ok": ok, "result_summary": summary,
            }}))
        };
        let summary = r#"{"point":{"x":-450,"y":220,"label":"Export","via":"uia"}}"#;
        assert_eq!(
            done("point_at", true, summary),
            RpcEvent::Show(
                "s1".into(),
                json!({"point": {"x": -450, "y": 220, "label": "Export", "via": "uia"}})
            )
        );
        let picture = r#"{"media":{"kind":"image","url":"https://x.test/a.jpg"}}"#;
        assert_eq!(
            done("show_media", true, picture),
            RpcEvent::Show("s1".into(), serde_json::from_str(picture).unwrap())
        );
        assert_eq!(done("point_at", true, picture), RpcEvent::Ignore);
        assert_eq!(
            done("point_at", false, r#"{"error":"not shared"}"#),
            RpcEvent::Ignore
        );
        assert_eq!(done("read_file", true, summary), RpcEvent::Ignore);
        assert_eq!(
            done("point_at", true, "{\"point\": trunc…"),
            RpcEvent::Ignore
        );
    }
}

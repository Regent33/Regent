//! Session-scoped RPC surfaces: idle interrupt/approval, `context.budget`,
//! and the `model.changed` announcement. (Lifecycle + sandbox: sessions.rs.)

use crate::helpers::{ScriptedProvider, make_session_manager};
use serde_json::json;
use std::sync::Arc;
use tempfile::TempDir;

#[tokio::test]
async fn interrupt_returns_false_when_idle() {
    let dir = TempDir::new().unwrap();
    let provider = ScriptedProvider::with(vec![]);
    let (sm, _rx) = make_session_manager(&dir, provider);
    let sid = sm.create_session().await.unwrap();
    assert!(!sm.interrupt(&sid).await);
}

#[tokio::test]
async fn resolve_approval_returns_false_when_no_pending() {
    let dir = TempDir::new().unwrap();
    let provider = ScriptedProvider::with(vec![]);
    let (sm, _rx) = make_session_manager(&dir, provider);
    let sid = sm.create_session().await.unwrap();
    assert!(!sm.resolve_approval(&sid, true, None, None).await);
}

// SPL §3.4: `context.budget` returns the live prompt-composition breakdown —
// per-segment chars/est_tokens plus tier totals — for an open session, and a
// clean error for an unknown one.
#[tokio::test]
async fn context_budget_reports_tiers_for_an_open_session() {
    use regent_deacon::Dispatcher;
    use tokio::sync::mpsc::unbounded_channel;

    let dir = TempDir::new().unwrap();
    let provider = ScriptedProvider::with(vec![]);
    let (sm, _rx) = make_session_manager(&dir, provider);
    let sid = sm.create_session().await.unwrap();
    let (tx, mut out_rx) = unbounded_channel();
    let d = Dispatcher::new(Arc::clone(&sm), tx);

    d.handle(regent_deacon::RpcRequest {
        jsonrpc: "2.0".into(),
        method: "context.budget".into(),
        params: json!({"session_id": sid.to_string()}),
        id: Some(json!(1)),
    })
    .await;
    let v: serde_json::Value = serde_json::from_str(&out_rx.recv().await.unwrap()).unwrap();
    let r = &v["result"];
    assert!(r["tier0"]["chars"].as_u64().unwrap() > 0, "{r}");
    assert!(r["tool_defs"]["chars"].as_u64().unwrap() > 0);
    let segments = r["segments"].as_array().unwrap();
    assert!(
        segments.iter().any(|s| s["name"] == "system_prompt"),
        "{segments:?}"
    );
    assert!(segments.iter().all(|s| s["est_tokens"].is_u64()));

    d.handle(regent_deacon::RpcRequest {
        jsonrpc: "2.0".into(),
        method: "context.budget".into(),
        params: json!({"session_id": "nope"}),
        id: Some(json!(2)),
    })
    .await;
    let v: serde_json::Value = serde_json::from_str(&out_rx.recv().await.unwrap()).unwrap();
    assert!(
        v["error"]["message"]
            .as_str()
            .unwrap()
            .contains("unknown session")
    );
}

// Applying a model switch announces itself: `set_model` (model.set, and the
// Model page's primary-apply which re-points the active model through it)
// emits `model.changed` so the composer pill and status bar update live.
#[tokio::test]
async fn set_model_emits_model_changed() {
    let dir = TempDir::new().unwrap();
    let provider = ScriptedProvider::with(vec![]);
    let (sm, mut rx) = make_session_manager(&dir, provider);
    sm.set_model("nvidia/z-ai/glm-5.2");
    assert_eq!(sm.model(), "nvidia/z-ai/glm-5.2");
    let v: serde_json::Value = serde_json::from_str(&rx.recv().await.unwrap()).unwrap();
    assert_eq!(v["method"], "model.changed");
    assert_eq!(v["params"]["model"], "nvidia/z-ai/glm-5.2");
}

// Regent anywhere's look-ahead: `session.prefetch` takes only allowlisted
// reads, answers at once, and the read lands on the session's next turn.
#[tokio::test]
async fn prefetch_runs_only_reads_for_an_open_session() {
    use regent_deacon::Dispatcher;
    use tokio::sync::mpsc::unbounded_channel;

    let dir = TempDir::new().unwrap();
    let (sm, _rx) = make_session_manager(&dir, ScriptedProvider::with(vec![]));
    let sid = sm.create_session().await.unwrap();
    let (tx, mut out_rx) = unbounded_channel();
    let d = Dispatcher::new(Arc::clone(&sm), tx);
    let mut ask = async |tool: &str, args: serde_json::Value| {
        d.handle(regent_deacon::RpcRequest {
            jsonrpc: "2.0".into(),
            method: "session.prefetch".into(),
            params: json!({"session_id": sid.to_string(), "tool": tool, "args": args}),
            id: Some(json!(1)),
        })
        .await;
        serde_json::from_str::<serde_json::Value>(&out_rx.recv().await.unwrap()).unwrap()
    };
    let refused = ask("write_file", json!({"path": "a", "content": "b"})).await;
    assert!(
        refused["error"]["message"]
            .as_str()
            .unwrap()
            .contains("read-only"),
        "{refused}"
    );
    let started = ask("current_time", json!({})).await;
    assert_eq!(started["result"]["started"], true, "{started}");

    assert_eq!(
        sm.prefetch(&sid, "current_time", json!({})).await,
        Some(true)
    );
    assert_eq!(
        sm.prefetch(&sid, "terminal", json!({"command": "dir"}))
            .await,
        Some(false)
    );
    let unknown = regent_kernel::SessionId::from_string("nope".to_owned());
    assert_eq!(sm.prefetch(&unknown, "current_time", json!({})).await, None);
}

// `/undo` and `/retry`: `session.rewind` drops the last turns and hands back
// the first one's words; asking for more turns than there are changes nothing.
#[tokio::test]
async fn rewind_drops_the_last_turns_over_rpc() {
    use regent_deacon::Dispatcher;
    use tokio::sync::mpsc::unbounded_channel;

    let dir = TempDir::new().unwrap();
    let replies = ["re one", "re two", "re three"]
        .map(ScriptedProvider::text_reply)
        .to_vec();
    let (sm, _rx) = make_session_manager(&dir, ScriptedProvider::with(replies));
    let sid = sm.create_session().await.unwrap();
    for text in ["one", "two", "three"] {
        sm.run_turn(&sid, text).await.unwrap();
    }
    let (tx, mut out_rx) = unbounded_channel();
    let d = Dispatcher::new(Arc::clone(&sm), tx);
    let mut ask = async |method: &str, more: serde_json::Value| {
        let mut params = json!({"session_id": sid.to_string()});
        params
            .as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        d.handle(regent_deacon::RpcRequest {
            jsonrpc: "2.0".into(),
            method: method.into(),
            params,
            id: Some(json!(1)),
        })
        .await;
        serde_json::from_str::<serde_json::Value>(&out_rx.recv().await.unwrap()).unwrap()
    };

    let too_many = ask("session.rewind", json!({"turns": 5})).await;
    assert_eq!(too_many["result"]["removed"], false, "{too_many}");
    let undone = ask("session.rewind", json!({"turns": 1})).await;
    assert_eq!(undone["result"]["removed"], true, "{undone}");
    assert!(
        undone["result"]["text"].as_str().unwrap().contains("three"),
        "{undone}"
    );

    // No model named this chat: it goes by its first words.
    let listed = ask("session.list", json!({"user_facing": true})).await;
    assert_eq!(listed["result"][0]["title"], "one", "{listed}");
    let found = ask(
        "session.search",
        json!({"query": "tw", "user_facing": true}),
    )
    .await;
    assert_eq!(found["result"][0]["snippet"], ">>>two<<<", "{found}");

    // The App names the message, by the id its history gave.
    let rows = ask("session.history", json!({})).await;
    let first = rows["result"][0]["id"].clone();
    let undone = ask("session.rewind", json!({"message_id": first})).await;
    assert_eq!(undone["result"]["text"], "one", "{undone}");
    let rows = ask("session.history", json!({})).await;
    assert_eq!(rows["result"], json!([]), "{rows}");

    // Stopped half-way: the words that were read, and who stopped them. The
    // user's own message is never cut, whatever it ends with.
    let store = regent_store::Store::open(&dir.path().join("state.db")).unwrap();
    let half = "Once upon a time\n\n(stopped here: the user interrupted me)";
    let said = regent_kernel::ChatMessage::user(half);
    store.append_message(&sid, &said, None, None).unwrap();
    let half = regent_kernel::ChatMessage::assistant(Some(half.into()), Vec::new());
    store.append_message(&sid, &half, None, None).unwrap();
    let rows = ask("session.history", json!({})).await;
    assert_eq!(rows["result"][1]["text"], "Once upon a time", "{rows}");
    assert_eq!(rows["result"][1]["stopped"], "user", "{rows}");
    assert_eq!(rows["result"][0]["stopped"], json!(null), "{rows}");
    assert_ne!(rows["result"][0]["text"], "Once upon a time", "{rows}");
}

//! A call has an engine of its own. What it adds to a chat that is open in the App
//! or the terminal came only after a restart (owner, 2026-12-31).

use crate::helpers::{ScriptedProvider, make_session_manager};
use regent_deacon::{Dispatcher, RpcRequest, SessionManager};
use serde_json::{Value, json};
use std::sync::Arc;
use tempfile::TempDir;
use tokio::sync::mpsc::unbounded_channel;

async fn ask(sm: &Arc<SessionManager>, params: Value) -> Value {
    let (tx, mut heard) = unbounded_channel();
    let request = RpcRequest {
        jsonrpc: "2.0".into(),
        method: "session.history".into(),
        params,
        id: Some(json!(1)),
    };
    Dispatcher::new(Arc::clone(sm), tx).handle(request).await;
    let reply: Value = serde_json::from_str(&heard.recv().await.unwrap()).unwrap();
    reply["result"].clone()
}

#[tokio::test]
async fn the_app_s_engine_sees_what_a_call_s_engine_adds() {
    let dir = TempDir::new().unwrap();
    let says = |words: &str| ScriptedProvider::with(vec![ScriptedProvider::text_reply(words)]);
    let (call, _rx) = make_session_manager(&dir, says("the wings are wider"));
    let (app, _rx2) = make_session_manager(&dir, says("never asked"));
    let chat = call.create_session().await.unwrap();
    let id = chat.as_str();

    // Only where the chat stands now.
    let now = ask(&app, json!({"session_id": id, "after": i64::MAX})).await;
    assert!(now["rows"].is_null(), "{now}");
    let before = now["tip"].as_i64().unwrap();

    call.run_turn(&chat, "make the wings wider").await.unwrap();
    let after = ask(
        &app,
        json!({"session_id": id, "after": before, "seen": before}),
    )
    .await;
    let rows = after["rows"].as_array().unwrap();
    assert_eq!(rows[0]["text"], "make the wings wider");
    assert_eq!(rows[1]["text"], "the wings are wider");
    let tip = after["tip"].as_i64().unwrap();
    assert!(tip > before);

    // Nothing came since, so nothing is read again.
    let still = ask(
        &app,
        json!({"session_id": id, "after": before, "seen": tip}),
    )
    .await;
    assert_eq!(still, json!({"tip": tip, "rows": null}));
    // Without `after` it is the whole list, as before.
    assert_eq!(
        ask(&app, json!({"session_id": id}))
            .await
            .as_array()
            .unwrap()
            .len(),
        2
    );
}

//! `turn.record`: a live voice model heard the owner and answered by itself.
//! The conversation keeps both, so the next request knows them.

use crate::helpers::{ScriptedProvider, make_session_manager};
use regent_deacon::{Dispatcher, RpcRequest};
use serde_json::{Value, json};
use std::sync::Arc;
use tempfile::TempDir;
use tokio::sync::mpsc::unbounded_channel;

#[tokio::test]
async fn what_a_live_model_answered_joins_the_conversation() {
    let dir = TempDir::new().unwrap();
    let title = vec![ScriptedProvider::text_reply("Tides explained")];
    let (sm, _rx) = make_session_manager(&dir, ScriptedProvider::with(title));
    let sid = sm.create_session().await.unwrap().to_string();
    let (tx, mut out) = unbounded_channel();
    let d = Dispatcher::new(Arc::clone(&sm), tx);
    let mut ask = async |method: &str, params: Value| {
        let request = RpcRequest {
            jsonrpc: "2.0".into(),
            method: method.into(),
            params,
            id: Some(json!(method)),
        };
        d.handle(request).await;
        loop {
            let line: Value = serde_json::from_str(&out.recv().await.unwrap()).unwrap();
            if line["id"] == method {
                return line;
            }
        }
    };
    let exchange = json!({"session_id": sid, "text": "Why are there tides?", "reply": "The moon."});
    let reply = ask("turn.record", exchange).await;
    assert_eq!(reply["result"], json!({"recorded": true}), "{reply}");
    let kept = ask("session.history", json!({"session_id": sid})).await;
    let kept = kept["result"].to_string();
    assert!(kept.contains("Why are there tides?") && kept.contains("The moon."));

    let half = json!({"session_id": sid, "text": "Why?", "reply": " "});
    let reply = ask("turn.record", half).await;
    assert_eq!(reply["error"]["code"], -32602, "{reply}");
    let reply = ask(
        "turn.record",
        json!({"session_id": "nope", "text": "a", "reply": "b"}),
    )
    .await;
    assert!(reply["error"].is_object(), "{reply}");
}

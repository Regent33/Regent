//! `turn.instant`: a spoken command that needs no model. These tests never
//! turn computer use on, so nothing here can move the real screen; the acting
//! half is `regent-agent`'s `agent_loop/commands.rs`.

use crate::helpers::{ScriptedProvider, make_session_manager};
use regent_deacon::{Dispatcher, RpcRequest};
use serde_json::{Value, json};
use std::sync::Arc;
use tempfile::TempDir;
use tokio::sync::mpsc::unbounded_channel;

#[tokio::test]
async fn words_it_can_not_act_on_are_left_to_the_model() {
    let dir = TempDir::new().unwrap();
    let (sm, _rx) = make_session_manager(&dir, ScriptedProvider::with(vec![]));
    let sid = sm.create_session().await.unwrap().to_string();
    let (tx, mut out) = unbounded_channel();
    let d = Dispatcher::new(Arc::clone(&sm), tx);
    let mut ask = async |method: &str, params: Value| {
        let request = RpcRequest {
            jsonrpc: "2.0".into(),
            method: method.into(),
            params,
            id: Some(json!(1)),
        };
        d.handle(request).await;
        serde_json::from_str::<Value>(&out.recv().await.unwrap()).unwrap()
    };
    // Computer use is off here, so even a command is not one.
    for text in ["Why is the sky blue?", "scroll down"] {
        let words = json!({"session_id": sid, "text": text});
        let reply = ask("turn.instant", words).await;
        assert_eq!(reply["result"], json!({"done": null}), "{text}: {reply}");
    }
    let words = json!({"session_id": sid, "text": "Open Notepad and type hello"});
    let reply = ask("turn.ahead", words).await;
    let nothing = json!({"done": false, "again": false});
    assert_eq!(reply["result"], nothing, "{reply}");
    let reply = ask(
        "turn.instant",
        json!({"session_id": "nope", "text": "scroll down"}),
    )
    .await;
    assert_eq!(reply["result"]["done"], Value::Null, "{reply}");
    for method in ["turn.instant", "turn.ahead"] {
        let reply = ask(method, json!({"session_id": sid})).await;
        assert_eq!(reply["error"]["code"], -32602, "{reply}");
    }
}

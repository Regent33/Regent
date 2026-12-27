//! `keys.migrations` / `keys.move` through the real dispatcher: owner-only, and
//! a pair that is not on the list is refused before anything is written. The
//! list and move rules themselves are unit-tested beside the module, against a
//! fake environment (no process env, no real home).

use crate::helpers::{ScriptedProvider, make_session_manager};
use regent_deacon::{Dispatcher, RpcRequest};
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::sync::mpsc::unbounded_channel;

#[tokio::test]
async fn the_agent_cannot_list_or_move_keys() {
    let dir = TempDir::new().unwrap();
    let (sm, _rx) = make_session_manager(&dir, ScriptedProvider::with(vec![]));
    sm.install_admin(regent_deacon::AdminDeps::default());
    for method in ["keys.migrations", "keys.move"] {
        let err = sm
            .run_admin_command(method, json!({"from": "A", "to": "B"}), false)
            .await
            .unwrap_err();
        assert!(err.contains("owner-only"), "{method}: {err}");
    }
}

async fn call(
    d: &Dispatcher,
    rx: &mut tokio::sync::mpsc::UnboundedReceiver<String>,
    m: &str,
    p: Value,
) -> Value {
    d.handle(RpcRequest {
        jsonrpc: "2.0".into(),
        method: m.into(),
        params: p,
        id: Some(json!(1)),
    })
    .await;
    serde_json::from_str(&rx.recv().await.unwrap()).unwrap()
}

#[tokio::test]
async fn a_move_outside_the_list_is_invalid_params_and_the_list_is_an_array() {
    let dir = TempDir::new().unwrap();
    let (sm, _rx) = make_session_manager(&dir, ScriptedProvider::with(vec![]));
    let (tx, mut out) = unbounded_channel();
    let d = Dispatcher::new(sm, tx).with_config(regent_deacon::DeaconConfig::default());

    let list = call(&d, &mut out, "keys.migrations", json!({})).await;
    assert!(list["result"].is_array(), "got: {list}");

    // PATH -> anything is never a pending move, whatever the machine's env holds.
    let moved = call(
        &d,
        &mut out,
        "keys.move",
        json!({"from": "PATH", "to": "GROQ_API_KEY"}),
    )
    .await;
    assert_eq!(moved["error"]["code"], -32602, "got: {moved}");
    let missing = call(&d, &mut out, "keys.move", json!({"from": "REGENT_API_KEY"})).await;
    assert_eq!(missing["error"]["code"], -32602, "got: {missing}");
}

//! The archive of the board, as the App and the terminal ask for it.

use crate::helpers::{ScriptedProvider, make_session_manager};
use regent_deacon::{Dispatcher, RpcRequest};
use serde_json::{Value, json};
use std::sync::Arc;
use tempfile::TempDir;
use tokio::sync::mpsc::unbounded_channel;

#[tokio::test]
async fn a_card_goes_into_the_archive_and_back() {
    let dir = TempDir::new().unwrap();
    let (sm, mut events) = make_session_manager(&dir, ScriptedProvider::with(vec![]));
    let ask = async |method: &str, params: Value| {
        let (tx, mut heard) = unbounded_channel();
        let request = RpcRequest {
            jsonrpc: "2.0".into(),
            method: method.into(),
            params,
            id: Some(json!(1)),
        };
        Dispatcher::new(Arc::clone(&sm), tx).handle(request).await;
        let answer: Value = serde_json::from_str(&heard.recv().await.unwrap()).unwrap();
        answer["result"].clone()
    };
    let card = json!({ "title": "Order flour" });
    let id = ask("kanban.create", card).await["id"].clone();
    ask("kanban.set_status", json!({ "id": id, "status": "done" })).await;
    while events.try_recv().is_ok() {}

    assert_eq!(ask("kanban.archive", json!({ "id": id })).await["ok"], true);
    // Every open App draws its board anew.
    assert!(events.try_recv().unwrap().contains("kanban.changed"));
    assert_eq!(ask("kanban.list", json!({})).await, json!([]));
    let away = ask("kanban.list", json!({ "archived": true })).await;
    assert_eq!((&away[0]["id"], &away[0]["status"]), (&id, &json!("done")));

    assert_eq!(
        ask("kanban.unarchive", json!({ "id": id })).await["ok"],
        true
    );
    assert_eq!(ask("kanban.list", json!({})).await[0]["status"], "done");
    assert_eq!(
        ask("kanban.unarchive", json!({ "id": id })).await["ok"],
        false
    );
}

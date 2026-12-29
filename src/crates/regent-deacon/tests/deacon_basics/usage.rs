//! `/usage`, `/insights` and `/context`: what a chat used, what it cost where
//! the provider says so, and what fills it.

use super::helpers::*;
use regent_deacon::{Dispatcher, RpcRequest};
use serde_json::{Value, json};
use std::sync::Arc;
use tempfile::TempDir;
use tokio::sync::mpsc::unbounded_channel;

async fn ask(sm: &Arc<regent_deacon::SessionManager>, method: &str, params: Value) -> Value {
    let (tx, mut heard) = unbounded_channel();
    let request = RpcRequest {
        jsonrpc: "2.0".into(),
        method: method.into(),
        params,
        id: Some(json!(1)),
    };
    Dispatcher::new(Arc::clone(sm), tx).handle(request).await;
    let line: Value = serde_json::from_str(&heard.recv().await.unwrap()).unwrap();
    line["result"].clone()
}

#[tokio::test]
async fn a_chat_knows_what_it_used_and_what_fills_it() {
    let dir = TempDir::new().unwrap();
    let mut priced = ScriptedProvider::cached_reply("Rome in May.", 100, 900);
    priced.usage.cost_nanos = Some(2_500_000);
    let unpriced = ScriptedProvider::cached_reply("Or June.", 200, 1_000);
    let (sm, _rx) = make_session_manager(&dir, ScriptedProvider::with(vec![priced, unpriced]));
    let (chat, other) = (
        sm.create_session().await.unwrap(),
        sm.create_session().await.unwrap(),
    );
    sm.run_turn(&chat, "Where shall we go?").await.unwrap();
    sm.run_turn(&other, "And when?").await.unwrap();

    let used = ask(&sm, "usage.get", json!({ "session_id": chat.as_str() })).await;
    let line = json!({
        "name": "scripted", "calls": 1, "input": 1_000, "cached": 900, "output": 5,
        "priced": 1, "cost": 0.0025,
    });
    assert_eq!(used["chat"]["models"], json!([line]));
    assert_eq!(used["chat"]["ever"], json!({ "input": 1_000, "output": 5 }));
    let today = &used["today"]["models"][0];
    let of = |key: &str| today[key].as_i64().unwrap();
    assert_eq!((of("calls"), of("input"), of("priced")), (2, 2_200, 1));
    assert_eq!(used["week"]["kinds"][0]["name"], "deacon");
    assert_eq!(used["week"]["days"].as_array().unwrap().len(), 1);
    assert_eq!(used["plan"], false);
    let nobodys = ask(&sm, "usage.get", json!({})).await;
    assert!(nobodys.get("chat").is_none(), "{nobodys}");

    let all = ask(&sm, "insights.get", json!({})).await;
    assert_eq!(all["input_tokens"], 2_200);
    let kind = json!({ "name": "deacon", "sessions": 2, "input": 2_200, "output": 10 });
    assert_eq!(all["kinds"], json!([kind]));

    let full = ask(
        &sm,
        "context.budget",
        json!({ "session_id": chat.as_str() }),
    )
    .await;
    let size = |at: &str| full.pointer(at).and_then(Value::as_u64).unwrap();
    for part in ["you", "regent", "tools", "instructions"] {
        assert!(size(&format!("/parts/{part}")) > 0, "{part}: {full}");
    }
    assert_eq!(size("/parts/results"), 0);
    let parts = full["parts"].as_object().unwrap().values();
    let sum: u64 = parts.map(|n| n.as_u64().unwrap()).sum();
    assert!(
        sum.abs_diff(size("/used")) < 200,
        "the parts are the whole: {full}"
    );
    assert!(size("/used") < size("/compact_at") && size("/compact_at") < size("/max"));
    assert!(size("/tools/0/est_tokens") >= size("/tools/1/est_tokens"));
}

//! `turn.head_start`: the model asked with a call's likely last words. The turn
//! that comes with the same words takes the answer, any other asks for itself.

use crate::helpers::{ScriptedProvider, make_session_manager};
use regent_deacon::{Dispatcher, RpcRequest};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;
use tempfile::TempDir;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

fn ask(method: &str, params: Value) -> RpcRequest {
    RpcRequest {
        jsonrpc: "2.0".into(),
        method: method.into(),
        params,
        id: Some(json!(1)),
    }
}

/// The next line. One that never comes is a failure, not a test that hangs.
async fn next(out: &mut UnboundedReceiver<String>) -> Value {
    let line = tokio::time::timeout(Duration::from_secs(20), out.recv()).await;
    serde_json::from_str(&line.expect("nothing came").unwrap()).unwrap()
}

/// Every line until `method`, that one last.
async fn until(out: &mut UnboundedReceiver<String>, method: &str) -> Vec<Value> {
    let mut lines = Vec::new();
    loop {
        let line = next(out).await;
        let last = line["method"] == method;
        lines.push(line);
        if last {
            return lines;
        }
    }
}

#[tokio::test]
async fn the_turn_with_the_same_words_takes_the_answer() {
    let dir = TempDir::new().unwrap();
    let answers = ["Early.", "Dropped.", "Late."].map(ScriptedProvider::text_reply);
    let (sm, _rx) = make_session_manager(&dir, ScriptedProvider::with(answers.into()));
    let sid = sm.create_session().await.unwrap();
    let (tx, mut out) = unbounded_channel();
    let d = Dispatcher::new(Arc::clone(&sm), tx);
    let words = |text: &str| json!({"session_id": sid.to_string(), "text": text, "id": 7});

    // A chat without a name asks the model for one after its first answer.
    let named = json!({"session_id": sid.to_string(), "title": "Sky"});
    d.handle(ask("session.rename", named)).await;
    assert!(next(&mut out).await["error"].is_null());

    d.handle(ask("turn.head_start", words("Why is the sky blue?")))
        .await;
    let mut lines = vec![];
    while lines.len() < 3 {
        lines.push(next(&mut out).await);
    }
    let said = |key: &str| lines.iter().find(|l| !l["params"][key].is_null()).unwrap();
    assert_eq!(said("text")["method"], "turn.words");
    assert_eq!(said("text")["params"]["text"], "Early.");
    assert_eq!(said("last")["params"]["id"], 7);
    assert!(
        lines.iter().any(|l| l["result"]["asked"] == true),
        "{lines:?}"
    );

    d.handle(ask("prompt.submit", words("Why is the sky blue?")))
        .await;
    let turn = until(&mut out, "message.complete").await;
    assert_eq!(turn.last().unwrap()["params"]["reply"], "Early.");

    // Other words: the early answer is dropped, and this turn asks again.
    // The turn before may still be putting itself away, and then none is asked.
    let mut tries = 0;
    'asked: loop {
        tries += 1;
        assert!(tries < 100, "never asked");
        d.handle(ask("turn.head_start", words("Tell me a"))).await;
        loop {
            let line = next(&mut out).await;
            if line["method"] == "turn.words" {
                break 'asked;
            }
            if line["result"]["asked"] == false {
                break;
            }
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    d.handle(ask("prompt.submit", words("Tell me a story")))
        .await;
    let turn = until(&mut out, "message.complete").await;
    assert_eq!(turn.last().unwrap()["params"]["reply"], "Late.");
}

#[tokio::test]
async fn nothing_is_asked_where_no_turn_could_take_it() {
    let dir = TempDir::new().unwrap();
    let (sm, _rx) = make_session_manager(&dir, ScriptedProvider::with(vec![]));
    let (tx, mut out) = unbounded_channel();
    let d = Dispatcher::new(Arc::clone(&sm), tx);
    let missing = json!({"session_id": "nope", "text": "Hello there", "id": 1});
    d.handle(ask("turn.head_start", missing)).await;
    let reply = next(&mut out).await;
    assert_eq!(reply["result"], json!({"asked": false}));
    d.handle(ask("turn.head_start", json!({"text": "Hello"})))
        .await;
    let reply = next(&mut out).await;
    assert_eq!(reply["error"]["code"], -32602);
}

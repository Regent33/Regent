//! Who may work the Ultra way, and who is shown a model's thinking.

use crate::helpers::{ScriptedProvider, make_session_manager};
use async_trait::async_trait;
use regent_deacon::{DeaconConfig, Dispatcher, RpcRequest, SessionManager};
use regent_kernel::SessionId;
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, Effort, ProviderError};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use tempfile::TempDir;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

/// Thinks out loud, answers "ok" and keeps the effort and the messages it got.
#[derive(Default)]
struct Thinker(Mutex<Vec<(Effort, String)>>);

#[async_trait]
impl ChatProvider for Thinker {
    async fn complete(&self, req: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        let said = req.messages.iter().filter_map(|m| m.content.as_deref());
        let said = said.collect::<Vec<_>>().join("\n");
        self.0.lock().unwrap().push((req.effort, said));
        let mut reply = ScriptedProvider::text_reply("ok");
        reply.message.reasoning = Some("Let me see.".into());
        Ok(reply)
    }

    fn model(&self) -> &str {
        "thinker"
    }
}

fn setup(dir: &TempDir) -> (Arc<Thinker>, Arc<SessionManager>, UnboundedReceiver<String>) {
    let thinker = Arc::new(Thinker::default());
    let (sm, rx) = make_session_manager(dir, Arc::clone(&thinker) as Arc<dyn ChatProvider>);
    (thinker, sm, rx)
}

fn config(effort: Effort) -> DeaconConfig {
    let mut config = DeaconConfig::default();
    config.model.effort = effort;
    config
}

fn shown(rx: &mut UnboundedReceiver<String>) -> Vec<Value> {
    std::iter::from_fn(|| rx.try_recv().ok())
        .map(|line| serde_json::from_str::<Value>(&line).unwrap())
        .filter(|line| line["method"] == "thinking.delta")
        .map(|line| line["params"].clone())
        .collect()
}

async fn ask(sm: &Arc<SessionManager>, method: &str, params: Value) -> Value {
    let (tx, mut rx) = unbounded_channel();
    let request = RpcRequest {
        jsonrpc: "2.0".into(),
        method: method.into(),
        params,
        id: Some(json!(1)),
    };
    Dispatcher::new(Arc::clone(sm), tx).handle(request).await;
    let line: Value = serde_json::from_str(&rx.recv().await.unwrap()).unwrap();
    line["result"].clone()
}

#[tokio::test]
async fn the_owners_chat_is_shown_the_thinking_and_keeps_it() {
    let dir = TempDir::new().unwrap();
    let (_, sm, mut rx) = setup(&dir);
    let sid = sm.create_session().await.unwrap();

    sm.run_turn(&sid, "hello").await.unwrap();
    assert!(shown(&mut rx).is_empty(), "nobody asked for it yet");

    // An open chat takes the setting with its next message.
    sm.set_thinking(&config(Effort::Default));
    sm.run_turn(&sid, "plan my trip").await.unwrap();
    let seen = shown(&mut rx);
    let [thought] = &seen[..] else {
        panic!("one thought, got {seen:?}");
    };
    assert_eq!(thought["session_id"], sid.as_str());
    assert_eq!(thought["text"], "Let me see.");
    assert!(thought["ms"].as_u64().unwrap() > 0);

    let rows = ask(&sm, "session.history", json!({"session_id": sid.as_str()})).await;
    let last = rows.as_array().unwrap().last().unwrap();
    assert_eq!(last["reasoning"], "Let me see.");
    assert_eq!(last["reasoning_ms"], thought["ms"]);

    let mut hidden = config(Effort::Default);
    hidden.chat.show_thinking = false;
    sm.set_thinking(&hidden);
    sm.run_turn(&sid, "and back").await.unwrap();
    assert!(shown(&mut rx).is_empty(), "hidden while it works");
    let rows = ask(&sm, "session.history", json!({"session_id": sid.as_str()})).await;
    let rows = rows.as_array().unwrap();
    assert!(
        rows.iter().all(|row| row["reasoning"].is_null()),
        "{rows:?}"
    );
}

#[tokio::test]
async fn ultra_is_for_the_owners_chats_and_thinking_stays_out_of_messaging_apps() {
    let dir = TempDir::new().unwrap();
    let (thinker, sm, mut rx) = setup(&dir);
    sm.set_thinking(&config(Effort::Ultra));
    let own = sm.create_session().await.unwrap();
    let slack = sm.ensure_keyed_session("slack:C1").await.unwrap();
    let guest = sm.ensure_keyed_session("slack:C1#guest").await.unwrap();

    let ways: [(&SessionId, bool, bool); 3] = [
        (&own, true, true),
        (&slack, true, false),
        (&guest, false, false),
    ];
    for (sid, ultra, thoughts) in ways {
        thinker.0.lock().unwrap().clear();
        sm.run_turn(sid, "plan my trip").await.unwrap();
        let (effort, said) = thinker.0.lock().unwrap()[0].clone();
        assert_eq!(effort, Effort::Ultra, "Max on the wire, for everyone");
        assert_eq!(said.contains("Ultra is on for this request"), ultra);
        assert_eq!(!shown(&mut rx).is_empty(), thoughts, "{said}");
    }

    // A background agent of an Ultra turn doesn't start agents of its own.
    thinker.0.lock().unwrap().clear();
    let job = sm.run_detached_task("plan my trip", None, None, async |_| {});
    job.await.unwrap();
    let (effort, said) = thinker.0.lock().unwrap()[0].clone();
    assert_eq!(effort, Effort::Ultra);
    assert!(!said.contains("Ultra is on"), "{said}");
    assert!(shown(&mut rx).is_empty());
}

#[tokio::test]
async fn thinking_off_keeps_the_effort_and_says_what_the_model_does() {
    let dir = TempDir::new().unwrap();
    let (thinker, sm, _rx) = setup(&dir);
    let mut off = config(Effort::Ultra);
    off.model.thinking = false;
    sm.set_thinking(&off);
    let sid = sm.create_session().await.unwrap();
    sm.run_turn(&sid, "plan my trip").await.unwrap();
    let (effort, said) = thinker.0.lock().unwrap()[0].clone();
    assert_eq!(effort, Effort::Off);
    assert!(!said.contains("Ultra is on"), "{said}");
    assert_eq!(off.model.effort, Effort::Ultra, "kept for later");

    let model = ask(&sm, "model.get", json!({})).await;
    assert_eq!(model["without_thinking"], "unknown");
}

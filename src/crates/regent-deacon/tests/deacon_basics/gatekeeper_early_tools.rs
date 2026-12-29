//! Turn setup acting (`gatekeeper.mode: on`): a tool Jev says the turn needs
//! is loaded while the first model call is still silent, and that call starts
//! over with it. Watching only, the same answer changes nothing.

use crate::gatekeeper_rpc::config;
use crate::helpers::{ScriptedProvider, make_session_manager};
use async_trait::async_trait;
use regent_deacon::application::gatekeeper_runtime::GatekeeperRuntime;
use regent_deacon::{Dispatcher, RpcRequest};
use regent_gatekeeper::{HttpError, HttpReply, JsonHttp, Mode};
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, ProviderError};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc::unbounded_channel;

/// Says "this needs the everyday tools" (weather is one) after 60 ms.
struct WeatherJev;

#[async_trait]
impl JsonHttp for WeatherJev {
    async fn post_json(
        &self,
        _: &str,
        _: &str,
        body: &Value,
        _: Duration,
    ) -> Result<HttpReply, HttpError> {
        tokio::time::sleep(Duration::from_millis(60)).await;
        let mut answers = json!({});
        for (id, q) in body["questions"].as_object().unwrap() {
            answers[id] = if q["type"] == "choice" {
                json!({"type": "choice", "choice": "none",
                       "probabilities": {"none": 1.0}, "confidence": 0.9})
            } else {
                let yes = if id == "grp_everyday" { 0.97 } else { 0.02 };
                json!({"type": "noul", "noul": yes})
            };
        }
        let answer = json!({"model": "jev-1.13.0", "answers": answers,
                            "usage": {"input_tokens": 400, "output_tokens": 0}});
        Ok(HttpReply {
            status: 200,
            retry_after_secs: None,
            body: answer.to_string().into_bytes(),
        })
    }
}

/// Thinks for 300 ms before each answer; keeps the tools it was sent.
#[derive(Default)]
struct SlowModel(Mutex<Vec<bool>>);

#[async_trait]
impl ChatProvider for SlowModel {
    async fn complete(&self, request: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        // Side calls (titles, review) carry no `load_tools`.
        if request.tools.iter().any(|t| t.name == "load_tools") {
            let weather = request.tools.iter().any(|t| t.name == "weather");
            self.0.lock().unwrap().push(weather);
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
        Ok(ScriptedProvider::text_reply("It will rain."))
    }

    fn model(&self) -> &str {
        "slow"
    }
}

/// The question asked in `turns` sessions, one after the other: for each, did
/// its model calls have `weather` listed?
async fn weather_listed(mode: Mode, turns: usize) -> Vec<Vec<bool>> {
    let cfg = config(mode);
    let dir = tempfile::TempDir::new().unwrap();
    let model = Arc::new(SlowModel::default());
    let (sm, _rx) = make_session_manager(&dir, model.clone());
    let store = Arc::new(regent_store::Store::open(&dir.path().join("state.db")).unwrap());
    let jev = Arc::new(WeatherJev);
    let runtime = Arc::new(GatekeeperRuntime::new(&cfg.gatekeeper, store, jev));
    let (tx, mut out) = unbounded_channel();
    let d = Dispatcher::new(Arc::clone(&sm), tx)
        .with_config(cfg)
        .with_gatekeeper(runtime);
    let mut listed = Vec::new();
    for _ in 0..turns {
        let sid = sm.create_session().await.unwrap().to_string();
        d.handle(RpcRequest {
            jsonrpc: "2.0".into(),
            method: "prompt.submit".into(),
            params: json!({"session_id": sid, "text": "will it rain in Manila tomorrow?"}),
            id: Some(json!(1)),
        })
        .await;
        loop {
            let line = tokio::time::timeout(Duration::from_secs(10), out.recv());
            let line: Value = serde_json::from_str(&line.await.unwrap().unwrap()).unwrap();
            if line["method"] == "turn.complete" {
                break;
            }
        }
        listed.push(std::mem::take(&mut *model.0.lock().unwrap()));
    }
    listed
}

#[tokio::test]
async fn on_loads_the_tool_before_the_model_asks_and_watching_never_does() {
    assert_eq!(weather_listed(Mode::On, 1).await, [[false, true]]);
    assert_eq!(weather_listed(Mode::Shadow, 1).await, [[false]]);
}

/// Jev's answer to a question it was just asked is remembered, so it lands
/// before the turn's first model call, not during it.
#[tokio::test]
async fn a_remembered_answer_loads_the_tool_too() {
    let second = weather_listed(Mode::On, 2).await.remove(1);
    assert_eq!(second.last(), Some(&true), "{second:?}");
}

//! The rig behind `gatekeeper_superpowers.rs`: a recording provider, a Jev
//! that can be told to say "build request" after a delay, and a dispatcher
//! wired to both.

use crate::gatekeeper_rpc::{FakeJev, config, fake};
use async_trait::async_trait;
use regent_deacon::application::gatekeeper_runtime::GatekeeperRuntime;
use regent_deacon::{Dispatcher, RpcRequest};
use regent_gatekeeper::{HttpError, HttpReply, JsonHttp, Mode};
use regent_kernel::{ChatMessage, ToolCall};
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, ProviderError};
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tempfile::TempDir;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

pub(crate) const NOTE_HEAD: &str = "[Regent context: how to work on this request]";
pub(crate) const BUILD: &str = "Please build a REST API and fix the failing tests";

/// Records each request's messages; the first reply waits `pause` so a Jev
/// answer can land while the turn is still in its first round.
pub(crate) struct Rec {
    script: Mutex<VecDeque<ChatResponse>>,
    pub(crate) seen: Mutex<Vec<Vec<ChatMessage>>>,
    pause: Duration,
}

#[async_trait]
impl ChatProvider for Rec {
    async fn complete(&self, request: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        let first = {
            let mut seen = self.seen.lock().unwrap();
            seen.push(request.messages.clone());
            seen.len() == 1
        };
        if first {
            tokio::time::sleep(self.pause).await;
        }
        let next = self.script.lock().unwrap().pop_front();
        next.ok_or_else(|| ProviderError::Parse("script exhausted".into()))
    }

    fn model(&self) -> &str {
        "recording"
    }
}

/// The shared fake Jev, answering `superpowers` yes (when told to) after a delay.
pub(crate) struct BuildJev {
    pub(crate) inner: Arc<FakeJev>,
    pub(crate) yes: AtomicBool,
    pub(crate) delay_ms: AtomicU64,
}

#[async_trait]
impl JsonHttp for BuildJev {
    async fn post_json(
        &self,
        url: &str,
        key: &str,
        body: &Value,
        timeout: Duration,
    ) -> Result<HttpReply, HttpError> {
        tokio::time::sleep(Duration::from_millis(self.delay_ms.load(Ordering::SeqCst))).await;
        let mut reply = self.inner.post_json(url, key, body, timeout).await?;
        if self.yes.load(Ordering::SeqCst) {
            let mut v: Value = serde_json::from_slice(&reply.body).unwrap();
            v["answers"]["superpowers"] = json!({"type": "noul", "noul": 0.95});
            reply.body = v.to_string().into_bytes();
        }
        Ok(reply)
    }
}

pub(crate) fn tool_call() -> ChatResponse {
    let call = ToolCall {
        id: "c1".into(),
        name: "current_time".into(),
        arguments: "{}".into(),
    };
    ChatResponse {
        message: ChatMessage::assistant(None, vec![call]),
        usage: Default::default(),
        finish_reason: Some("tool_calls".into()),
    }
}

pub(crate) fn text(t: &str) -> ChatResponse {
    crate::helpers::ScriptedProvider::text_reply(t)
}

pub(crate) struct Rig {
    d: Dispatcher,
    out: UnboundedReceiver<String>,
    pub(crate) sm: Arc<regent_deacon::SessionManager>,
    dir: TempDir,
    pub(crate) jev: Arc<BuildJev>,
    pub(crate) provider: Arc<Rec>,
}

pub(crate) fn rig(superpowers: Mode, script: Vec<ChatResponse>, pause_ms: u64) -> Rig {
    let mut cfg = config(Mode::On);
    cfg.gatekeeper.decisions.superpowers.mode = superpowers;
    let dir = TempDir::new().unwrap();
    let provider = Arc::new(Rec {
        script: Mutex::new(script.into()),
        seen: Mutex::default(),
        pause: Duration::from_millis(pause_ms),
    });
    let (sm, _rx) = crate::helpers::make_session_manager(&dir, provider.clone());
    let (tx, out) = unbounded_channel();
    let jev = Arc::new(BuildJev {
        inner: fake(200),
        yes: AtomicBool::new(false),
        delay_ms: AtomicU64::new(0),
    });
    let store = Arc::new(regent_store::Store::open(&dir.path().join("state.db")).unwrap());
    let runtime = Arc::new(GatekeeperRuntime::new(&cfg.gatekeeper, store, jev.clone()));
    sm.install_admin(regent_deacon::AdminDeps {
        gatekeeper: Some(Arc::clone(&runtime)),
        ..Default::default()
    });
    let d = Dispatcher::new(Arc::clone(&sm), tx)
        .with_config(cfg)
        .with_gatekeeper(runtime);
    Rig {
        d,
        out,
        sm,
        dir,
        jev,
        provider,
    }
}

/// Submits a turn and waits for its `turn.complete`; returns how long it took.
pub(crate) async fn turn(r: &mut Rig, sid: &str, message: &str) -> Duration {
    let started = Instant::now();
    let params = json!({"session_id": sid, "text": message});
    r.d.handle(RpcRequest {
        jsonrpc: "2.0".into(),
        method: "prompt.submit".into(),
        params,
        id: Some(json!(1)),
    })
    .await;
    loop {
        let line = tokio::time::timeout(Duration::from_secs(10), r.out.recv())
            .await
            .unwrap()
            .unwrap();
        let v: Value = serde_json::from_str(&line).unwrap();
        if v["method"] == "turn.complete" {
            return started.elapsed();
        }
    }
}

/// Where the context note sits in one request, if it is there.
pub(crate) fn note_slot(messages: &[ChatMessage]) -> Option<usize> {
    messages.iter().position(|m| {
        m.content
            .as_deref()
            .is_some_and(|c| c.starts_with(NOTE_HEAD))
    })
}

impl Rig {
    pub(crate) fn store(&self) -> regent_store::Store {
        regent_store::Store::open(&self.dir.path().join("state.db")).unwrap()
    }

    pub(crate) fn requests(&self) -> Vec<Vec<ChatMessage>> {
        self.provider.seen.lock().unwrap().clone()
    }

    /// Waits for `n` ledger rows (the call and its row are spawned).
    pub(crate) async fn rows(&self, n: usize) -> Vec<regent_store::GatekeeperDecisionRow> {
        for _ in 0..100 {
            let found = self.store().gatekeeper_decisions(10).unwrap();
            if found.len() >= n {
                return found;
            }
            tokio::time::sleep(Duration::from_millis(40)).await;
        }
        self.store().gatekeeper_decisions(10).unwrap()
    }
}

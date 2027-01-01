//! A parent chat with one background worker, each step of which waits for the
//! test (`job_steer`, `job_pause`).

use crate::helpers::{ScriptedProvider, make_session_manager_with_tools};
use async_trait::async_trait;
use regent_deacon::{Dispatcher, RpcRequest, SessionManager, ToolsConfig};
use regent_kernel::{ChatMessage, Role, ToolCall};
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, ProviderError};
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;
use tokio::sync::Semaphore;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

/// The parent answers from its script at once. Each of the worker's calls
/// says it started and waits for a go, so a test acts at an exact step.
pub struct Gated {
    pub parent: Mutex<VecDeque<ChatResponse>>,
    worker: Mutex<VecDeque<ChatResponse>>,
    /// What the check of its work says; without a word of the test, nothing clear.
    checks: Mutex<VecDeque<ChatResponse>>,
    /// What the worker's next call is refused with.
    pub refused: Mutex<Option<ProviderError>>,
    pub seen: Mutex<Vec<Vec<ChatMessage>>>,
    called: Semaphore,
    go: Semaphore,
}

#[async_trait]
impl ChatProvider for Gated {
    async fn complete(&self, req: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        if req.system.contains("You check whether a goal has been met") {
            let said = self.checks.lock().unwrap().pop_front();
            return Ok(said.unwrap_or_else(|| ScriptedProvider::text_reply("hm")));
        }
        let task = req.messages.first().and_then(|m| m.content.as_deref());
        let script = if task.is_some_and(|text| text.starts_with("[Background job")) {
            self.seen.lock().unwrap().push(req.messages.clone());
            self.called.add_permits(1);
            self.go.acquire().await.unwrap().forget();
            if let Some(refusal) = self.refused.lock().unwrap().take() {
                return Err(refusal);
            }
            &self.worker
        } else {
            &self.parent
        };
        let next = script.lock().unwrap().pop_front();
        next.ok_or_else(|| ProviderError::Parse("script exhausted".into()))
    }

    fn model(&self) -> &str {
        "scripted"
    }
}

pub fn tool(name: &str, args: &Value) -> ChatResponse {
    let call = ToolCall {
        id: format!("call_{name}"),
        name: name.into(),
        arguments: args.to_string(),
    };
    ChatResponse {
        message: ChatMessage::assistant(None, vec![call]),
        usage: or_core::TokenUsage::default(),
        finish_reason: Some("tool_calls".into()),
    }
}

pub fn a_step() -> ChatResponse {
    tool("regent", &json!({ "method": "health" }))
}

pub struct Rig {
    pub sm: Arc<SessionManager>,
    pub model: Arc<Gated>,
    events: UnboundedReceiver<String>,
    pub job: String,
    pub chat: regent_kernel::SessionId,
    _dir: TempDir,
}

/// A parent chat that has started a worker, which is on its first step.
pub async fn working(worker: Vec<ChatResponse>) -> Rig {
    let job = json!({ "task": "check it", "label": "check" });
    working_after(tool("background_task", &job), worker).await
}

/// The same, where the chat's first answer is `start`.
pub async fn working_after(start: ChatResponse, worker: Vec<ChatResponse>) -> Rig {
    rig(start, worker, true).await
}

/// `auto`: Auto mode says yes to everything, so nothing is asked.
pub async fn rig(start: ChatResponse, worker: Vec<ChatResponse>, auto: bool) -> Rig {
    let dir = TempDir::new().unwrap();
    let mut parent = VecDeque::from([start]);
    parent.extend((0..4).map(|_| ScriptedProvider::text_reply("spare")));
    let model = Arc::new(Gated {
        parent: Mutex::new(parent),
        worker: Mutex::new(worker.into()),
        checks: Mutex::default(),
        refused: Mutex::default(),
        seen: Mutex::default(),
        called: Semaphore::new(0),
        go: Semaphore::new(0),
    });
    let tools = ToolsConfig {
        light_profile: false,
        auto_approve: auto,
        ..ToolsConfig::default()
    };
    let provider: Arc<dyn ChatProvider> = Arc::clone(&model) as _;
    let (sm, events) = make_session_manager_with_tools(&dir, provider, tools);
    sm.install_admin(regent_deacon::AdminDeps::default());
    let chat = sm.create_session().await.unwrap();
    sm.run_turn(&chat, "check it in the background")
        .await
        .unwrap();
    let job = sm.jobs().live()[0].id.clone();
    let rig = Rig {
        sm,
        model,
        events,
        job,
        chat,
        _dir: dir,
    };
    rig.at_a_step().await;
    rig
}

impl Rig {
    pub async fn at_a_step(&self) {
        let called = tokio::time::timeout(Duration::from_secs(20), self.model.called.acquire());
        called
            .await
            .expect("the worker takes a step")
            .unwrap()
            .forget();
    }

    /// What the worker answers next, once the test knows it.
    pub fn then(&self, answers: Vec<ChatResponse>) {
        self.model.worker.lock().unwrap().extend(answers);
    }

    /// What the check says of its work, one time after the other.
    pub fn will_be_checked(&self, says: &[&str]) {
        let says = says.iter().map(|text| ScriptedProvider::text_reply(text));
        self.model.checks.lock().unwrap().extend(says);
    }

    pub fn go(&self, steps: usize) {
        self.model.go.add_permits(steps);
    }

    /// As the owner, from the App or the CLI.
    pub async fn rpc(&self, method: &str, params: Value) -> Value {
        let (tx, mut rx) = unbounded_channel();
        let request = RpcRequest {
            jsonrpc: "2.0".into(),
            method: method.into(),
            params,
            id: Some(json!(1)),
        };
        Dispatcher::new(Arc::clone(&self.sm), tx)
            .handle(request)
            .await;
        serde_json::from_str(&rx.recv().await.unwrap()).unwrap()
    }

    pub async fn event(&mut self, method: &str) -> Value {
        let next = async {
            loop {
                let line = self.events.recv().await.expect("the deacon is up");
                let event: Value = serde_json::from_str(&line).unwrap();
                if event["method"] == method {
                    return event;
                }
            }
        };
        let found = tokio::time::timeout(Duration::from_secs(20), next).await;
        found.unwrap_or_else(|_| panic!("no {method}"))
    }

    pub fn last_heard(&self, step: usize) -> (Role, String) {
        let seen = self.model.seen.lock().unwrap();
        let last = seen[step].last().unwrap();
        (last.role, last.content.clone().unwrap_or_default())
    }
}

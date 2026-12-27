//! A chat whose model answers from a script, one held step at a time when a
//! test wants to act in the middle of a turn (`chat_commands`, `goal`).

use crate::helpers::{ScriptedProvider, make_session_manager_with_tools};
use async_trait::async_trait;
use regent_deacon::{Dispatcher, RpcRequest, SessionManager, ToolsConfig};
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, ProviderError};
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;
use tokio::sync::Semaphore;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

type Script = Mutex<VecDeque<ChatResponse>>;

/// Answers the chat from `turns` and the goal check from `checks`.
pub struct Stepped {
    turns: Script,
    checks: Script,
    pub seen: Mutex<Vec<ChatRequest>>,
    called: Semaphore,
    go: Semaphore,
}

#[async_trait]
impl ChatProvider for Stepped {
    async fn complete(&self, req: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        // The chat's title and the learning review come from the same model;
        // they must not use up the chat's answers.
        let aside = [
            "You write a short, specific title",
            "You are the background reviewer",
        ];
        if aside.iter().any(|job| req.system.contains(job)) {
            return Ok(ScriptedProvider::text_reply("Nothing to save."));
        }
        let check = req.system.contains("You check whether a goal has been met");
        self.seen.lock().unwrap().push(req.clone());
        self.called.add_permits(1);
        self.go.acquire().await.unwrap().forget();
        let script = if check { &self.checks } else { &self.turns };
        let next = script.lock().unwrap().pop_front();
        next.ok_or_else(|| ProviderError::Parse("script exhausted".into()))
    }

    fn model(&self) -> &str {
        "stepped"
    }
}

pub struct Rig {
    pub sm: Arc<SessionManager>,
    pub model: Arc<Stepped>,
    pub project: PathBuf,
    events: UnboundedReceiver<String>,
    pub dir: TempDir,
}

pub fn rig(turns: Vec<ChatResponse>, checks: &[&str]) -> Rig {
    let dir = TempDir::new().unwrap();
    let project = dir.path().join("project");
    std::fs::create_dir_all(&project).unwrap();
    let checks = checks.iter().map(|text| ScriptedProvider::text_reply(text));
    let model = Arc::new(Stepped {
        turns: Mutex::new(turns.into()),
        checks: Mutex::new(checks.collect()),
        seen: Mutex::default(),
        called: Semaphore::new(0),
        go: Semaphore::new(0),
    });
    let tools = ToolsConfig {
        light_profile: false,
        auto_approve: true,
        ..ToolsConfig::default()
    };
    let provider: Arc<dyn ChatProvider> = Arc::clone(&model) as _;
    let (sm, events) = make_session_manager_with_tools(&dir, provider, tools);
    sm.set_jobs_dir(dir.path().join("jobs"));
    Rig {
        sm,
        model,
        project,
        events,
        dir,
    }
}

impl Rig {
    pub async fn chat(&self) -> regent_kernel::SessionId {
        let folder = Some(self.project.clone());
        self.sm.create_session_with_workspace(folder).await.unwrap()
    }

    /// Lets this many model calls through.
    pub fn go(&self, calls: usize) {
        self.model.go.add_permits(calls);
    }

    /// Waits until the model is asked something.
    pub async fn asked(&self) {
        let called = tokio::time::timeout(Duration::from_secs(20), self.model.called.acquire());
        called.await.expect("the model is asked").unwrap().forget();
    }

    /// The last message of the `n`th model call.
    pub fn heard(&self, n: usize) -> String {
        let seen = self.model.seen.lock().unwrap();
        let last = seen[n].messages.last().unwrap();
        last.content.clone().unwrap_or_default()
    }

    /// As the owner, from the App or the CLI: the answer to this request.
    pub async fn rpc(&self, method: &str, params: Value) -> Value {
        let (tx, mut rx) = unbounded_channel();
        let request = RpcRequest {
            jsonrpc: "2.0".into(),
            method: method.into(),
            params,
            id: Some(json!(1)),
        };
        let owner = Dispatcher::new(Arc::clone(&self.sm), tx);
        owner.handle(request).await;
        let answer = async {
            loop {
                let line: Value = serde_json::from_str(&rx.recv().await.unwrap()).unwrap();
                if line["id"] == 1 {
                    return line;
                }
            }
        };
        let answer = tokio::time::timeout(Duration::from_secs(20), answer).await;
        answer.expect("an answer")
    }

    /// Every event called `method` that is waiting now.
    pub fn events(&mut self, method: &str) -> Vec<Value> {
        let lines = std::iter::from_fn(|| self.events.try_recv().ok());
        let events = lines.map(|line| serde_json::from_str::<Value>(&line).unwrap());
        events
            .filter(|event| event["method"] == method)
            .map(|event| event["params"].clone())
            .collect()
    }
}

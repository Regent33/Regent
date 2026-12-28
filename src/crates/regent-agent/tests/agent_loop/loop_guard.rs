//! The two halves of the 2026-10-19 loop fix, end to end: what `load_tools`
//! brings in is offered on the very next model call, and a model that keeps
//! repeating lookups gets one last call with no tools and must answer.

use crate::helpers::{call, test_context, text_response, tool_call_response};
use async_trait::async_trait;
use regent_agent::{Agent, AgentConfig};
use regent_kernel::{RegentError, ToolDefinition};
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, ProviderError};
use regent_store::Store;
use regent_tools::{ToolCatalog, ToolContext, ToolExecutor};
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

/// Plays a script and keeps every request it was sent.
struct Recording {
    script: Mutex<VecDeque<ChatResponse>>,
    requests: Mutex<Vec<ChatRequest>>,
}

impl Recording {
    fn new(script: Vec<ChatResponse>) -> Arc<Self> {
        Arc::new(Self {
            script: Mutex::new(script.into()),
            requests: Mutex::default(),
        })
    }

    fn offered(&self, n: usize) -> Vec<String> {
        let requests = self.requests.lock().unwrap();
        requests[n].tools.iter().map(|t| t.name.clone()).collect()
    }
}

#[async_trait]
impl ChatProvider for Recording {
    async fn complete(&self, req: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        self.requests.lock().unwrap().push(req.clone());
        self.script
            .lock()
            .unwrap()
            .pop_front()
            .ok_or_else(|| ProviderError::Parse("script exhausted".into()))
    }

    fn model(&self) -> &str {
        "recording"
    }
}

struct Fine;

#[async_trait]
impl ToolExecutor for Fine {
    async fn execute(&self, _args: Value, _ctx: &ToolContext) -> Result<String, RegentError> {
        Ok(json!({"ok": true}).to_string())
    }
}

fn catalog(deferred: &[&str]) -> Arc<ToolCatalog> {
    let mut catalog = ToolCatalog::new();
    for name in ["current_time", "terminal"] {
        let definition = ToolDefinition {
            name: name.into(),
            description: format!("{name} for tests"),
            parameters: json!({"type": "object"}),
            toolset: "test".into(),
        };
        catalog.register(definition, Arc::new(Fine)).unwrap();
    }
    let deferred: Vec<String> = deferred.iter().map(|n| (*n).to_owned()).collect();
    catalog.defer(&deferred).unwrap();
    Arc::new(catalog)
}

fn agent(provider: Arc<Recording>, catalog: Arc<ToolCatalog>) -> Agent {
    let store = Arc::new(Store::open_in_memory().unwrap());
    Agent::new(
        provider,
        catalog,
        store,
        test_context(),
        "system",
        AgentConfig::default(),
    )
    .unwrap()
}

#[tokio::test]
async fn a_loaded_tool_is_offered_on_the_very_next_call() {
    let provider = Recording::new(vec![
        tool_call_response(vec![call(
            "c1",
            "load_tools",
            json!({"names": ["terminal"]}),
        )]),
        tool_call_response(vec![call("c2", "terminal", json!({"command": "dir"}))]),
        text_response("done"),
    ]);
    let mut agent = agent(Arc::clone(&provider), catalog(&["terminal"]));
    assert_eq!(agent.run_turn("list the folder").await.unwrap(), "done");
    assert!(!provider.offered(0).contains(&"terminal".to_owned()));
    assert!(
        provider.offered(1).contains(&"terminal".to_owned()),
        "same turn, next call"
    );
}

#[tokio::test]
async fn a_model_repeating_a_lookup_gets_a_last_call_with_no_tools() {
    let time = || tool_call_response(vec![call("t", "current_time", json!({}))]);
    let provider = Recording::new(vec![
        time(),
        time(),
        time(),
        text_response("I was checking the time over and over; what should I do?"),
    ]);
    let mut agent = agent(Arc::clone(&provider), catalog(&[]));
    let reply = agent.run_turn("restart the voice server").await.unwrap();
    assert_eq!(
        reply,
        "I was checking the time over and over; what should I do?"
    );
    let requests = provider.requests.lock().unwrap();
    assert_eq!(requests.len(), 4, "three rounds, then the wrap-up");
    let last = &requests[3];
    assert!(last.tools.is_empty(), "the wrap-up can't call anything");
    let asked = last.messages.last().unwrap().content.clone().unwrap();
    assert!(
        asked.contains("repeating calls you already made"),
        "{asked}"
    );
}

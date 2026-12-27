//! The owner's number of agents holds: for one call, for agents of agents, and
//! from the next call on when it is changed.

use async_trait::async_trait;
use or_core::TokenUsage;
use regent_agent::{DelegateTool, DelegationConfig, Swarm};
use regent_kernel::{ChatMessage, Role, ToolCall};
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, ProviderError};
use regent_store::Store;
use regent_tools::{DenyAll, ToolCatalog, ToolContext};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;

/// Counts who is thinking at the same time. "split" makes an agent start three
/// of its own first.
#[derive(Default)]
struct Counts {
    now: AtomicUsize,
    most: AtomicUsize,
}

#[async_trait]
impl ChatProvider for Counts {
    async fn complete(&self, request: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        let now = self.now.fetch_add(1, Ordering::SeqCst) + 1;
        self.most.fetch_max(now, Ordering::SeqCst);
        tokio::time::sleep(Duration::from_millis(40)).await;
        self.now.fetch_sub(1, Ordering::SeqCst);
        let last = request.messages.last().unwrap();
        let split = last.role == Role::User && last.content.as_deref() == Some("split");
        let calls = match split {
            true => vec![ToolCall {
                id: "c".into(),
                name: "delegate_task".into(),
                arguments: json!({"tasks": ["a", "b", "c"]}).to_string(),
            }],
            false => vec![],
        };
        Ok(ChatResponse {
            message: ChatMessage::assistant(Some("done".into()), calls),
            usage: TokenUsage::default(),
            finish_reason: None,
        })
    }

    fn model(&self) -> &str {
        "counts"
    }
}

async fn most_at_once(
    catalog: &ToolCatalog,
    counts: &Counts,
    task: &str,
    tasks: usize,
) -> (usize, usize) {
    counts.most.store(0, Ordering::SeqCst);
    let ctx = ToolContext::new(std::env::temp_dir(), Arc::new(DenyAll));
    let args = json!({ "tasks": vec![task; tasks] }).to_string();
    let output = catalog.dispatch("delegate_task", &args, &ctx).await;
    let output: Value = serde_json::from_str(&output).unwrap();
    let done = output["results"].as_array().unwrap();
    let done = done.iter().filter(|one| one["status"] == "ok").count();
    (counts.most.load(Ordering::SeqCst), done)
}

#[tokio::test]
async fn never_more_agents_than_the_owner_set() {
    let swarm = Arc::new(RwLock::new(Swarm {
        on: true,
        agents: 5,
    }));
    let counts = Arc::new(Counts::default());
    let mut catalog = ToolCatalog::new();
    DelegateTool::new(
        Arc::clone(&counts) as _,
        Arc::new(Store::open_in_memory().unwrap()),
        Arc::new(ToolCatalog::new()),
        DelegationConfig {
            swarm: Arc::clone(&swarm),
            ..DelegationConfig::default()
        },
    )
    .register(&mut catalog)
    .unwrap();

    assert_eq!(most_at_once(&catalog, &counts, "one", 12).await, (5, 12));
    swarm.write().unwrap().agents = 2;
    assert_eq!(most_at_once(&catalog, &counts, "one", 6).await, (2, 6));
    let (most, done) = most_at_once(&catalog, &counts, "split", 4).await;
    assert_eq!((most, done), (2, 4), "agents of agents count too");
}

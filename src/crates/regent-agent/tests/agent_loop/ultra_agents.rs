//! What the agents of an Ultra turn get from it: its effort and its budget.

use crate::helpers::{call, echo_catalog, tool_call_response};
use crate::ultra::Keeps;
use regent_agent::{DelegateTool, DelegationConfig};
use regent_providers::Effort;
use regent_store::Store;
use regent_tools::{DenyAll, ToolCatalog, ToolContext};
use serde_json::json;
use std::sync::{Arc, RwLock};

#[tokio::test]
async fn the_agents_of_an_ultra_turn_think_as_hard_but_do_not_go_ultra() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    let provider = Keeps::says(vec![]);
    let mut catalog = ToolCatalog::new();
    DelegateTool::new(
        Arc::clone(&provider) as _,
        Arc::clone(&store),
        Arc::new(ToolCatalog::new()),
        DelegationConfig {
            effort: Arc::new(RwLock::new(Effort::Ultra)),
            ..DelegationConfig::default()
        },
    )
    .register(&mut catalog)
    .unwrap();
    let ctx = ToolContext::new(std::env::temp_dir(), Arc::new(DenyAll));
    let args = json!({"goal": "read the first design"}).to_string();
    catalog.dispatch("delegate_task", &args, &ctx).await;
    assert_eq!(provider.words(0), ["read the first design"]);
    assert_eq!(provider.seen.lock().unwrap()[0].effort, Effort::Ultra);
}

/// A call costs 15 tokens here, so 60 is four calls for the two of them.
#[tokio::test]
async fn agents_share_the_turns_token_ceiling() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    let echo = || tool_call_response(vec![call("a", "echo", json!({"text": "x"}))]);
    let provider = Keeps::says((0..40).map(|_| echo()).collect());
    let mut catalog = ToolCatalog::new();
    DelegateTool::new(
        Arc::clone(&provider) as _,
        Arc::clone(&store),
        echo_catalog(),
        DelegationConfig {
            max_turn_tokens: Some(60),
            ..DelegationConfig::default()
        },
    )
    .register(&mut catalog)
    .unwrap();
    let ctx = ToolContext::new(std::env::temp_dir(), Arc::new(DenyAll));
    let args = json!({"tasks": ["one", "two"]}).to_string();
    catalog.dispatch("delegate_task", &args, &ctx).await;
    // One more may be under way as the fourth ends, and each sums up.
    let calls = provider.seen.lock().unwrap().len();
    assert!((6..=7).contains(&calls), "{calls}");
}

//! T4 step 6: a model switch made while a turn runs (a background job is one
//! long turn) takes effect on that turn's next model call, not at the next
//! turn. The agent asks its refresh hook before every model call.

use crate::helpers::{
    ScriptedProvider, call, echo_catalog, test_context, text_response, tool_call_response,
};
use regent_agent::{Agent, AgentConfig, ProviderRefresh};
use regent_providers::ChatProvider;
use regent_store::Store;
use serde_json::json;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The old model asks for a tool first; asked again, it would answer "old".
fn agent_on_old_model() -> Agent {
    let old = ScriptedProvider::scripted(vec![
        tool_call_response(vec![call("c1", "echo", json!({"text": "x"}))]),
        text_response("old"),
    ]);
    Agent::new(
        old,
        echo_catalog(),
        Arc::new(Store::open_in_memory().unwrap()),
        test_context(),
        "system",
        AgentConfig::default(),
    )
    .unwrap()
}

/// Hands out `new` the second time it is asked: the switch lands while the
/// first model call's tool runs.
fn switch_after_first_call(new: Arc<dyn ChatProvider>) -> (ProviderRefresh, Arc<AtomicUsize>) {
    let asked = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&asked);
    let refresh: ProviderRefresh =
        Arc::new(move || (count.fetch_add(1, Ordering::SeqCst) == 1).then(|| Arc::clone(&new)));
    (refresh, asked)
}

#[tokio::test]
async fn a_switch_mid_turn_reaches_the_next_model_call() {
    let mut agent = agent_on_old_model();
    let (refresh, asked) =
        switch_after_first_call(ScriptedProvider::scripted(vec![text_response("new")]));
    agent.set_provider_refresh(Some(refresh));

    assert_eq!(agent.run_turn("do the job").await.unwrap(), "new");
    assert_eq!(
        asked.load(Ordering::SeqCst),
        2,
        "asked before each model call"
    );
    assert_eq!(
        agent.last_cache_reset(),
        Some("routing"),
        "the swap is attributed like a turn-start routing swap"
    );
}

#[tokio::test]
async fn with_no_hook_the_turn_stays_on_its_model() {
    let mut agent = agent_on_old_model();
    let (refresh, asked) =
        switch_after_first_call(ScriptedProvider::scripted(vec![text_response("new")]));
    agent.set_provider_refresh(Some(refresh));
    // A one-turn model override turns the hook off for its turn.
    agent.set_provider_refresh(None);

    assert_eq!(agent.run_turn("do the job").await.unwrap(), "old");
    assert_eq!(asked.load(Ordering::SeqCst), 0);
}

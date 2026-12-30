//! Tools the Gatekeeper names while the first model call is running (ADR-047):
//! the call starts over with them, but never once something was said, never
//! for a tool the session lacks, and never for a call after the first.

use crate::helpers::{call, test_context, text_response, tool_call_response};
use async_trait::async_trait;
use regent_agent::{Agent, AgentConfig, EarlyTools};
use regent_kernel::{RegentError, ToolDefinition};
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, ProviderError};
use regent_store::Store;
use regent_tools::{ToolCatalog, ToolContext, ToolExecutor};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

struct Ok1;

#[async_trait]
impl ToolExecutor for Ok1 {
    async fn execute(&self, _args: Value, _ctx: &ToolContext) -> Result<String, RegentError> {
        Ok("1".into())
    }
}

/// `clock` is listed, `weather` waits behind `load_tools`.
fn catalog() -> Arc<ToolCatalog> {
    let mut catalog = ToolCatalog::new();
    for name in ["clock", "weather"] {
        let definition = ToolDefinition {
            name: name.into(),
            description: name.into(),
            parameters: json!({"type": "object"}),
            toolset: "test".into(),
        };
        catalog.register(definition, Arc::new(Ok1)).unwrap();
    }
    catalog.defer(&["weather".into()]).unwrap();
    Arc::new(catalog)
}

/// During call `at`, offers `offer`, then takes `rest` more to answer.
struct Offering {
    handle: OnceLock<EarlyTools>,
    at: usize,
    offer: &'static str,
    /// Said before the offer lands.
    says: Option<&'static str>,
    rest: Duration,
    /// The tools each call was sent with.
    seen: Mutex<Vec<Vec<String>>>,
}

#[async_trait]
impl ChatProvider for Offering {
    async fn complete(&self, _: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        unreachable!("the agent streams here")
    }

    async fn complete_streaming(
        &self,
        request: &ChatRequest,
        on_delta: &(dyn for<'a> Fn(&'a str) + Send + Sync),
    ) -> Result<ChatResponse, ProviderError> {
        let nth = {
            let mut seen = self.seen.lock().unwrap();
            seen.push(request.tools.iter().map(|t| t.name.clone()).collect());
            seen.len()
        };
        if nth == self.at {
            if let Some(words) = self.says {
                on_delta(words);
            }
            self.handle
                .get()
                .unwrap()
                .offer(vec![vec![self.offer.into()]]);
            tokio::time::sleep(self.rest).await;
        }
        // With `at: 2` the first call uses a tool, so there is a second.
        Ok(if nth == 1 && self.at == 2 {
            tool_call_response(vec![call("c1", "clock", json!({}))])
        } else {
            text_response("done")
        })
    }

    fn model(&self) -> &str {
        "offering"
    }
}

/// Runs one turn; gives the tools each model call was sent with.
async fn run(
    at: usize,
    offer: &'static str,
    says: Option<&'static str>,
) -> (Agent, Vec<Vec<String>>) {
    let provider = Arc::new(Offering {
        handle: OnceLock::new(),
        at,
        offer,
        says,
        rest: Duration::from_millis(50),
        seen: Mutex::default(),
    });
    let mut agent = Agent::new(
        provider.clone(),
        catalog(),
        Arc::new(Store::open_in_memory().unwrap()),
        test_context(),
        "system",
        AgentConfig::default(),
    )
    .unwrap()
    .with_delta_sink(Arc::new(|_| ()));
    provider.handle.set(agent.early_tools()).ok().unwrap();
    assert_eq!(agent.run_turn("will it rain?").await.unwrap(), "done");
    let seen = provider.seen.lock().unwrap().clone();
    (agent, seen)
}

fn has_weather(tools: &[String]) -> bool {
    tools.iter().any(|t| t == "weather")
}

#[tokio::test]
async fn the_first_call_starts_over_with_the_tool_it_was_about_to_need() {
    let (agent, seen) = run(1, "weather", None).await;
    assert_eq!(seen.len(), 2, "{seen:?}");
    assert!(!has_weather(&seen[0]) && has_weather(&seen[1]), "{seen:?}");
    assert_eq!(agent.last_cache_reset(), Some("tiering"));
    assert!(
        !agent.last_turn_usage_complete(),
        "the dropped call cost something"
    );
}

#[tokio::test]
async fn words_already_said_a_tool_it_lacks_or_a_later_call_change_nothing() {
    for (at, offer, says, calls) in [
        (1, "weather", Some("It "), 1),
        (1, "teleport", None, 1),
        (1, "clock", None, 1),
        (2, "weather", None, 2),
    ] {
        let (agent, seen) = run(at, offer, says).await;
        assert_eq!(seen.len(), calls, "{at} {offer} {says:?}: {seen:?}");
        assert!(
            !seen.iter().any(|tools| has_weather(tools)),
            "{offer}: {seen:?}"
        );
        assert_eq!(agent.last_cache_reset(), None);
    }
}

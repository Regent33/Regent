//! Ultra, the swarm and Thinking in the turn loop: who is told to work which
//! way, and who hears a model think.

use crate::helpers::{call, echo_catalog, test_context, text_response, tool_call_response};
use async_trait::async_trait;
use regent_agent::{Agent, AgentConfig, Swarm};
use regent_providers::{
    ChatProvider, ChatRequest, ChatResponse, Effort, ProviderError, ThinkingSink,
};
use regent_store::Store;
use serde_json::json;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex, RwLock};

/// Keeps every request; answers from a script, then "ok".
#[derive(Default)]
pub(crate) struct Keeps {
    pub(crate) seen: Mutex<Vec<ChatRequest>>,
    script: Mutex<VecDeque<ChatResponse>>,
}

#[async_trait]
impl ChatProvider for Keeps {
    async fn complete(&self, request: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        self.seen.lock().unwrap().push(request.clone());
        let next = self.script.lock().unwrap().pop_front();
        Ok(next.unwrap_or_else(|| text_response("ok")))
    }

    fn model(&self) -> &str {
        "keeps"
    }
}

impl Keeps {
    pub(crate) fn says(script: Vec<ChatResponse>) -> Arc<Self> {
        Arc::new(Self {
            script: Mutex::new(script.into()),
            ..Self::default()
        })
    }

    pub(crate) fn words(&self, request: usize) -> Vec<String> {
        self.seen.lock().unwrap()[request]
            .messages
            .iter()
            .map(|m| m.content.clone().unwrap_or_default())
            .collect()
    }
}

fn agent(provider: &Arc<Keeps>, store: &Arc<Store>, config: AgentConfig) -> Agent {
    Agent::new(
        Arc::clone(provider) as _,
        echo_catalog(),
        Arc::clone(store),
        test_context(),
        "system",
        config,
    )
    .unwrap()
}

fn set(effort: Effort) -> AgentConfig {
    AgentConfig {
        effort: Arc::new(RwLock::new(effort)),
        ultra: true,
        ..AgentConfig::default()
    }
}

const NOTE: &str = "Ultra is on";

#[tokio::test]
async fn an_ultra_turn_is_told_how_to_work_and_nothing_of_it_is_kept() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    let provider = Keeps::says(vec![tool_call_response(vec![call(
        "a",
        "echo",
        json!({"text": "x"}),
    )])]);
    let mut agent = agent(&provider, &store, set(Effort::Ultra));
    agent.run_turn("compare the two designs").await.unwrap();
    // Before the request, and still there after a step of work.
    for request in [0, 1] {
        let words = provider.words(request);
        assert!(words[0].contains(NOTE), "{words:?}");
        assert_eq!(words[1], "compare the two designs");
    }
    assert!(provider.words(0)[0].contains("Start no agents"));
    let kept = store.get_conversation(agent.session_id()).unwrap();
    let kept = kept.iter().filter_map(|row| row.message.content.as_deref());
    assert!(kept.into_iter().all(|text| !text.contains(NOTE)));
}

#[tokio::test]
async fn every_other_turn_is_exactly_what_it_was() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    for (effort, ultra) in [
        (Effort::Default, true),
        (Effort::Max, true),
        // Thinking turned off wins over a saved Ultra.
        (Effort::Ultra.when(false), true),
        // A voice call, a guest, an agent, a side call.
        (Effort::Ultra, false),
    ] {
        let provider = Keeps::says(vec![]);
        let config = AgentConfig {
            ultra,
            ..set(effort)
        };
        agent(&provider, &store, config)
            .run_turn("hi")
            .await
            .unwrap();
        assert_eq!(provider.words(0), ["hi"], "{effort:?}");
        assert_eq!(provider.seen.lock().unwrap()[0].effort, effort);
    }
}

/// Somebody on a call waits for the first word, so what the owner left to the
/// model is quick, until a step fails. What they set themselves always holds.
#[tokio::test]
async fn on_a_call_an_answer_is_quick_until_a_step_fails() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    let efforts = async |effort: Effort, tool: &str| {
        let step = call("a", tool, json!({"text": "x"}));
        let provider = Keeps::says(vec![tool_call_response(vec![step])]);
        let config = AgentConfig {
            quick: true,
            ultra: false,
            ..set(effort)
        };
        agent(&provider, &store, config)
            .run_turn("scroll down")
            .await
            .unwrap();
        let seen = provider.seen.lock().unwrap();
        seen.iter().map(|r| r.effort).collect::<Vec<_>>()
    };
    let default = Effort::Default;
    assert_eq!(efforts(default, "echo").await, [Effort::Low, Effort::Low]);
    assert_eq!(efforts(default, "no_such").await, [Effort::Low, default]);
    for set in [Effort::High, Effort::Off] {
        assert_eq!(efforts(set, "echo").await, [set, set]);
    }
}

/// The swarm switch works at any effort, Ultra keeps its own way of working,
/// and both are told the owner's number.
#[tokio::test]
async fn a_swarm_turn_is_told_how_many_agents_there_are() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    let first = async |effort: Effort, on: bool, ultra: bool| {
        let provider = Keeps::says(vec![]);
        let config = AgentConfig {
            swarm: Arc::new(RwLock::new(Swarm { on, agents: 8 })),
            ultra,
            ..set(effort)
        };
        let mut agent = agent(&provider, &store, config);
        agent.run_turn("compare the two designs").await.unwrap();
        provider.words(0)[0].clone()
    };
    let swarm = first(Effort::Default, true, true).await;
    assert!(swarm.contains("a swarm of 8 agents"), "{swarm}");
    assert!(
        swarm.contains("start no agents"),
        "simple things stay simple"
    );
    let ultra = first(Effort::Ultra, true, true).await;
    assert!(ultra.contains(NOTE) && !ultra.contains("swarm"), "{ultra}");
    let off = first(Effort::Ultra, false, true).await;
    assert!(off.contains("8 work at the same time"), "{off}");
    // A voice call, a guest or an agent is not told anything.
    let agent = first(Effort::Default, true, false).await;
    assert_eq!(agent, "compare the two designs");
}

/// A turn out of budget ends with a summary: that request too is told not to
/// think. At any other level it is left to the model, as before.
#[tokio::test]
async fn thinking_off_holds_for_the_summary_too() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    for (effort, summary) in [(Effort::Off, Effort::Off), (Effort::Ultra, Effort::Default)] {
        let step = call("a", "echo", json!({"text": "x"}));
        let provider = Keeps::says(vec![tool_call_response(vec![step])]);
        let config = AgentConfig {
            max_iterations: 1,
            ..set(effort)
        };
        let mut agent = agent(&provider, &store, config);
        agent.run_turn("compare the two designs").await.unwrap();
        let sent: Vec<_> = provider
            .seen
            .lock()
            .unwrap()
            .iter()
            .map(|r| r.effort)
            .collect();
        assert_eq!(sent, [effort, summary]);
    }
}

#[tokio::test]
async fn thinking_is_heard_while_the_switch_is_on_and_its_time_is_kept() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    let heard = Arc::new(Mutex::new(Vec::new()));
    let hears = Arc::clone(&heard);
    let config = AgentConfig {
        thinking_sink: Some(ThinkingSink::new(move |thought: &str, _| {
            hears.lock().unwrap().push(thought.to_owned());
        })),
        ..AgentConfig::default()
    };
    let shown = Arc::clone(&config.show_thinking);
    let thoughtful = || {
        let mut reply = text_response("42");
        reply.message.reasoning = Some("six times seven".into());
        reply
    };
    let provider = Keeps::says(vec![thoughtful(), thoughtful()]);
    let said = Arc::new(Mutex::new(String::new()));
    let says = Arc::clone(&said);
    let mut agent =
        agent(&provider, &store, config).with_delta_sink(Arc::new(move |text: &str| {
            says.lock().unwrap().push_str(text)
        }));

    agent.run_turn("6 x 7?").await.unwrap();
    assert!(heard.lock().unwrap().is_empty(), "the switch is off");
    shown.store(true, std::sync::atomic::Ordering::Relaxed);
    agent.run_turn("again?").await.unwrap();
    assert_eq!(*heard.lock().unwrap(), ["six times seven"]);
    assert_eq!(*said.lock().unwrap(), "4242", "never as the reply");

    let rows = store.get_conversation(agent.session_id()).unwrap();
    let ms: Vec<_> = rows.iter().map(|row| row.message.reasoning_ms).collect();
    assert_eq!(ms[..3], [None, None, None]);
    assert!(ms[3].is_some(), "{ms:?}");
}

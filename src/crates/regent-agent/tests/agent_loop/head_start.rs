//! The model asked before the person has certainly finished (a call): the turn
//! takes that answer when it asks for exactly the same thing, and otherwise
//! nothing of it is left. No tool runs, and nothing is stored, before the turn.

use crate::helpers::{self, WordByWord, test_context, text_response, tool_call_response};
use async_trait::async_trait;
use regent_agent::{Agent, AgentConfig, Heard};
use regent_kernel::{RegentError, ToolDefinition};
use regent_providers::{ChatProvider, ChatResponse, ProviderError};
use regent_store::Store;
use regent_tools::{ToolCatalog, ToolContext, ToolExecutor};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

struct Lamp(Arc<AtomicUsize>);
#[async_trait]
impl ToolExecutor for Lamp {
    async fn execute(&self, _: Value, _: &ToolContext) -> Result<String, RegentError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(json!({"lamp": "on"}).to_string())
    }
}

struct Call {
    agent: Agent,
    model: Arc<WordByWord>,
    store: Arc<Store>,
    /// What the turn said, word by word.
    heard: Arc<Mutex<Vec<String>>>,
    lamp: Arc<AtomicUsize>,
}

type Script = Vec<Result<ChatResponse, ProviderError>>;

fn call(script: Script, slow: bool) -> Call {
    let store = Arc::new(Store::open_in_memory().unwrap());
    let lamp = Arc::new(AtomicUsize::new(0));
    let mut catalog = ToolCatalog::new();
    for name in ["lamp_on", "current_time"] {
        let definition = ToolDefinition {
            name: name.into(),
            description: name.into(),
            parameters: json!({"type": "object"}),
            toolset: "test".into(),
        };
        catalog
            .register(definition, Arc::new(Lamp(Arc::clone(&lamp))))
            .unwrap();
    }
    let model = Arc::new(WordByWord {
        script: Mutex::new(script),
        slow,
        ..WordByWord::default()
    });
    let heard = Arc::new(Mutex::new(Vec::new()));
    let agent = Agent::new(
        Arc::clone(&model) as Arc<dyn ChatProvider>,
        Arc::new(catalog),
        Arc::clone(&store),
        test_context(),
        "system",
        AgentConfig::default(),
    )
    .unwrap()
    .with_delta_sink({
        let heard = Arc::clone(&heard);
        Arc::new(move |word: &str| heard.lock().unwrap().push(word.to_owned()))
    });
    Call {
        agent,
        model,
        store,
        heard,
        lamp,
    }
}

fn nobody() -> Heard {
    Arc::new(|_| {})
}

fn says(text: &str) -> Result<ChatResponse, ProviderError> {
    Ok(text_response(text))
}

fn stored(call: &Call) -> Vec<String> {
    let rows = call
        .store
        .get_conversation(call.agent.session_id())
        .unwrap();
    rows.into_iter().filter_map(|r| r.message.content).collect()
}

#[tokio::test]
async fn the_turn_takes_the_answer_already_begun() {
    for slow in [false, true] {
        let mut c = call(vec![says("Paris is the capital.")], slow);
        let early = Arc::new(Mutex::new(Vec::new()));
        let ready = Arc::clone(&early);
        let ready: Heard =
            Arc::new(move |w| ready.lock().unwrap().push(w.unwrap_or("|").to_owned()));
        assert!(
            c.agent
                .head_start("What is the capital of France?", ready)
                .await
        );
        if !slow {
            tokio::time::sleep(Duration::from_millis(20)).await;
            assert_eq!(early.lock().unwrap().concat(), "Paris is the capital.|");
        }
        assert!(stored(&c).is_empty(), "nothing is stored before the turn");
        assert!(
            c.heard.lock().unwrap().is_empty(),
            "nothing is said before the turn"
        );

        let reply = c.agent.run_turn("What is the capital of France?").await;
        assert_eq!(reply.unwrap(), "Paris is the capital.");
        assert_eq!(c.model.asked.lock().unwrap().len(), 1, "asked once");
        assert_eq!(
            c.heard.lock().unwrap().join("|"),
            "Paris |is |the |capital."
        );
        assert_eq!(
            stored(&c),
            ["What is the capital of France?", "Paris is the capital."]
        );
    }
}

#[tokio::test]
async fn words_that_went_on_leave_nothing_of_the_earlier_answer() {
    let mut c = call(vec![says("Which one?"), says("It closes at six.")], true);
    assert!(c.agent.head_start("When does it close", nobody()).await);
    tokio::task::yield_now().await;
    let reply = c.agent.run_turn("When does it close on Friday?").await;
    assert_eq!(reply.unwrap(), "It closes at six.");
    assert_eq!(
        c.model.cut.load(Ordering::SeqCst),
        1,
        "the first request was stopped"
    );
    assert_eq!(c.heard.lock().unwrap().concat(), "It closes at six.");
    assert_eq!(
        stored(&c),
        ["When does it close on Friday?", "It closes at six."]
    );
}

#[tokio::test]
async fn the_same_words_ask_again_when_anything_else_changed() {
    let mut c = call(vec![says("Early."), says("With the note.")], false);
    assert!(c.agent.head_start("Hello there", nobody()).await);
    tokio::task::yield_now().await;
    let notes = c.agent.context_notes();
    notes.push_once("k", regent_agent::ContextNotes::NEXT, "It is late.".into());
    let reply = c.agent.run_turn("Hello there").await;
    assert_eq!(reply.unwrap(), "With the note.");
    assert_eq!(c.heard.lock().unwrap().concat(), "With the note.");
}

/// Each one is a request to the owner's model.
#[tokio::test]
async fn at_most_one_request_is_wasted_on_a_turn() {
    let mut c = call(vec![says("Half."), says("Whole."), says("Next.")], true);
    assert!(c.agent.head_start("Turn it", nobody()).await);
    tokio::task::yield_now().await;
    for more in ["Turn it up", "Turn it up a", "Turn it up a little"] {
        assert!(!c.agent.head_start(more, nobody()).await, "{more}");
    }
    let reply = c.agent.run_turn("Turn it up a little").await;
    assert_eq!(reply.unwrap(), "Whole.");
    assert_eq!(
        *c.model.asked.lock().unwrap(),
        ["Turn it", "Turn it up a little"]
    );
    assert_eq!(c.model.cut.load(Ordering::SeqCst), 1);
    // The next thing said has its own.
    assert!(c.agent.head_start("And now?", nobody()).await);
    assert_eq!(c.agent.run_turn("And now?").await.unwrap(), "Next.");
    assert_eq!(c.model.asked.lock().unwrap().len(), 3);
}

#[tokio::test]
async fn a_tool_runs_only_once_the_turn_is_real() {
    let ask = || {
        Ok(tool_call_response(vec![helpers::call(
            "call_1",
            "lamp_on",
            json!({}),
        )]))
    };
    let mut c = call(vec![ask(), says("The lamp is on.")], false);
    assert!(c.agent.head_start("Turn on the lamp", nobody()).await);
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert_eq!(c.lamp.load(Ordering::SeqCst), 0, "still only talk");
    assert_eq!(
        c.agent.run_turn("Turn on the lamp").await.unwrap(),
        "The lamp is on."
    );
    assert_eq!(c.lamp.load(Ordering::SeqCst), 1);
    assert_eq!(
        c.model.asked.lock().unwrap().len(),
        2,
        "one for the call, one for its result"
    );
}

#[tokio::test]
async fn a_failed_head_start_costs_the_turn_nothing() {
    let refused = Err(ProviderError::Api {
        status: 500,
        body: "busy".into(),
    });
    let mut c = call(vec![refused, says("Here you go.")], false);
    assert!(c.agent.head_start("Hello there", nobody()).await);
    assert_eq!(
        c.agent.run_turn("Hello there").await.unwrap(),
        "Here you go."
    );
}

#[tokio::test]
async fn what_was_read_ahead_is_in_both_requests() {
    let mut c = call(vec![says("It's noon.")], false);
    assert!(c.agent.prefetch("current_time", json!({})).await);
    assert!(c.agent.head_start("What time is it?", nobody()).await);
    assert_eq!(
        c.agent.run_turn("What time is it?").await.unwrap(),
        "It's noon."
    );
    assert_eq!(c.model.asked.lock().unwrap().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn an_answer_nobody_came_for_is_let_go() {
    let mut c = call(vec![says("Old."), says("New.")], false);
    assert!(c.agent.head_start("Hello there", nobody()).await);
    tokio::time::sleep(Duration::from_secs(30)).await;
    assert_eq!(c.agent.run_turn("Hello there").await.unwrap(), "New.");
}

//! The agents a turn starts with `delegate_task`: they run on the model the
//! turn runs on now, and one token limit covers the whole message.

use crate::helpers::{
    ScriptedProvider, call, constitution_room, echo_catalog, test_context, text_response,
    tool_call_response,
};
use async_trait::async_trait;
use regent_agent::{
    Agent, AgentConfig, CompressionConfig, DelegateTool, DelegationConfig, SideModel,
};
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, ProviderError};
use regent_store::Store;
use regent_tools::ToolCatalog;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

/// Costs 15 tokens a call. An agent never ends by itself; the chat's own
/// answers come from `turns`, one `delegate_task` call each, then "done".
struct Model {
    name: &'static str,
    turns: Mutex<Vec<Value>>,
    asked_by_agents: Mutex<Vec<String>>,
    own: Mutex<usize>,
}

const COST: u64 = 15;

impl Model {
    fn new(name: &'static str, mut turns: Vec<Value>) -> Arc<Self> {
        turns.reverse();
        Arc::new(Self {
            name,
            turns: Mutex::new(turns),
            asked_by_agents: Mutex::default(),
            own: Mutex::default(),
        })
    }

    fn agent_calls(&self) -> usize {
        self.asked_by_agents.lock().unwrap().len()
    }

    fn spent(&self) -> u64 {
        (self.agent_calls() + *self.own.lock().unwrap()) as u64 * COST
    }
}

#[async_trait]
impl ChatProvider for Model {
    async fn complete(&self, request: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        let cheap = |mut reply: ChatResponse| {
            (reply.usage.prompt_tokens, reply.usage.completion_tokens) = (10, 5);
            Ok(reply)
        };
        if request.system.contains("focused worker agent") {
            let brief = request.messages[0].content.clone().unwrap_or_default();
            self.asked_by_agents.lock().unwrap().push(brief);
            if request.tools.is_empty() {
                return cheap(text_response("as far as I got"));
            }
            let step = json!({"text": self.agent_calls()});
            return cheap(tool_call_response(vec![call("e", "echo", step)]));
        }
        *self.own.lock().unwrap() += 1;
        if request.tools.is_empty() {
            return cheap(text_response("summed up"));
        }
        match self.turns.lock().unwrap().pop() {
            Some(args) => cheap(tool_call_response(vec![call("d", "delegate_task", args)])),
            None => cheap(text_response("done")),
        }
    }

    fn model(&self) -> &str {
        self.name
    }
}

/// A chat whose agents were set up with `model`, as at the start of a session.
fn chat(model: &Arc<Model>, limit: Option<u32>) -> (Agent, Arc<Store>) {
    chat_with(model, limit, SideModel::default())
}

fn chat_with(model: &Arc<Model>, limit: Option<u32>, for_agents: SideModel) -> (Agent, Arc<Store>) {
    let store = Arc::new(Store::open_in_memory().unwrap());
    let mut catalog = ToolCatalog::new();
    let config = DelegationConfig {
        max_turn_tokens: limit,
        model: for_agents,
        ..DelegationConfig::default()
    };
    let agents = echo_catalog();
    DelegateTool::new(Arc::clone(model) as _, Arc::clone(&store), agents, config)
        .register(&mut catalog)
        .unwrap();
    let config = AgentConfig {
        max_turn_tokens: limit,
        ..AgentConfig::default()
    };
    let agent = Agent::new(
        Arc::clone(model) as _,
        Arc::new(catalog),
        Arc::clone(&store),
        test_context(),
        "system",
        config,
    );
    (agent.unwrap(), store)
}

#[tokio::test]
async fn after_a_model_switch_the_agents_run_on_the_new_model_too() {
    let old = Model::new("old", vec![]);
    let new = Model::new("new", vec![json!({"goal": "read it"})]);
    let (mut chat, _store) = chat(&old, Some(60));
    chat.set_provider(Arc::clone(&new) as _);
    chat.run_turn("compare the two designs").await.unwrap();
    assert_eq!(old.agent_calls(), 0, "the old model is out");
    assert!(new.agent_calls() > 0);
}

/// `model.agents`. The chat itself stays on its own.
#[tokio::test]
async fn agents_run_on_the_model_the_owner_set_for_them() {
    let chats = Model::new("chats", vec![json!({"goal": "read it"})]);
    let theirs = Model::new("theirs", vec![]);
    let set = Arc::clone(&theirs);
    let for_agents = SideModel::new(move || Some(Arc::clone(&set) as _));
    let (mut chat, _store) = chat_with(&chats, Some(60), for_agents);
    assert_eq!(chat.run_turn("compare the two").await.unwrap(), "summed up");
    assert!(theirs.agent_calls() > 0);
    assert_eq!(chats.agent_calls(), 0);
}

/// Ultra starts agents, then one that checks. Before, every such call got the
/// whole limit again.
#[tokio::test]
async fn one_limit_covers_the_message_however_often_it_starts_agents() {
    let limit = 300;
    let turns = (0..6).map(|n| json!({"tasks": [format!("a{n}"), format!("b{n}")]}));
    let model = Model::new("m", turns.collect());
    let (mut chat, _store) = chat(&model, Some(limit));
    let reply = chat.run_turn("compare the two designs").await.unwrap();
    assert_eq!(reply, "summed up", "the turn ends with a summary");
    // Over it by what was under way: a call and a summary for each agent, and
    // the chat's own summary.
    let most = u64::from(limit) + 5 * COST;
    assert!(model.spent() <= most, "{} of {limit}", model.spent());
    assert!(model.spent() >= u64::from(limit));
}

#[tokio::test]
async fn agents_still_waiting_when_the_limit_is_used_up_never_start() {
    let tasks: Vec<String> = (0..20).map(|n| format!("part {n}")).collect();
    let model = Model::new("m", vec![json!({ "tasks": tasks })]);
    let (mut chat, store) = chat(&model, Some(150));
    chat.run_turn("compare them all").await.unwrap();
    let mut started = model.asked_by_agents.lock().unwrap().clone();
    started.sort();
    started.dedup();
    assert_eq!(started.len(), 3, "{started:?}");
    // The chat is told, so it can say what is missing.
    let rows = store.get_conversation(chat.session_id()).unwrap();
    let said = rows.iter().filter_map(|row| row.message.content.as_deref());
    assert!(said.into_iter().any(|text| text.contains("not started")));
}

/// What the App shows as the message's tokens. Before, only the chat's own.
#[tokio::test]
async fn the_tokens_shown_for_a_message_include_its_agents() {
    let model = Model::new("m", vec![json!({"tasks": ["one", "two"]})]);
    let (mut chat, _store) = chat(&model, Some(200));
    chat.run_turn("compare them").await.unwrap();
    assert!(model.agent_calls() > 0);
    let (read, written) = chat.last_turn_usage();
    assert_eq!(u64::from(read + written), model.spent());
    assert!(chat.last_turn_usage_complete());
}

#[tokio::test]
async fn the_next_message_starts_counting_again() {
    let model = Model::new("m", vec![json!({"goal": "one"}), json!({"goal": "two"})]);
    let (mut chat, _store) = chat(&model, Some(60));
    for _ in 0..2 {
        let before = model.agent_calls();
        chat.run_turn("go").await.unwrap();
        assert!(model.agent_calls() > before, "an agent worked");
    }
}

/// Shortening the chat asks the model too (28 tokens here): with the step
/// after it (15) the message is at its limit, and ends with a summary.
#[tokio::test]
async fn what_shortening_the_chat_costs_counts_as_well() {
    let step = tool_call_response(vec![call("e", "echo", json!({"text": "x"}))]);
    let model = ScriptedProvider::scripted(vec![
        text_response("one"),
        text_response("two"),
        text_response("the chat so far"),
        step,
        text_response("done"),
    ]);
    let config = AgentConfig {
        max_turn_tokens: Some(40),
        max_context_tokens: 500 + constitution_room(),
        compression: CompressionConfig {
            protect_last_n: 2,
            ..Default::default()
        },
        ..AgentConfig::default()
    };
    let store = Arc::new(Store::open_in_memory().unwrap());
    let kept = Arc::clone(&store);
    let mut chat = Agent::new(
        model,
        echo_catalog(),
        store,
        test_context(),
        "system",
        config,
    )
    .unwrap();
    for _ in 0..3 {
        chat.run_turn(&"x".repeat(400)).await.unwrap();
    }
    let turns = kept.turns_for_session(chat.session_id()).unwrap();
    assert_eq!(turns.last().unwrap().outcome, "budget_exhausted");
}

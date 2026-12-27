//! A point that lands with a `say` is the whole answer: spoken, kept, and the
//! turn ends without a second model call. Anything less asks the model again.

use crate::helpers::{ScriptedProvider, call, test_context, text_response, tool_call_response};
use async_trait::async_trait;
use regent_agent::{Agent, AgentConfig};
use regent_kernel::{RegentError, Role, ToolDefinition};
use regent_store::Store;
use regent_tools::{ToolCatalog, ToolContext, ToolExecutor};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

/// A `point_at` or `show_media` that lands, or misses when `found` is false.
struct Pointer {
    found: bool,
    shows: &'static str,
}

#[async_trait]
impl ToolExecutor for Pointer {
    async fn execute(&self, _args: Value, _ctx: &ToolContext) -> Result<String, RegentError> {
        Ok(if self.found {
            json!({self.shows: {"label": "Layout"}}).to_string()
        } else {
            json!({"error": "could not find it on screen"}).to_string()
        })
    }
}

fn agent(store: &Arc<Store>, found: bool, replies: Vec<regent_providers::ChatResponse>) -> Agent {
    let mut catalog = ToolCatalog::new();
    for (name, shows) in [("point_at", "point"), ("show_media", "media")] {
        let definition = ToolDefinition {
            name: name.into(),
            description: name.into(),
            parameters: json!({"type": "object"}),
            toolset: "screen".into(),
        };
        catalog
            .register(definition, Arc::new(Pointer { found, shows }))
            .unwrap();
    }
    Agent::new(
        ScriptedProvider::scripted(replies),
        Arc::new(catalog),
        Arc::clone(store),
        test_context(),
        "system",
        AgentConfig::default(),
    )
    .unwrap()
}

fn point(say: &str) -> regent_providers::ChatResponse {
    let args = json!({"target": "the Layout tab", "name": "Layout", "say": say});
    tool_call_response(vec![call("p1", "point_at", args)])
}

#[tokio::test]
async fn a_landed_point_with_words_is_the_whole_answer_in_one_call() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    // One scripted reply: a second model call would find none and fail.
    let mut agent = agent(&store, true, vec![point("That's the Layout tab, up top.")]);
    let streamed = Arc::new(Mutex::new(String::new()));
    let sink = Arc::clone(&streamed);
    agent = agent.with_delta_sink(Arc::new(move |d: &str| sink.lock().unwrap().push_str(d)));

    let reply = agent.run_turn("where is page layout?").await.unwrap();
    assert_eq!(reply, "That's the Layout tab, up top.");
    assert_eq!(
        *streamed.lock().unwrap(),
        "That's the Layout tab, up top.",
        "a call speaks it"
    );
    let rows = store.get_conversation(agent.session_id()).unwrap();
    let roles: Vec<Role> = rows.iter().map(|r| r.message.role).collect();
    assert_eq!(
        roles,
        [Role::User, Role::Assistant, Role::Tool, Role::Assistant]
    );
}

#[tokio::test]
async fn a_missed_point_or_no_words_asks_the_model_again() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    let replies = vec![
        point("That's the Layout tab."),
        text_response("I couldn't spot it."),
    ];
    let mut missed = agent(&store, false, replies);
    assert_eq!(
        missed.run_turn("where?").await.unwrap(),
        "I couldn't spot it."
    );

    let replies = vec![point(""), text_response("It's the Layout tab.")];
    let mut quiet = agent(&store, true, replies);
    assert_eq!(
        quiet.run_turn("where?").await.unwrap(),
        "It's the Layout tab."
    );
}

/// "Show me a red panda": the picture and its words are one answer too, alone
/// or beside a point.
#[tokio::test]
async fn a_shown_picture_with_words_is_the_whole_answer_in_one_call() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    let picture = json!({"kind": "image", "query": "red panda", "say": "Here's a red panda."});
    let both = tool_call_response(vec![
        call("m1", "show_media", picture),
        call(
            "p1",
            "point_at",
            json!({"say": "And that's the Layout tab."}),
        ),
    ]);
    let mut agent = agent(&store, true, vec![both]);
    assert_eq!(
        agent.run_turn("show me a red panda").await.unwrap(),
        "Here's a red panda. And that's the Layout tab."
    );
}

/// Steps they do themselves: each is said as its mark goes up, while the next
/// waits. One that can't be found stops the list, and the model takes over.
#[tokio::test]
async fn a_walkthrough_says_each_step_as_it_lands() {
    let step = |id: &str, say: &str, wait: bool| {
        call(
            id,
            "point_at",
            json!({"target": say, "say": say, "wait": wait}),
        )
    };
    let steps = || {
        tool_call_response(vec![
            step("s1", "Click File", true),
            step("s2", "Now pick Export.", false),
        ])
    };
    for (found, replies, streamed) in [
        (true, vec![steps()], " Click File. Now pick Export."),
        (
            false,
            vec![steps(), text_response("I lost it.")],
            "I lost it.",
        ),
    ] {
        let store = Arc::new(Store::open_in_memory().unwrap());
        let heard = Arc::new(Mutex::new(String::new()));
        let sink = Arc::clone(&heard);
        let mut agent = agent(&store, found, replies)
            .with_delta_sink(Arc::new(move |d: &str| sink.lock().unwrap().push_str(d)));
        agent.run_turn("show me how to export").await.unwrap();
        assert!(heard.lock().unwrap().ends_with(streamed), "{heard:?}");
        let rows = store.get_conversation(agent.session_id()).unwrap();
        let second = rows
            .iter()
            .find(|r| r.message.tool_call_id.as_deref() == Some("s2"))
            .and_then(|r| r.message.content.clone())
            .unwrap();
        assert_eq!(second.contains("not_done"), !found, "{second}");
    }
}

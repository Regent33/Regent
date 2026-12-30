//! What is said with a step on the screen that is not the last one: it is heard,
//! and the turn goes on.

use crate::helpers::{ScriptedProvider, call, test_context, text_response, tool_call_response};
use async_trait::async_trait;
use regent_agent::{Agent, AgentConfig};
use regent_kernel::{RegentError, Role, ToolDefinition};
use regent_store::Store;
use regent_tools::{ToolCatalog, ToolContext, ToolExecutor};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

/// The screen's tool, with every step known to have worked.
struct Hands;

#[async_trait]
impl ToolExecutor for Hands {
    async fn execute(&self, _: Value, _: &ToolContext) -> Result<String, RegentError> {
        Ok(json!({"ok": true, "done": true}).to_string())
    }
}

/// What was said, and how many steps were done, for `words` with this script.
async fn said_for(words: &str, replies: Vec<regent_providers::ChatResponse>) -> (String, usize) {
    let mut catalog = ToolCatalog::new();
    for (name, toolset) in [("computer_use", "computer"), ("play", "media")] {
        let definition = ToolDefinition {
            name: name.into(),
            description: "made up".into(),
            parameters: json!({"type": "object"}),
            toolset: toolset.into(),
        };
        catalog.register(definition, Arc::new(Hands)).unwrap();
    }
    let store = Arc::new(Store::open_in_memory().unwrap());
    let streamed = Arc::new(Mutex::new(String::new()));
    let sink = Arc::clone(&streamed);
    let mut agent = Agent::new(
        ScriptedProvider::scripted(replies),
        Arc::new(catalog),
        Arc::clone(&store),
        test_context(),
        "system",
        AgentConfig::default(),
    )
    .unwrap()
    .with_delta_sink(Arc::new(move |d: &str| sink.lock().unwrap().push_str(d)));
    agent.run_turn(words).await.unwrap();
    let rows = store.get_conversation(agent.session_id()).unwrap();
    let steps = rows.iter().filter(|r| r.message.role == Role::Tool).count();
    let said = streamed.lock().unwrap().clone();
    (said, steps)
}

fn step(args: Value) -> regent_providers::ChatResponse {
    tool_call_response(vec![call("s", "computer_use", args)])
}

/// "I'll draw a simple house in Paint now", and Paint stood there empty: twice
/// in a row on the owner's own screen, 2026-12-27.
#[tokio::test]
async fn words_about_what_comes_next_are_said_and_the_turn_goes_on() {
    let open = |say: &str| step(json!({"action": "open", "name": "Paint", "say": say}));
    let draw = || step(json!({"action": "drag", "say": "There is your house."}));
    let promised = vec![
        open("I\u{2019}ll draw a simple house in Paint now."),
        draw(),
    ];
    let (said, steps) = said_for("Draw a house in Paint.", promised).await;
    assert_eq!(steps, 2);
    assert_eq!(
        said,
        "I\u{2019}ll draw a simple house in Paint now. There is your house."
    );

    // Not a promise, and still only the first half of what they asked: then it
    // isn't said either. "I couldn't open Paint", heard while Paint opened.
    let half = vec![open("Paint is open."), draw()];
    assert_eq!(
        said_for("Open Paint and draw a house.", half).await,
        ("There is your house.".into(), 2)
    );

    // One dot, and "I'm sketching the three figures" (2026-12-28).
    let dot = step(json!({"action": "click", "say": "I\u{2019}m sketching it on the canvas."}));
    let (said, steps) = said_for("Draw a cat.", vec![dot, draw()]).await;
    assert_eq!(steps, 2);
    assert!(said.ends_with("There is your house."), "{said}");

    // Nor is scrolling there all of it.
    let there = step(json!({"action": "scroll", "say": "I scrolled to the order."}));
    let (said, steps) = said_for("Scroll down and sign for it.", vec![there, draw()]).await;
    assert_eq!((said.as_str(), steps), ("There is your house.", 2));

    // All they asked: one step, one model call.
    let all = vec![open("Paint is open.")];
    assert_eq!(
        said_for("Open Paint.", all).await,
        ("Paint is open.".into(), 1)
    );
    let click = step(
        json!({"action": "click", "target": "Green", "say": "I ticked it and pressed green."}),
    );
    assert_eq!(
        said_for("Tick news and press green.", vec![click]).await.1,
        1
    );
}

/// What it says while it works on is heard before the work, and never ends it.
#[tokio::test]
async fn words_for_the_meantime_are_heard_first_and_end_nothing() {
    let first = step(json!({"action": "drag", "meanwhile": "Drawing the cat now."}));
    let last =
        step(json!({"action": "drag", "then": [{"action": "say", "text": "There she is."}]}));
    let (said, steps) = said_for("Draw a cat.", vec![first, last]).await;
    assert_eq!(
        (said.as_str(), steps),
        ("Drawing the cat now. There she is.", 2)
    );
}

/// Seven times in one call, with `play` at hand (owner, 2026-12-30).
#[tokio::test]
async fn a_song_it_says_it_cannot_play_is_played() {
    let no = "I can\u{2019}t start it on YouTube. If you upload your copy, I can play it.";
    let no = || text_response(no);
    let plays = tool_call_response(vec![call("p", "play", json!({"query": "Don't Matter"}))]);
    let there = text_response("Here it is.");
    let (said, steps) = said_for("Please play it.", vec![no(), plays, there]).await;
    assert_eq!(steps, 1);
    assert!(said.ends_with("Here it is."), "{said}");
    // Once: a model that insists isn't asked for ever.
    assert_eq!(said_for("Please play it.", vec![no(), no()]).await.1, 0);
}

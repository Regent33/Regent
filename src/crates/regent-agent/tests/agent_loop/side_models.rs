//! A long chat is shortened by the model the owner set for it, and by the
//! chat's own when that one can't.

use crate::helpers::{
    ScriptedProvider, constitution_room, echo_catalog, test_context, text_response,
};
use regent_agent::{Agent, AgentConfig, CompressionConfig, SideModel};
use regent_store::Store;
use std::sync::Arc;

/// Three long messages, the third of which makes the chat too long. A model
/// that is asked more often than it has answers fails the test.
async fn shortened(own: Vec<&str>, side: Vec<&str>) -> String {
    let says = |lines: Vec<&str>| {
        ScriptedProvider::scripted(lines.into_iter().map(text_response).collect())
    };
    let side = says(side);
    let config = AgentConfig {
        max_context_tokens: 500 + constitution_room(),
        compression: CompressionConfig {
            protect_last_n: 2,
            ..Default::default()
        },
        summary_model: SideModel::new(move || Some(Arc::clone(&side) as _)),
        ..AgentConfig::default()
    };
    let store = Arc::new(Store::open_in_memory().unwrap());
    let kept = Arc::clone(&store);
    let mut chat = Agent::new(
        says(own),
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
    let rows = kept.get_conversation(chat.session_id()).unwrap();
    rows.iter()
        .filter_map(|row| row.message.content.clone())
        .collect()
}

#[tokio::test]
async fn the_model_set_for_summaries_writes_them() {
    let chat = shortened(vec!["one", "two", "three"], vec!["the short of it"]).await;
    assert!(chat.contains("the short of it"), "{chat}");
}

#[tokio::test]
async fn when_it_cannot_the_chats_own_does() {
    let chat = shortened(vec!["one", "two", "my own summary", "three"], vec![]).await;
    assert!(chat.contains("my own summary"), "{chat}");
}

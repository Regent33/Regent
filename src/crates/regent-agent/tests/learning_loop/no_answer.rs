//! What isn't worth a review.

use crate::context;
use regent_agent::{Agent, AgentConfig, ReviewSetup};
use regent_providers::{ChatProvider, Unavailable};
use regent_skills::REVIEW_SYSTEM_PROMPT;
use regent_store::Store;
use regent_tools::ToolCatalog;
use std::sync::Arc;

// With no key the only question fails, and there is nothing to learn from it:
// a review would be a second call that fails as well, while the terminal waits.
#[tokio::test]
async fn a_question_that_got_no_answer_is_not_reviewed() {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open(&dir.path().join("state.db")).unwrap());
    let mut agent = Agent::new(
        Arc::new(Unavailable::new("m", "no key")) as Arc<dyn ChatProvider>,
        Arc::new(ToolCatalog::new()),
        store,
        context(),
        "main system prompt",
        AgentConfig::default(),
    )
    .unwrap()
    .with_background_review(ReviewSetup {
        catalog: Arc::new(ToolCatalog::new()),
        system_prompt: REVIEW_SYSTEM_PROMPT.to_owned(),
        max_iterations: 8,
        min_new_messages: 50,
        provider: None,
    });

    agent.run_turn("hello").await.unwrap_err();
    assert!(agent.flush_review().is_none());
}

//! A setting changed while a chat is open holds from its next message. The App
//! has always said so; the size and spending settings were read once at start.

use crate::helpers::{ScriptedProvider, make_session_manager};
use regent_deacon::DeaconConfig;
use tempfile::TempDir;

#[tokio::test]
async fn an_open_chat_takes_a_new_context_size_with_its_next_message() {
    let dir = TempDir::new().unwrap();
    let replies = ["one", "two"].map(ScriptedProvider::text_reply);
    let (sm, _rx) = make_session_manager(&dir, ScriptedProvider::with(replies.into()));
    let sid = sm.create_session().await.unwrap();
    sm.run_turn(&sid, "hello").await.unwrap();
    let before = sm.last_turn_usage(&sid).await.unwrap().2;
    assert_ne!(before, 48_000);

    let yaml = "context: {max_tokens: 48000}\n";
    let cfg: DeaconConfig = serde_yaml::from_str(yaml).unwrap();
    sm.set_limits(&cfg);
    sm.bump_routing();
    sm.run_turn(&sid, "again").await.unwrap();
    assert_eq!(sm.last_turn_usage(&sid).await.unwrap().2, 48_000);
}

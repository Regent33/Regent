//! "AI video or Regent Create?", from the model's call to the client and back.
//! No provider is chosen in here, so nothing can be sent or spent.

use crate::helpers::{ScriptedProvider, make_session_manager};
use crate::questions::wait_for;
use regent_deacon::SessionManager;
use regent_kernel::{Answer, ChatMessage, QuestionnaireAnswer, Role, SessionId, ToolCall};
use regent_providers::ChatResponse;
use serde_json::{Value, json};
use std::sync::Arc;
use tempfile::TempDir;
use tokio::sync::mpsc::UnboundedReceiver;

fn calls(name: &str, args: &Value) -> ChatResponse {
    let call = ToolCall {
        id: format!("call-{name}"),
        name: name.into(),
        arguments: args.to_string(),
    };
    ChatResponse {
        message: ChatMessage::assistant(None, vec![call]),
        usage: or_core::TokenUsage::default(),
        finish_reason: Some("tool_calls".into()),
    }
}

/// An engine whose model does what the `create` skill says for a request that
/// could mean either.
fn engine(dir: &TempDir) -> (Arc<SessionManager>, UnboundedReceiver<String>) {
    let mut script = vec![
        calls("load_tools", &json!({"names": ["video_generation"]})),
        calls(
            "video_generation",
            &json!({"prompt": "a promo for my cafe", "ask_which": true}),
        ),
    ];
    script.extend((0..4).map(|_| ScriptedProvider::text_reply("done")));
    make_session_manager(dir, ScriptedProvider::with(script))
}

fn turn(sm: &Arc<SessionManager>, sid: &SessionId) -> tokio::task::JoinHandle<()> {
    let (sm, sid) = (Arc::clone(sm), sid.clone());
    tokio::spawn(async move {
        sm.run_turn(&sid, "make me a promo video").await.unwrap();
    })
}

/// What the video tool told the model.
fn told(sm: &SessionManager, sid: &SessionId) -> String {
    let rows = sm.store_handle().get_conversation(sid).unwrap();
    rows.into_iter()
        .filter(|row| row.message.role == Role::Tool)
        .filter_map(|row| row.message.content)
        .next_back()
        .expect("the tool answered")
}

#[tokio::test]
async fn the_app_and_the_cli_show_the_question_as_a_card() {
    let dir = TempDir::new().unwrap();
    let (sm, mut rx) = engine(&dir);
    sm.declare_capabilities(&["questions".to_owned()]);
    let sid = sm.create_session().await.unwrap();
    let turn = turn(&sm, &sid);

    let sent = wait_for(&mut rx, "question.request").await;
    assert_eq!(sent["params"]["session_id"], sid.to_string());
    let card = &sent["params"]["questionnaire"];
    let question = &card["questions"][0];
    assert_eq!(question["prompt"], "AI video or Regent Create?");
    assert_eq!(question["options"][0]["label"], "Regent Create");
    assert_eq!(question["options"][1]["label"], "AI video");

    let picked = Answer::Selected {
        option_ids: vec!["create".to_owned()],
    };
    let answer = QuestionnaireAnswer {
        questionnaire_id: card["id"].as_str().unwrap().to_owned(),
        answers: vec![("kind".to_owned(), picked)],
        cancelled: false,
    };
    assert!(sm.resolve_question(&sid, answer).await);
    turn.await.unwrap();
    assert!(told(&sm, &sid).contains("Make it with create_project"));
}

/// `regent ask --yes` and older clients: a bare yes picks neither kind.
#[tokio::test]
async fn without_cards_it_is_text_and_a_bare_yes_is_no_pick() {
    let dir = TempDir::new().unwrap();
    let (sm, mut rx) = engine(&dir);
    let sid = sm.create_session().await.unwrap();
    let turn = turn(&sm, &sid);
    let sent = wait_for(&mut rx, "approval.request").await;
    let text = sent["params"]["action"].as_str().unwrap();
    for part in [
        "AI video or Regent Create?",
        "1. Regent Create",
        "2. AI video",
    ] {
        assert!(text.contains(part), "{text}");
    }
    // An answer to another card is none to this one.
    assert!(!sm.resolve_approval(&sid, true, None, Some("other")).await);
    // A coding task asks from a session of its own, and the chat it works for
    // is where the yes is given. The card says who waits.
    let chat = sm.create_session().await.unwrap();
    assert!(!sm.resolve_approval(&chat, true, None, None).await);
    let card = sent["params"]["card"].as_str();
    assert!(card.is_some() && sm.resolve_approval(&chat, true, None, card).await);
    turn.await.unwrap();
    let told = told(&sm, &sid);
    assert!(told.contains("didn't pick a kind of video"), "{told}");
}

#[tokio::test]
async fn a_chat_from_outside_is_told_what_it_can_do_instead() {
    let dir = TempDir::new().unwrap();
    let (sm, mut rx) = engine(&dir);
    sm.declare_capabilities(&["questions".to_owned()]);
    let sid = sm.ensure_keyed_session("slack:C1").await.unwrap();
    turn(&sm, &sid).await.unwrap();
    let told = told(&sm, &sid);
    assert!(told.contains("the owner's money"), "{told}");
    assert!(
        told.contains("Regent Create (create_project) is free"),
        "{told}"
    );
    while let Ok(line) = rx.try_recv() {
        let asked = line.contains("question.request") || line.contains("approval.request");
        assert!(!asked, "{line}");
    }
}

//! Whose card an answer is for: the one that asked, and no other's.

use crate::helpers::{ScriptedProvider, make_session_manager};
use crate::questions::{asks_a_question, wait_for};
use std::sync::Arc;
use tempfile::TempDir;

/// The App shows a coding task's question in the chat it works for, and answers
/// for that chat.
#[tokio::test]
async fn an_answer_given_in_the_chat_reaches_the_coding_task_that_asked() {
    let dir = TempDir::new().unwrap();
    let (sm, mut rx) = make_session_manager(&dir, asks_a_question());
    sm.declare_capabilities(&["questions".to_owned()]);
    let chat = sm.create_session().await.unwrap();
    let manager = Arc::clone(&sm);
    let turn = tokio::spawn(async move { manager.code_plan("indent it", None, None, None).await });
    let asked = wait_for(&mut rx, "question.request").await;
    assert_ne!(asked["params"]["session_id"], chat.to_string());

    let answer = |id: &str| regent_kernel::QuestionnaireAnswer {
        questionnaire_id: id.to_owned(),
        answers: vec![(
            "style".to_owned(),
            regent_kernel::Answer::Selected {
                option_ids: vec!["space".to_owned()],
            },
        )],
        cancelled: false,
    };
    // Some other question's answer is nobody's here, also not in the session
    // that has a card of its own up: a tap on a job's card ended the call's.
    assert!(!sm.resolve_question(&chat, answer("another")).await);
    let asker = asked["params"]["session_id"].as_str().unwrap();
    let asker = regent_kernel::SessionId::from_string(asker);
    assert!(!sm.resolve_question(&asker, answer("another")).await);
    let id = asked["params"]["questionnaire"]["id"].as_str().unwrap();
    assert!(sm.resolve_question(&chat, answer(id)).await);
    let (_, plan) = turn.await.unwrap().expect("the turn goes on");
    assert_eq!(plan, "PLAN: use spaces");
}

#[tokio::test]
async fn a_stale_answer_is_dropped_rather_than_put_in_the_users_mouth() {
    let dir = TempDir::new().unwrap();
    let (sm, mut rx) = make_session_manager(&dir, asks_a_question());
    sm.declare_capabilities(&["questions".to_owned()]);

    let manager = Arc::clone(&sm);
    let turn = tokio::spawn(async move { manager.code_plan("indent it", None, None, None).await });
    let notification = wait_for(&mut rx, "question.request").await;
    let session_id = notification["params"]["session_id"].as_str().unwrap();

    // An answer to a DIFFERENT questionnaire — a card left open from an
    // earlier turn. It is nobody's, and the card that is up stays up.
    assert!(
        !sm.resolve_question(
            &regent_kernel::SessionId::from_string(session_id),
            regent_kernel::QuestionnaireAnswer {
                questionnaire_id: "some-older-card".to_owned(),
                answers: vec![(
                    "style".to_owned(),
                    regent_kernel::Answer::Selected {
                        option_ids: vec!["tab".to_owned()],
                    },
                )],
                cancelled: false,
            },
        )
        .await
    );
    let closed = regent_kernel::QuestionnaireAnswer {
        questionnaire_id: notification["params"]["questionnaire"]["id"]
            .as_str()
            .unwrap()
            .to_owned(),
        answers: Vec::new(),
        cancelled: true,
    };
    let asker = regent_kernel::SessionId::from_string(session_id);
    assert!(sm.resolve_question(&asker, closed).await);
    let (session, _) = turn.await.unwrap().expect("the turn still finishes");

    // The model was told nobody answered, not that the user chose "Tabs".
    let store = regent_store::Store::open(&dir.path().join("state.db")).unwrap();
    let history = store.get_conversation(&session).unwrap();
    let tool_result = history
        .iter()
        .find(|m| {
            m.message
                .content
                .as_deref()
                .is_some_and(|c| c.contains("error"))
        })
        .expect("the tool reported no answer");
    let content = tool_result.message.content.as_deref().unwrap();
    assert!(content.contains("best judgment"), "{content}");
    assert!(!content.contains("Tabs"), "{content}");
}

#[tokio::test]
async fn answering_twice_is_a_visible_no_op() {
    let dir = TempDir::new().unwrap();
    let (sm, _rx) = make_session_manager(&dir, ScriptedProvider::with(vec![]));
    let session_id = sm.create_session().await.unwrap();
    // Nothing is pending, so a stray answer reports `resolved: false` rather
    // than being swallowed — a second click is visibly a no-op.
    assert!(
        !sm.resolve_question(
            &session_id,
            regent_kernel::QuestionnaireAnswer {
                questionnaire_id: "q".to_owned(),
                answers: Vec::new(),
                cancelled: false,
            },
        )
        .await
    );
}

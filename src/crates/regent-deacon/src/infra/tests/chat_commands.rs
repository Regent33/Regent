use super::*;
use crate::domain::errors::DeaconError;
use crate::infra::http_listener::ChatReply;
use async_trait::async_trait;
use regent_gateway::{AuthSnapshot, RateLimiter, admit};

/// One turn runs in `slack:C1`; `/new` in `slack:broken` fails.
struct Chats;
#[async_trait]
impl ChatService for Chats {
    async fn chat(&self, _s: Option<String>, _m: String) -> Result<ChatReply, DeaconError> {
        unimplemented!("a command never runs a turn")
    }
    async fn stop(&self, conversation: &str) -> bool {
        conversation == "slack:C1"
    }
    async fn start_over(&self, conversation: &str) -> Result<(), DeaconError> {
        match conversation {
            "slack:broken" => Err(DeaconError::Config("no room".into())),
            _ => Ok(()),
        }
    }
}

async fn say(auth: &AuthPolicy, role: Role, conversation: &str, text: &str) -> Option<String> {
    let alone = (conversation, true);
    command(&Chats, auth, role, "slack:me", alone, text).await
}

#[tokio::test]
async fn stop_and_new_reach_the_conversation_they_were_written_in() {
    let auth = AuthPolicy::new(AuthSnapshot::default());
    let op = Role::Operator;
    let stop = say(&auth, op, "slack:C1", "/stop").await.unwrap();
    assert!(stop.contains("Stopping"), "{stop}");
    let idle = say(&auth, op, "slack:C2", " /stop ").await.unwrap();
    assert!(idle.contains("Nothing is running"), "{idle}");
    let new = say(&auth, op, "slack:C1", "/new").await.unwrap();
    assert!(new.contains("Fresh session"), "{new}");
    let failed = say(&auth, op, "slack:broken", "/new").await.unwrap();
    assert!(failed.contains("no room"), "{failed}");
}

#[tokio::test]
async fn a_code_made_here_lets_a_stranger_in_here_and_a_guest_cannot_make_one() {
    let auth = AuthPolicy::new(AuthSnapshot::default());
    let refused = say(&auth, Role::Guest, "slack:C1", "/pair").await.unwrap();
    assert!(refused.contains("Only an operator"), "{refused}");

    let answer = say(&auth, Role::Operator, "slack:C1", "/pair")
        .await
        .unwrap();
    let code = answer.rsplit(' ').next().unwrap();
    let rate = RateLimiter::per_minute(0);
    let _ = admit(&auth, &rate, "slack:bob", code);
    assert_eq!(admit(&auth, &rate, "slack:bob", "hi"), Ok(Role::Guest));
}

/// Whoever reads along in a group could use the code before the person it is
/// for, and have the owner's rights.
#[tokio::test]
async fn an_operator_code_is_not_said_in_a_group() {
    let auth = AuthPolicy::new(AuthSnapshot::default());
    let asks = async |private, text| {
        let here = ("slack:C1", private);
        let answer = command(&Chats, &auth, Role::Operator, "slack:me", here, text).await;
        answer.unwrap()
    };
    let group = asks(false, "/pair operator").await;
    assert!(!group.contains("PAIR-"), "{group}");
    assert!(group.contains("private chat"), "{group}");
    assert!(asks(true, "/pair operator").await.contains("PAIR-"));
    assert!(
        asks(false, "/pair").await.contains("PAIR-"),
        "a guest's may"
    );
}

/// A chat that asks by itself has a question open in `slack:asked`.
struct Asks;
#[async_trait]
impl ChatService for Asks {
    async fn chat(&self, _s: Option<String>, _m: String) -> Result<ChatReply, DeaconError> {
        unimplemented!("a command never runs a turn")
    }
    fn asks_there(&self, _conversation: &str) -> bool {
        true
    }
    fn decide(&self, conversation: &str, _yes: bool) -> bool {
        conversation == "slack:asked"
    }
}

#[tokio::test]
async fn a_question_in_the_chat_is_answered_there() {
    let auth = AuthPolicy::new(AuthSnapshot::default());
    let auth = &auth;
    let says = |role, chat: &'static str, text: &'static str| async move {
        command(&Asks, auth, role, "slack:me", (chat, true), text).await
    };
    for (text, answer) in [
        ("/approve", "Approved"),
        ("Approve", "Approved"),
        (" deny ", "Denied"),
    ] {
        let said = says(Role::Operator, "slack:asked", text).await.unwrap();
        assert!(said.starts_with(answer), "{text}: {said}");
    }
    let nothing = says(Role::Operator, "slack:C1", "/deny").await.unwrap();
    assert!(nothing.contains("No approval is pending"), "{nothing}");
    // Just a word when nothing was asked, and no guest's to say.
    assert_eq!(says(Role::Operator, "slack:C1", "approve").await, None);
    assert_eq!(says(Role::Guest, "slack:asked", "approve").await, None);
    let guest = says(Role::Guest, "slack:asked", "/approve").await.unwrap();
    assert!(guest.contains("Only an operator"), "{guest}");
    let help = says(Role::Operator, "slack:C1", "/help").await.unwrap();
    assert!(!help.contains("Regent App"), "{help}");
}

#[tokio::test]
async fn approvals_point_to_the_app_and_a_message_is_left_for_the_turn() {
    let auth = AuthPolicy::new(AuthSnapshot::default());
    for text in ["/approve", "/deny", "/auto on", "/help"] {
        let answer = say(&auth, Role::Operator, "slack:C1", text).await.unwrap();
        assert!(answer.contains("Regent App"), "{text}: {answer}");
    }
    for text in ["hello", "/create a game", "/nothing-like-it"] {
        assert_eq!(say(&auth, Role::Operator, "slack:C1", text).await, None);
    }
}

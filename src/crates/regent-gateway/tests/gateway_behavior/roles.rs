//! What a guest may do in a chat, and what stays with the operators.

use crate::{MockAdapter, allow, event, settle};
use async_trait::async_trait;
use regent_gateway::{
    ApprovalRouter, AuthPolicy, ConversationHandler, GatewayRunner, MessageEvent, RateLimiter, Role,
};
use regent_kernel::RegentError;
use std::sync::Arc;
use tokio_util::sync::CancellationToken;

/// Answers with the conversation the message ran in.
struct WhichConversation;

#[async_trait]
impl ConversationHandler for WhichConversation {
    async fn handle(
        &self,
        session_key: &str,
        _text: &str,
        _cancel: CancellationToken,
    ) -> Result<String, RegentError> {
        Ok(session_key.to_owned())
    }

    async fn reset(&self, session_key: &str) {
        assert!(session_key.ends_with("#guest"), "{session_key}");
    }
}

/// `alice` is the operator, `bob` was let in as a guest.
fn rig() -> (
    Arc<MockAdapter>,
    Arc<GatewayRunner>,
    Arc<AuthPolicy>,
    Arc<ApprovalRouter>,
) {
    let adapter = Arc::new(MockAdapter::default());
    let auth = allow(&["alice"]);
    assert!(auth.try_redeem_code(&auth.create_pairing_code(Role::Guest), "mock:bob"));
    let approvals = Arc::new(ApprovalRouter::new());
    let runner = GatewayRunner::new(
        adapter.clone(),
        Arc::new(WhichConversation),
        Arc::clone(&auth),
        Arc::new(RateLimiter::per_minute(0)),
        Arc::clone(&approvals),
    );
    (adapter, runner, auth, approvals)
}

async fn say(rig: &(Arc<MockAdapter>, Arc<GatewayRunner>), user: &str, text: &str) -> String {
    rig.1.dispatch(event(user, text)).await;
    settle().await;
    rig.0.texts().last().cloned().unwrap()
}

#[tokio::test]
async fn a_guest_cant_approve_switch_auto_or_let_others_in() {
    let (adapter, runner, _auth, approvals) = rig();
    let chat = (adapter, runner);
    let mut waiting = approvals.register("mock:chat1");
    for command in ["/approve", "/auto on", "/pair", "/pair operator"] {
        let reply = say(&chat, "bob", command).await;
        assert!(reply.contains("Only an operator"), "{command}: {reply}");
        assert!(reply.contains("mock:bob"), "{command}: {reply}");
    }
    assert!(waiting.try_recv().is_err(), "nothing was approved");
    // Refusing is always allowed.
    say(&chat, "bob", "/deny").await;
    assert_eq!(waiting.await, Ok(false));
}

#[tokio::test]
async fn a_guest_and_an_operator_never_share_a_conversation() {
    let (adapter, runner, ..) = rig();
    let chat = (adapter, runner);
    let operator = say(&chat, "alice", "hello").await;
    let guest = say(&chat, "bob", "hello").await;
    assert_eq!(operator, "mock:chat1");
    assert_eq!(guest, "mock:chat1#guest");
    say(&chat, "bob", "/new").await;
}

#[tokio::test]
async fn an_operator_chooses_what_a_code_makes_of_someone() {
    let (adapter, runner, auth, _) = rig();
    let chat = (adapter, runner);
    for (command, user, role) in [
        ("/pair", "carol", Role::Guest),
        ("/pair operator", "dave", Role::Operator),
    ] {
        let reply = say(&chat, "alice", command).await;
        let code = reply.split_whitespace().last().unwrap();
        say(&chat, user, code).await;
        assert_eq!(auth.role(&format!("mock:{user}")), Some(role), "{command}");
    }
    // In a group anybody could be faster than the person it is for.
    let in_group = MessageEvent {
        private: false,
        ..event("alice", "/pair operator")
    };
    chat.1.dispatch(in_group).await;
    let said = chat.0.texts().last().cloned().unwrap();
    assert!(
        said.contains("private chat") && !said.contains("PAIR-"),
        "{said}"
    );
}

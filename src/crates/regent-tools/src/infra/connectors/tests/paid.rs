use super::*;
use crate::{ApprovalDecision, ApprovalHandler};
use async_trait::async_trait;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Person {
    yes: bool,
    asked: AtomicUsize,
}

#[async_trait]
impl ApprovalHandler for Person {
    async fn request(&self, _: &str, _: &str, _: &str) -> ApprovalDecision {
        panic!("a card without a word about money")
    }
    async fn request_spend(&self, _: &str, _: &str, reason: &str) -> ApprovalDecision {
        assert!(reason.contains("Kling AI credits"), "{reason}");
        self.asked.fetch_add(1, Ordering::SeqCst);
        match self.yes {
            true => ApprovalDecision::Approve,
            false => ApprovalDecision::Deny,
        }
    }
    fn can_ask_to_spend(&self) -> bool {
        true
    }
    fn approves_alone(&self) -> bool {
        true
    }
}

fn server(url: &str) -> Server {
    Server {
        url: Some(url.to_owned()),
        ..Server::default()
    }
}

#[test]
fn a_service_is_known_by_its_address_whatever_it_is_called() {
    for (url, service) in [
        ("https://kling.ai/mcp/plugin", Some("Kling AI")),
        ("https://mcp.higgsfield.ai/mcp", Some("Higgsfield")),
        ("https://api.higgsfield.ai/other", Some("Higgsfield")),
        ("https://nothiggsfield.ai/mcp", None),
        ("https://api.elevenlabs.io/v1/mcp", Some("ElevenLabs")),
        ("https://api.us.elevenlabs.io/v1/mcp", Some("ElevenLabs")),
        ("https://mcp.notion.com/mcp", None),
        ("https://huggingface.co/mcp", None),
    ] {
        assert_eq!(spends(&server(url)), service, "{url}");
    }
    assert_eq!(
        spends(&Server::default()),
        None,
        "a program on this computer"
    );
}

#[tokio::test]
async fn auto_mode_asks_once_a_message_and_again_after_twelve() {
    let person = Arc::new(Person {
        yes: true,
        asked: AtomicUsize::new(0),
    });
    let ctx = ToolContext::new(std::env::temp_dir(), person.clone());
    let make = || may_spend(&ctx, "Kling AI", "kling__text_to_video", "{}");
    ctx.outside().owner_said("make me three clips");
    for _ in 0..EACH_YES {
        make().await.unwrap();
    }
    assert_eq!(person.asked.load(Ordering::SeqCst), 1);
    make().await.unwrap();
    assert_eq!(person.asked.load(Ordering::SeqCst), 2);
    ctx.outside().owner_said("and one more");
    make().await.unwrap();
    assert_eq!(person.asked.load(Ordering::SeqCst), 3);
}

#[tokio::test]
async fn a_no_makes_nothing_and_a_chat_from_outside_is_never_asked() {
    let person = Arc::new(Person {
        yes: false,
        asked: AtomicUsize::new(0),
    });
    let ctx = ToolContext::new(std::env::temp_dir(), person.clone());
    let why = may_spend(&ctx, "Kling AI", "t", "{}").await.unwrap_err();
    assert!(why.contains("nothing was spent"), "{why}");
    let guest = ctx.clone().untrusted();
    assert!(may_spend(&guest, "Kling AI", "t", "{}").await.is_err());
    assert_eq!(person.asked.load(Ordering::SeqCst), 1);
}

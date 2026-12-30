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
        assert!(
            reason.contains("Kling AI credits") || reason.contains("costs money or credits"),
            "{reason}"
        );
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

const KLING: Paid = Paid::Service("Kling AI");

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
    let make = || KLING.may_spend(&ctx, "kling__text_to_video", "{}");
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
    let why = KLING.may_spend(&ctx, "t", "{}").await.unwrap_err();
    assert!(why.contains("nothing was spent"), "{why}");
    let guest = ctx.clone().untrusted();
    assert!(KLING.may_spend(&guest, "t", "{}").await.is_err());
    assert_eq!(person.asked.load(Ordering::SeqCst), 1);
}

/// "Use without asking" was on for Blender, a program on this computer, and its
/// cloud renders are paid (owner, 2026-12-29).
#[tokio::test]
async fn a_tool_that_costs_something_asks_whoever_offers_it() {
    let here = |program: &str| Server {
        command: Some(program.to_owned()),
        ..Server::default()
    };
    let blender = here(r"C:\Tools\mcp-for-blender.exe");
    let other = here("/opt/some-tool");
    for (server, tool, about, paid) in [
        (
            &blender,
            "generate_image",
            "Generate one image and save it.",
            true,
        ),
        (&blender, "render_cloud", "Rendered on cloud GPUs.", true),
        (
            &blender,
            "execute_blender_code",
            "Run Python in Blender.",
            false,
        ),
        (
            &blender,
            "get_addon_status",
            "Its `render` is a paid cloud on the user's account.",
            false,
        ),
        (
            &other,
            "generate_image",
            "Generate one image and save it.",
            false,
        ),
        (
            &other,
            "fill",
            "Needs the internet; uses generative credits",
            true,
        ),
        (
            &other,
            "make",
            "Each call can cost\nthe user money or Premium credits.",
            true,
        ),
        (
            &other,
            "render",
            "Rendered in the cloud, paid from the user's\nRender credit.",
            true,
        ),
        (
            &other,
            "search",
            "Models, CC-BY (credit the creator). It costs little time.",
            false,
        ),
    ] {
        assert_eq!(by(server, tool, about).is_some(), paid, "{tool}: {about}");
    }
    let person = Arc::new(Person {
        yes: true,
        asked: AtomicUsize::new(0),
    });
    let ctx = ToolContext::new(std::env::temp_dir(), person.clone());
    let [cloud, image] =
        ["render_cloud", "generate_image"].map(|t| (by(&blender, t, "").unwrap(), t));
    for (paid, tool) in [&cloud, &cloud, &image] {
        paid.may_spend(&ctx, &format!("blender__{tool}"), "{}")
            .await
            .unwrap();
    }
    assert_eq!(
        person.asked.load(Ordering::SeqCst),
        2,
        "a yes is for one tool"
    );
}

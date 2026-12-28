//! `image_generation`: what each provider is sent, and where the picture goes.

use super::image_tool::ImageGenerationTool;
use super::rig::*;
use super::{MediaChoice, Provider};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as B64;
use serde_json::{Value, json};

fn tool(choice: MediaChoice, fake: &Fake) -> ImageGenerationTool {
    ImageGenerationTool {
        setup: setup(choice, fake),
    }
}

fn inline_picture() -> Reply {
    Reply::Json(200, json!({"data": [{"b64_json": B64.encode(png())}]}))
}

/// The bug: `response_format` was sent, and the GPT image models refuse it.
#[tokio::test]
async fn openai_is_asked_without_a_response_format() {
    let fake = Fake::new(|_, _, _| inline_picture()).await;
    let person = Person::paying();
    let (dir, ctx) = session(&person);
    let tool = tool(chosen(Provider::OpenAi, "gpt-image-2.6-flare"), &fake);
    let made = call(&tool, json!({"prompt": "a fox", "size": "1024x1024"}), &ctx).await;

    let sent = fake.one("POST /images/generations");
    let expected = json!({
        "model": "gpt-image-2.6-flare", "prompt": "a fox", "n": 1, "size": "1024x1024"
    });
    assert_eq!(sent.json(), expected);
    assert_eq!(
        sent.header("authorization"),
        Some("Bearer for-OPENAI_API_KEY")
    );
    let path = std::path::PathBuf::from(made["path"].as_str().expect("a path"));
    let folder = dir.path().join("artifacts").join("image-gen");
    assert_eq!(path.parent(), Some(folder.as_path()));
    assert_eq!(path.extension().unwrap(), "png");
    assert_eq!(std::fs::read(&path).unwrap(), png());
    assert_eq!(
        std::fs::read_dir(folder).unwrap().count(),
        1,
        "no leftovers"
    );
    let asked = person.asked();
    assert_eq!(asked.len(), 1);
    for part in ["OpenAI", "gpt-image-2.6-flare", "cost unknown", "a fox"] {
        assert!(asked[0].contains(part), "{part} not in {}", asked[0]);
    }
}

#[tokio::test]
async fn openrouter_has_its_own_address_and_a_price() {
    let fake = Fake::new(|_, line, _| match line {
        "POST /images" => inline_picture(),
        _ => Reply::Json(
            200,
            json!({"endpoints": [{"pricing": [
                {"billable": "output_image", "unit": "image", "cost_usd": 0.05}
            ]}]}),
        ),
    })
    .await;
    let person = Person::paying();
    let (_dir, ctx) = session(&person);
    let tool = tool(chosen(Provider::OpenRouter, "maker/paint-1"), &fake);
    let made = call(&tool, json!({"prompt": "a fox"}), &ctx).await;
    assert_eq!(made["ok"], true, "{made}");
    assert!(person.asked()[0].contains("costs about $0.050"));
    let list = fake.one("GET /images/models/maker/paint-1/endpoints");
    assert_eq!(
        list.header("authorization"),
        None,
        "a public list needs no key"
    );
    let sent = fake.one("POST /images");
    assert_eq!(sent.json()["model"], "maker/paint-1");
    assert_eq!(
        sent.header("authorization"),
        Some("Bearer for-OPENROUTER_API_KEY")
    );
}

async fn higgsfield(picture_at: impl Fn(&str) -> String + Send + Sync + 'static) -> Fake {
    Fake::new(move |at, line, times| match line {
        "POST /estimate/maker/soul/v2" => priced("0.094"),
        "POST /maker/soul/v2" => {
            Reply::Json(200, json!({"status": "queued", "request_id": "req-1"}))
        }
        "GET /requests/req-1/status" if times < 3 => {
            Reply::Json(200, json!({"status": "in_progress"}))
        }
        "GET /requests/req-1/status" => Reply::Json(
            200,
            json!({"status": "completed", "images": [{"url": picture_at(at)}]}),
        ),
        _ => Reply::File(png()),
    })
    .await
}

#[tokio::test]
async fn higgsfield_prices_it_then_makes_it_as_a_job() {
    let fake = higgsfield(|at| format!("{at}/fox.png")).await;
    let person = Person::paying();
    let (_dir, ctx) = session(&person);
    let tool = tool(chosen(Provider::Higgsfield, "maker/soul/v2"), &fake);
    let args = json!({"prompt": "my private idea", "size": "1536x1024"});
    let made = call(&tool, args, &ctx).await;
    assert_eq!(made["ok"], true, "{made}");
    assert!(person.asked()[0].contains("costs about $0.094"));
    let price = fake.one("POST /estimate/maker/soul/v2").json();
    assert_eq!(price["aspect_ratio"], "3:2");
    assert!(!price.to_string().contains("private"), "only a price check");
    let start = fake.one("POST /maker/soul/v2");
    assert_eq!(start.json()["prompt"], "my private idea");
    assert_eq!(
        start.header("authorization"),
        Some("Key for-HIGGSFIELD_API_KEY")
    );
    assert_eq!(fake.one("GET /fox.png").header("authorization"), None);
}

/// A provider's answer can't make Regent look around this computer or the
/// network it is on.
#[tokio::test]
async fn a_link_to_this_computer_or_its_network_is_not_opened() {
    for link in [
        "http://127.0.0.1:1/fox.png",
        "http://pictures.example/fox.png",
        "https://127.0.0.1:1/fox.png",
        "https://localhost:1/fox.png",
        "https://[::1]:1/fox.png",
        "https://192.168.1.1/fox.png",
        "https://169.254.169.254/latest/meta-data",
        "file:///C:/fox.png",
    ] {
        let fake = higgsfield(move |_| link.to_owned()).await;
        let (dir, ctx) = session(&Person::paying());
        let tool = tool(chosen(Provider::Higgsfield, "maker/soul/v2"), &fake);
        let made = call(&tool, json!({"prompt": "a fox"}), &ctx).await;
        assert!(why(&made).contains("wasn't opened"), "{link}: {made}");
        let folder = dir.path().join("artifacts/image-gen");
        assert_eq!(std::fs::read_dir(folder).unwrap().count(), 0);
    }
}

/// Requests carry the key and the prompt, so they stay where they were sent.
#[tokio::test]
async fn a_request_is_not_passed_on_to_another_address() {
    let away = Fake::new(|_, _, _| inline_picture()).await;
    let to = format!("{}/images/generations", away.at);
    let fake = Fake::new(move |_, _, _| Reply::Redirect(to.clone())).await;
    let (_dir, ctx) = session(&Person::paying());
    let tool = tool(chosen(Provider::OpenAi, "gpt-image-2"), &fake);
    let made = call(&tool, json!({"prompt": "a fox"}), &ctx).await;
    assert!(why(&made).contains("HTTP 302"), "{made}");
    assert!(away.seen().is_empty());
}

/// A server on this machine: no key, and it may answer with a link to itself.
#[tokio::test]
async fn your_own_endpoint_needs_no_key_and_may_send_a_link() {
    let fake = Fake::new(|at, line, _| match line {
        "GET /out.png" => Reply::File(png()),
        _ => Reply::Json(200, json!({"data": [{"url": format!("{at}/out.png")}]})),
    })
    .await;
    let person = Person::paying();
    let (_dir, ctx) = session(&person);
    let choice = MediaChoice {
        provider: Provider::Custom,
        model: "sdxl".into(),
        base_url: fake.at.clone(),
    };
    let made = call(&tool(choice, &fake), json!({"prompt": "a fox"}), &ctx).await;
    assert_eq!(made["ok"], true, "{made}");
    assert!(
        fake.seen()
            .iter()
            .all(|s| s.header("authorization").is_none())
    );
    assert_eq!(
        person.asked().len(),
        1,
        "it still asks: it may be charged for"
    );
}

/// Setups from before the settings existed keep working.
#[tokio::test]
async fn the_older_settings_still_count_when_nothing_is_chosen() {
    let fake = Fake::new(|_, _, _| inline_picture()).await;
    let (_dir, ctx) = session(&Person::paying());
    let mut tool = tool(MediaChoice::default(), &fake);
    tool.setup.env = |name| match name {
        "REGENT_IMAGE_MODEL" => Some("gpt-image-2".into()),
        "REGENT_IMAGE_API_KEY" => Some("own".into()),
        _ => None,
    };
    let made = call(&tool, json!({"prompt": "a fox"}), &ctx).await;
    assert_eq!(made["provider"], "openai", "{made}");
    let sent = fake.one("POST /images/generations");
    assert_eq!(sent.header("authorization"), Some("Bearer own"));
}

#[tokio::test]
async fn a_refusal_or_a_broken_picture_is_said_and_nothing_is_kept() {
    let refused = json!({"error": {"message": "that model is retired"}});
    let cases: [(u16, Value, &str); 4] = [
        (400, refused.clone(), "HTTP 400: that model is retired"),
        (200, refused, "that model is retired"),
        (
            200,
            json!({"data": [{"b64_json": "aGVsbG8="}]}),
            "isn't a picture",
        ),
        (200, json!({"data": []}), "without a picture"),
    ];
    for (status, body, expected) in cases {
        let fake = Fake::new(move |_, _, _| Reply::Json(status, body.clone())).await;
        let (dir, ctx) = session(&Person::paying());
        let tool = tool(chosen(Provider::OpenAi, "gpt-image-2"), &fake);
        let made = call(&tool, json!({"prompt": "a fox"}), &ctx).await;
        assert!(why(&made).contains(expected), "{made}");
        let folder = dir.path().join("artifacts/image-gen");
        assert_eq!(std::fs::read_dir(folder).unwrap().count(), 0);
        assert_eq!(fake.seen().len(), 1, "a paid request is never sent twice");
    }
}

#[tokio::test]
async fn a_missing_prompt_is_an_error() {
    let fake = Fake::new(|_, line, _| panic!("unexpected {line}")).await;
    let (_dir, ctx) = session(&Person::paying());
    let made = call(&tool(MediaChoice::default(), &fake), json!({}), &ctx).await;
    assert!(why(&made).contains("missing required parameter"), "{made}");
}

//! Pictures and clips made on the owner's own computer by Stable Diffusion
//! WebUI and LocalAI, each played by a stand-in.

use super::image_tool::ImageGenerationTool;
use super::rig::*;
use super::video_tests::mp4;
use super::video_tool::VideoGenerationTool;
use super::{Provider, Setup};
use crate::domain::contracts::AllowAll;
use crate::domain::entities::ToolContext;
use base64::Engine;
use base64::engine::general_purpose::STANDARD as B64;
use serde_json::json;
use std::sync::Arc;

/// Sending any key would be wrong here, so every name has one.
pub(super) fn offline(provider: Provider, model: &str, fake: &Fake) -> Setup {
    Setup {
        env: |_| Some("never-send-this".to_owned()),
        ..setup(chosen(provider, model), fake)
    }
}

pub(super) fn image(provider: Provider, model: &str, fake: &Fake) -> ImageGenerationTool {
    let setup = offline(provider, model, fake);
    ImageGenerationTool { setup }
}

pub(super) fn video(provider: Provider, model: &str, fake: &Fake) -> VideoGenerationTool {
    let setup = offline(provider, model, fake);
    VideoGenerationTool { setup }
}

pub(super) fn no_key_went_out(fake: &Fake) {
    for sent in fake.seen() {
        assert_eq!(sent.header("authorization"), None, "{}", sent.line);
    }
}

#[tokio::test]
async fn webui_uses_the_chosen_checkpoint_and_size() {
    let picture = json!({"images": [B64.encode(png())], "info": "{}"});
    let fake = Fake::new(move |_, _, _| Reply::Json(200, picture.clone())).await;
    let (_dir, ctx) = session(&Person::paying());
    let tool = image(Provider::WebUi, "dream shaper 8 [879db523c3]", &fake);
    let made = call(&tool, json!({"prompt": "a fox", "size": "1216x832"}), &ctx).await;
    assert_eq!(made["ok"], true, "{made}");
    let sent = fake.one("POST /sdapi/v1/txt2img").json();
    assert_eq!(sent["width"], 1216);
    assert_eq!(sent["height"], 832);
    let checkpoint = &sent["override_settings"]["sd_model_checkpoint"];
    assert_eq!(checkpoint, "dream shaper 8 [879db523c3]");
    no_key_went_out(&fake);
}

#[tokio::test]
async fn localai_makes_both() {
    let fake = Fake::new(|at, line, _| match line {
        "POST /v1/images/generations" => {
            Reply::Json(200, json!({"data": [{"b64_json": B64.encode(png())}]}))
        }
        "POST /video" => {
            let url = format!("{at}/generated-videos/a.mp4");
            Reply::Json(200, json!({"data": [{"url": url}]}))
        }
        "GET /generated-videos/a.mp4" => Reply::File(mp4()),
        other => panic!("unexpected {other}"),
    })
    .await;
    let (_dir, ctx) = session(&Person::paying());
    let tool = image(Provider::LocalAi, "flux", &fake);
    let made = call(&tool, json!({"prompt": "a fox"}), &ctx).await;
    assert_eq!(made["ok"], true, "{made}");
    let sent = fake.one("POST /v1/images/generations").json();
    assert_eq!(sent["response_format"], "b64_json");

    let tool = video(Provider::LocalAi, "wan", &fake);
    let made = call(&tool, json!({"prompt": "waves", "duration_s": 4}), &ctx).await;
    assert_eq!(made["ok"], true, "{made}");
    let sent = fake.one("POST /video").json();
    assert_eq!(sent["model"], "wan");
    assert_eq!(sent["seconds"], "4");
    let asked = json!({"prompt": "waves", "resolution": "720p"});
    let made = call(&tool, asked, &ctx).await;
    assert!(why(&made).contains("832x480"), "{made}");
    no_key_went_out(&fake);
}

/// Off, it says so and never turns to a paid provider.
#[tokio::test]
async fn a_server_that_is_off_is_named() {
    let gone = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let at = format!("http://{}", gone.local_addr().unwrap());
    drop(gone);
    let fake = Fake::new(|_, line, _| panic!("unexpected {line}")).await;
    let setup = Setup {
        at: Some(at.clone()),
        ..offline(Provider::WebUi, "sdxl", &fake)
    };
    let (_dir, ctx) = session(&Person::paying());
    let made = call(&ImageGenerationTool { setup }, json!({"prompt": "x"}), &ctx).await;
    let expected = format!("isn't running at {at}");
    assert!(why(&made).contains(&expected), "{made}");
}

/// Free, so a scheduled job may use it. Someone outside may not.
#[tokio::test]
async fn only_the_owner_uses_their_graphics_card() {
    let picture = json!({"images": [B64.encode(png())]});
    let fake = Fake::new(move |_, _, _| Reply::Json(200, picture.clone())).await;
    let tool = image(Provider::WebUi, "sdxl", &fake);
    let (_dir, ctx) = session(&Person::paying());
    let made = call(&tool, json!({"prompt": "x"}), &ctx.untrusted()).await;
    assert!(why(&made).contains("graphics card"), "{made}");
    assert!(fake.seen().is_empty());

    let dir = tempfile::tempdir().unwrap();
    let job = ToolContext::new(dir.path().to_path_buf(), Arc::new(AllowAll));
    let made = call(&tool, json!({"prompt": "x"}), &job).await;
    assert_eq!(made["ok"], true, "{made}");
}

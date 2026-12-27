//! ComfyUI, played by a stand-in.

use super::Provider;
use super::offline_tests::{image, no_key_went_out, video};
use super::rig::*;
use super::video_tests::mp4;
use crate::domain::entities::ToolContext;
use serde_json::{Value, json};

pub(super) fn save(ctx: &ToolContext, name: &str, flow: &Value) {
    let dir = ctx.regent_home().unwrap().join("workflows");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(format!("{name}.json")), flow.to_string()).unwrap();
}

fn flow() -> Value {
    json!({
        "3": {"class_type": "KSampler", "inputs": {"seed": 5, "steps": 8, "positive": ["6", 0]}},
        "6": {"class_type": "CLIPTextEncode", "inputs": {"text": "photo, {{prompt}}, sharp"}},
        "9": {"class_type": "SaveImage", "inputs": {"images": ["8", 0]}}
    })
}

/// ComfyUI: `made` is what its history says about the job.
pub(super) async fn comfy(made: Value, file: Vec<u8>) -> Fake {
    Fake::new(move |_, line, times| match line {
        "POST /prompt" => Reply::Json(200, json!({"prompt_id": "p-1", "number": 1})),
        "GET /history/p-1" if times < 3 => Reply::Json(200, json!({})),
        "GET /history/p-1" => Reply::Json(200, json!({"p-1": made})),
        view if view.starts_with("GET /view?") => Reply::File(file.clone()),
        other => panic!("unexpected {other}"),
    })
    .await
}

pub(super) fn done(outputs: Value) -> Value {
    json!({"status": {"status_str": "success", "completed": true}, "outputs": outputs})
}

#[tokio::test]
async fn comfyui_runs_the_owners_workflow_with_the_prompt_in_it() {
    let outputs = json!({
        "7": {"images": [{"filename": "look.png", "subfolder": "", "type": "temp"}]},
        "9": {"images": [{"filename": "a fox.png", "subfolder": "x&y", "type": "output"}]}
    });
    let fake = comfy(done(outputs), png()).await;
    let person = Person::paying();
    let (dir, ctx) = session(&person);
    save(&ctx, "flux-dev", &flow());
    let tool = image(Provider::ComfyUi, "flux-dev", &fake);
    let made = call(&tool, json!({"prompt": "a \"red\" fox"}), &ctx).await;
    assert_eq!(made["ok"], true, "{made}");
    assert_eq!(made["cost"], "free, made on your own computer");
    assert!(dir.path().join("artifacts/image-gen").exists());

    let sent = fake.one("POST /prompt").json();
    let nodes = &sent["prompt"];
    assert_eq!(nodes["6"]["inputs"]["text"], "photo, a \"red\" fox, sharp");
    assert_eq!(nodes["3"]["inputs"]["steps"], 8);
    // The same seed gives the same picture again.
    assert_ne!(nodes["3"]["inputs"]["seed"], 5);
    fake.one("GET /view?filename=a+fox.png&subfolder=x%26y&type=output");
    no_key_went_out(&fake);
    assert!(
        person.asked().is_empty(),
        "free, so there is no price to ask"
    );
}

#[tokio::test]
async fn comfyui_makes_a_clip() {
    let outputs = json!({"5": {"gifs": [
        {"filename": "wave.png", "subfolder": "", "type": "output"},
        {"filename": "wave.mp4", "subfolder": "", "type": "output"}
    ]}});
    let fake = comfy(done(outputs), mp4()).await;
    let (_dir, ctx) = session(&Person::paying());
    save(&ctx, "wan", &flow());
    let tool = video(Provider::ComfyUi, "wan", &fake);
    let made = call(&tool, json!({"prompt": "waves"}), &ctx).await;
    assert_eq!(made["ok"], true, "{made}");
    assert!(made["path"].as_str().unwrap().ends_with(".mp4"));
    fake.one("GET /view?filename=wave.mp4&subfolder=&type=output");
}

/// Nothing reaches ComfyUI, and the answer says what to do.
#[tokio::test]
async fn a_workflow_that_cannot_work_is_explained() {
    let fake = Fake::new(|_, line, _| panic!("unexpected {line}")).await;
    let (_dir, ctx) = session(&Person::paying());
    let tool = image(Provider::ComfyUi, "missing", &fake);
    let made = call(&tool, json!({"prompt": "x"}), &ctx).await;
    assert!(why(&made).contains("Export (API)"), "{made}");
    save(&ctx, "plain", &json!({"6": {"inputs": {"text": "a cat"}}}));
    save(&ctx, "screen", &json!({"nodes": [], "links": []}));
    for (name, expected) in [
        // The model named one that isn't there: it hears which ones are.
        ("missing", "Saved: plain, screen."),
        ("plain", "{{prompt}}"),
        ("screen", "Export (API)"),
        ("a/b", "isn't a workflow name"),
        ("..\\b", "isn't a model name"),
    ] {
        let tool = image(Provider::ComfyUi, name, &fake);
        let made = call(&tool, json!({"prompt": "x"}), &ctx).await;
        assert!(why(&made).contains(expected), "{name}: {made}");
    }
}

#[tokio::test]
async fn what_comfyui_says_went_wrong_is_passed_on() {
    let (_dir, ctx) = session(&Person::paying());
    save(&ctx, "flux-dev", &flow());
    let failed = json!({
        "status": {"status_str": "error", "messages": [
            ["execution_start", {}],
            ["execution_error", {"exception_message": "out of graphics memory"}]
        ]},
        "outputs": {}
    });
    let refusal = json!({
        "error": {"message": "Prompt outputs failed validation"},
        "node_errors": {"4": {"errors": [{"details": "ckpt_name: 'flux' not in []"}]}}
    });
    let refusing = Fake::new(move |_, _, _| Reply::Json(400, refusal.clone())).await;
    let crashed = Fake::new(|_, line, _| match line {
        "POST /prompt" => Reply::Json(200, json!({"prompt_id": "p-1"})),
        _ => Reply::HangUp,
    });
    let crashed = crashed.await;
    for (fake, expected) in [
        (comfy(failed, png()).await, "out of graphics memory"),
        (comfy(done(json!({})), png()).await, "saved no file"),
        (crashed, "couldn't be reached"),
        (refusing, "ckpt_name: 'flux' not in []"),
    ] {
        let tool = image(Provider::ComfyUi, "flux-dev", &fake);
        let made = call(&tool, json!({"prompt": "x"}), &ctx).await;
        assert!(why(&made).contains(expected), "{made}");
    }
}

/// Stop gives the graphics card back.
#[tokio::test]
async fn stop_ends_the_work_in_comfyui() {
    let fake = Fake::new(|_, line, _| match line {
        "POST /prompt" => Reply::Json(200, json!({"prompt_id": "p-1"})),
        _ => Reply::Json(200, json!({})),
    })
    .await;
    let (_dir, ctx) = session(&Person::paying());
    save(&ctx, "wan", &flow());
    let tool = video(Provider::ComfyUi, "wan", &fake);
    let seen = |line: &str| fake.lines().iter().any(|l| l == line);
    let pause = || tokio::time::sleep(std::time::Duration::from_millis(5));
    let waiting = async {
        while !seen("GET /history/p-1") {
            pause().await;
        }
    };
    tokio::select! {
        made = call(&tool, json!({"prompt": "waves"}), &ctx) => panic!("{made}"),
        () = waiting => {}
    }
    for _ in 0..200 {
        if seen("POST /interrupt") {
            assert_eq!(fake.one("POST /queue").json(), json!({"delete": ["p-1"]}));
            let sent = fake.one("POST /interrupt").json();
            assert_eq!(sent, json!({"prompt_id": "p-1"}));
            return;
        }
        pause().await;
    }
    panic!("never stopped: {:?}", fake.lines());
}

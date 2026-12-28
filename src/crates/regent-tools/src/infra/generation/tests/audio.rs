//! Music and sounds, made by a stand-in for ComfyUI or LocalAI.

use super::Provider;
use super::audio_tool::AudioGenerationTool;
use super::comfyui_tests::{comfy, done, save};
use super::offline_tests::{no_key_went_out, offline};
use super::rig::*;
use serde_json::json;

fn audio(provider: Provider, model: &str, fake: &Fake) -> AudioGenerationTool {
    let setup = offline(provider, model, fake);
    AudioGenerationTool { setup }
}

fn wav() -> Vec<u8> {
    let mut file = b"RIFF\x24\0\0\0WAVEfmt ".to_vec();
    file.resize(80, 0);
    file
}

#[tokio::test]
async fn localai_makes_music() {
    let fake = Fake::new(|_, _, _| Reply::File(wav())).await;
    let person = Person::paying();
    let (dir, ctx) = session(&person);
    let tool = audio(Provider::LocalAi, "ace-step-turbo", &fake);
    let args = json!({"prompt": "calm piano", "lyrics": "la la", "duration_s": 20});
    let made = call(&tool, args, &ctx).await;
    assert_eq!(made["ok"], true, "{made}");
    assert_eq!(made["cost"], "free, made on your own computer");
    assert!(made["path"].as_str().unwrap().ends_with(".wav"), "{made}");
    assert!(dir.path().join("artifacts/audio-gen").exists());
    let sent = fake.one("POST /v1/sound-generation").json();
    let expected = json!({
        "model_id": "ace-step-turbo", "text": "calm piano", "lyrics": "la la", "duration_seconds": 20
    });
    assert_eq!(sent, expected);
    no_key_went_out(&fake);
    assert!(person.asked().is_empty(), "free, so no price to ask");
}

#[tokio::test]
async fn comfyui_makes_a_song_with_the_owners_workflow() {
    let outputs = json!({
        "8": {"images": [{"filename": "a-waves.png", "subfolder": "", "type": "output"}]},
        "9": {"audio": [{"filename": "song.flac", "subfolder": "audio", "type": "output"}]}
    });
    let mut flac = b"fLaC".to_vec();
    flac.resize(60, 0);
    let fake = comfy(done(outputs), flac).await;
    let (_dir, ctx) = session(&Person::paying());
    let words = json!({"tags": "{{prompt}}, clean", "lyrics": "{{lyrics}}"});
    save(
        &ctx,
        "song",
        &json!({"14": {"class_type": "TextEncodeAceStepAudio", "inputs": words}}),
    );
    let tool = audio(Provider::ComfyUi, "song", &fake);
    let made = call(&tool, json!({"prompt": "folk", "lyrics": "one\ntwo"}), &ctx).await;
    assert_eq!(made["ok"], true, "{made}");
    assert!(made["path"].as_str().unwrap().ends_with(".flac"), "{made}");
    let sent = fake.one("POST /prompt").json();
    let words = &sent["prompt"]["14"]["inputs"];
    assert_eq!(*words, json!({"tags": "folk, clean", "lyrics": "one\ntwo"}));
    fake.one("GET /view?filename=song.flac&subfolder=audio&type=output");
}

#[tokio::test]
async fn what_cannot_work_is_explained() {
    let refusing = Fake::new(|_, _, _| {
        Reply::Json(
            404,
            json!({"error": {"message": "model \"ace\" not found"}}),
        )
    });
    let refusing = refusing.await;
    let page = Fake::new(|_, _, _| Reply::File(b"<html>not a sound</html>".to_vec())).await;
    let (_dir, ctx) = session(&Person::paying());
    save(
        &ctx,
        "tune",
        &json!({"1": {"inputs": {"text": "{{prompt}}"}}}),
    );
    let song = json!({"prompt": "x", "lyrics": "la"});
    for (provider, model, fake, args, expected) in [
        (
            Provider::LocalAi,
            "ace",
            &refusing,
            song.clone(),
            "\"ace\" not found",
        ),
        (
            Provider::LocalAi,
            "ace",
            &page,
            song.clone(),
            "isn't a sound",
        ),
        (
            Provider::ComfyUi,
            "tune",
            &page,
            song.clone(),
            "has no {{lyrics}}",
        ),
        (
            Provider::LocalAi,
            "ace",
            &page,
            json!({"prompt": "x", "duration_s": 0}),
            "1 to 600",
        ),
        (
            Provider::Unset,
            "",
            &page,
            song.clone(),
            "comfyui or localai",
        ),
        (
            Provider::OpenRouter,
            "maker/song",
            &page,
            song,
            "ComfyUI or LocalAI",
        ),
    ] {
        let made = call(&audio(provider, model, fake), args, &ctx).await;
        assert!(why(&made).contains(expected), "{expected}: {made}");
    }
}

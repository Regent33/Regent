//! `video_generation`: price, yes, start, wait, save, on both providers.

use super::rig::*;
use super::video_tool::VideoGenerationTool;
use super::{MediaChoice, Provider};
use serde_json::{Value, json};
use std::sync::Arc;

pub(super) const FILM: &str = "maker/film/image-to-video";

pub(super) fn tool(choice: MediaChoice, fake: &Fake) -> VideoGenerationTool {
    VideoGenerationTool {
        setup: setup(choice, fake),
    }
}

pub(super) fn mp4() -> Vec<u8> {
    b"\0\0\0\x18ftypisom\0\0\0\0isommp42".to_vec()
}

pub(super) fn models() -> Reply {
    Reply::Json(
        200,
        json!({"data": [{
            "id": "maker/film-1",
            "supported_durations": [4, 6, 8],
            "supported_resolutions": ["720p", "1080p"],
            "pricing_skus": {"duration_seconds_720p": "0.1", "duration_seconds_1080p": "0.2"}
        }]}),
    )
}

pub(super) fn openrouter(_at: &str, line: &str, times: usize) -> Reply {
    match line {
        "GET /videos/models" => models(),
        // The first answer gets lost on the way back.
        "POST /videos" if times == 1 => Reply::HangUp,
        "POST /videos" => Reply::Json(202, json!({"id": "vid-1", "status": "pending"})),
        "GET /videos/vid-1" if times < 3 => Reply::Json(200, json!({"status": "in_progress"})),
        "GET /videos/vid-1" => Reply::Json(
            200,
            json!({"status": "completed", "polling_url": "http://evil.example/"}),
        ),
        "GET /videos/vid-1/content?index=0" if times == 1 => Reply::Json(503, json!({})),
        "GET /videos/vid-1/content?index=0" => Reply::File(mp4()),
        other => panic!("unexpected {other}"),
    }
}

#[tokio::test]
async fn openrouter_makes_a_clip_after_a_yes_with_its_price() {
    let fake = Fake::new(openrouter).await;
    let person = Person::paying();
    let (dir, ctx) = session(&person);
    let tool = tool(chosen(Provider::OpenRouter, "maker/film-1"), &fake);
    let args = json!({"prompt": "waves", "duration_s": 6, "aspect": "9:16", "resolution": "1080p"});
    let made = call(&tool, args, &ctx).await;
    assert_eq!(made["ok"], true, "{made}");

    let expected = "maker/film-1 on OpenRouter: 6-second 1080p video, costs about $1.20. \
                    Prompt: \"waves\"";
    assert_eq!(person.asked(), [expected]);
    let mut starts = fake.seen();
    starts.retain(|s| s.line == "POST /videos");
    assert_eq!(starts.len(), 2);
    let once = starts[0].header("idempotency-key");
    assert!(once.is_some());
    assert_eq!(
        once,
        starts[1].header("idempotency-key"),
        "one job, not two"
    );
    let body = json!({
        "model": "maker/film-1", "prompt": "waves", "duration": 6,
        "aspect_ratio": "9:16", "resolution": "1080p"
    });
    assert_eq!(starts[1].json(), body);
    let path = std::path::PathBuf::from(made["path"].as_str().unwrap());
    let folder = dir.path().join("artifacts").join("video-gen");
    assert_eq!(path.parent(), Some(folder.as_path()));
    assert_eq!(path.extension().unwrap(), "mp4");
    assert_eq!(std::fs::read(path).unwrap(), mp4());
    let why = made["not_checked"].as_str();
    assert!(why.expect("24 bytes don't play").contains("ffprobe"));
    let file = fake.one("GET /videos/vid-1/content?index=0");
    assert_eq!(
        file.header("authorization"),
        Some("Bearer for-OPENROUTER_API_KEY")
    );
}

#[tokio::test]
async fn a_length_the_model_cannot_make_is_said_before_anyone_pays() {
    let fake = Fake::new(openrouter).await;
    let person = Person::paying();
    let (_dir, ctx) = session(&person);
    let tool = tool(chosen(Provider::OpenRouter, "maker/film-1"), &fake);
    let made = call(&tool, json!({"prompt": "waves", "duration_s": 5}), &ctx).await;
    assert!(why(&made).contains("4, 6, 8 seconds, not 5"), "{made}");
    let gone = json!({"prompt": "waves", "model": "maker/gone"});
    let made = call(&tool, gone, &ctx).await;
    assert!(why(&made).contains("no video model called"), "{made}");
    assert!(person.asked().is_empty());

    // Not named: the shortest it makes, at the usual size, and priced so.
    let made = call(&tool, json!({"prompt": "waves"}), &ctx).await;
    assert_eq!(made["ok"], true, "{made}");
    assert!(person.asked()[0].contains("4-second 720p video, costs about $0.40"));
}

/// Higgsfield, with every status check answered by `status`.
pub(super) async fn higgsfield(status: impl Fn(&str) -> Value + Send + Sync + 'static) -> Fake {
    Fake::new(move |at, line, _| match line {
        "POST /estimate/maker/film/image-to-video" => priced("0.5"),
        "POST /files/generate-upload-url" => Reply::Json(
            200,
            json!({
                "upload_url": format!("{at}/drop"), "public_url": "https://cdn.example/f.png",
                "upload_headers": {"x-drop": "1"}
            }),
        ),
        "PUT /drop" => Reply::File(Vec::new()),
        "POST /maker/film/image-to-video" => Reply::Json(200, json!({"request_id": "r1"})),
        "GET /requests/r1/status" => Reply::Json(200, status(at)),
        "GET /page" => Reply::File(b"<html>come back later</html>".to_vec()),
        _ => Reply::File(mp4()),
    })
    .await
}

fn done(at: &str) -> Value {
    json!({"status": "completed", "video": {"url": format!("{at}/v.mp4")}})
}

#[tokio::test]
async fn the_first_frame_leaves_the_computer_only_after_a_yes() {
    for pays in [false, true] {
        let fake = higgsfield(done).await;
        let person = Arc::new(Person {
            pays,
            ..Person::default()
        });
        let (dir, ctx) = session(&person);
        std::fs::write(dir.path().join("beach.png"), png()).unwrap();
        let tool = tool(chosen(Provider::Higgsfield, FILM), &fake);
        let args = json!({"prompt": "waves", "first_frame": "beach.png"});
        let made = call(&tool, args, &ctx).await;
        assert!(person.asked()[0].contains("costs about $0.50. Your picture beach.png is sent"));
        if !pays {
            assert!(why(&made).contains("nothing was spent"), "{made}");
            assert_eq!(fake.lines(), ["POST /estimate/maker/film/image-to-video"]);
            continue;
        }
        assert_eq!(made["ok"], true, "{made}");
        let sent = fake.one("PUT /drop");
        assert_eq!(sent.body, png());
        assert_eq!(sent.header("x-drop"), Some("1"));
        assert_eq!(sent.header("authorization"), None);
        assert_eq!(fake.one("GET /v.mp4").header("authorization"), None);
        let start = fake.one("POST /maker/film/image-to-video").json();
        assert_eq!(start["image_url"], "https://cdn.example/f.png");
        assert_eq!(start["duration"], 5);
    }
}

#[tokio::test]
async fn a_job_that_fails_says_why_and_keeps_nothing() {
    let page = |at: &str| json!({"status": "completed", "video": {"url": format!("{at}/page")}});
    let fake = higgsfield(page).await;
    let (dir, ctx) = session(&Person::paying());
    let tool = tool(chosen(Provider::Higgsfield, FILM), &fake);
    let made = call(&tool, json!({"prompt": "waves"}), &ctx).await;
    assert!(why(&made).contains("isn't a video"), "{made}");
    let folder = dir.path().join("artifacts/video-gen");
    assert_eq!(std::fs::read_dir(folder).unwrap().count(), 0);

    for (status, expected) in [
        (json!({"status": "nsfw"}), "content rules"),
        (json!({"status": "failed", "error": "too dark"}), "too dark"),
        (json!({"status": "completed"}), "without a file"),
    ] {
        let fake = higgsfield(move |_| status.clone()).await;
        let made = call(
            &self::tool(chosen(Provider::Higgsfield, FILM), &fake),
            json!({"prompt": "waves"}),
            &ctx,
        )
        .await;
        assert!(why(&made).contains(expected), "{made}");
    }
}

#[tokio::test]
async fn a_slow_clip_can_be_collected_later_without_paying_again() {
    let slow = higgsfield(|_| json!({"status": "in_progress"})).await;
    let (_dir, ctx) = session(&Person::paying());
    let first = tool(chosen(Provider::Higgsfield, FILM), &slow);
    let late = call(&first, json!({"prompt": "waves"}), &ctx).await;
    assert!(why(&late).contains("job_id \"r1\""), "{late}");
    assert!(!slow.lines().iter().any(|l| l.contains("cancel")), "{late}");

    let fake = higgsfield(done).await;
    let person = Person::paying();
    let (_dir, ctx) = session(&person);
    let tool = tool(chosen(Provider::Higgsfield, FILM), &fake);
    let made = call(&tool, json!({"job_id": "r1"}), &ctx).await;
    assert_eq!(made["ok"], true, "{made}");
    assert_eq!(fake.lines(), ["GET /requests/r1/status", "GET /v.mp4"]);
    assert!(person.asked().is_empty(), "nothing new to pay");
    let made = call(&tool, json!({"job_id": "../account"}), &ctx).await;
    assert!(why(&made).contains("which job"), "{made}");
}

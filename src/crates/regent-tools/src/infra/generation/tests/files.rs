//! Fetching the finished file: where Regent goes for it, and what goes along.

use super::Provider;
use super::http::{Api, Found, said};
use super::rig::*;
use super::route::Kind;
use super::save::image_ending;
use super::video_tests::{models, mp4};
use super::video_tool::VideoGenerationTool;
use serde_json::json;

/// The finished file may be somewhere else. The key doesn't follow it there,
/// and neither does Regent when that is another door on this computer.
#[tokio::test]
async fn a_redirect_never_takes_the_key_along() {
    let other = Fake::new(|_, _, _| Reply::File(mp4())).await;
    for (to, opens) in [
        ("/stored.mp4".to_owned(), true),
        (format!("{}/clip.mp4", other.at), false),
    ] {
        let fake = Fake::new(move |_, line, _| match line {
            "GET /videos/models" => models(),
            "POST /videos" => Reply::Json(202, json!({"id": "vid-1"})),
            "GET /videos/vid-1" => Reply::Json(200, json!({"status": "completed"})),
            "GET /stored.mp4" => Reply::File(mp4()),
            _ => Reply::Redirect(to.clone()),
        })
        .await;
        let (_dir, ctx) = session(&Person::paying());
        let setup = setup(chosen(Provider::OpenRouter, "maker/film-1"), &fake);
        let tool = VideoGenerationTool { setup };
        let made = call(&tool, json!({"prompt": "waves"}), &ctx).await;
        assert_eq!(made["ok"] == true, opens, "{made}");
        if opens {
            assert_eq!(fake.one("GET /stored.mp4").header("authorization"), None);
        } else {
            assert!(why(&made).contains("wasn't opened"), "{made}");
        }
    }
    assert!(other.seen().is_empty());
}

#[tokio::test]
async fn a_file_past_its_cap_is_stopped() {
    let fake = Fake::new(|_, _, _| Reply::File(mp4())).await;
    let setup = setup(chosen(Provider::Higgsfield, "maker/film"), &fake);
    let api = Api::new(&setup.route(Kind::Video, (None, None)).unwrap()).unwrap();
    let file = tempfile::NamedTempFile::new().unwrap();
    let found = Found {
        url: api.url("/v.mp4"),
        signed: false,
    };
    let stopped = api.fetch(&found, file.path(), 10).await;
    assert!(stopped.unwrap_err().contains("cap and was stopped"));
    assert!(std::fs::metadata(file.path()).unwrap().len() <= 10);
}

/// Some models draw in SVG and nothing else. A web page isn't a picture.
#[test]
fn a_drawing_counts_and_a_page_does_not() {
    let drawing = br#"<?xml version="1.0"?><svg xmlns="http://www.w3.org/2000/svg"/>"#;
    assert_eq!(image_ending(drawing), Ok("svg"));
    assert_eq!(image_ending(b"<svg/>"), Ok("svg"));
    assert!(image_ending(b"<html><svg/>Try again later</html>").is_err());
}

#[test]
fn a_refusal_reads_as_words() {
    let full = json!({"detail": {"code": "account_queue_full", "message": "Too many queued"}});
    assert_eq!(said(&full), "Too many queued");
    assert_eq!(said(&json!({"detail": "No such model"})), "No such model");
    assert_eq!(said(&json!({"error": {"message": "retired"}})), "retired");
    assert_eq!(said(&json!({})), "no reason given");
}

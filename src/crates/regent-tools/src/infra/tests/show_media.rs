//! What `show_media` makes of each source's answer, on shapes those sources
//! really return (trimmed), plus the live check that is run by hand.

use super::find::{first_gif, first_image, first_model};
use super::*;
use crate::domain::contracts::DenyAll;
use std::sync::Arc;

fn args(kind: &str, query: &str) -> Value {
    json!({ "kind": kind, "query": query })
}

async fn run(args: Value) -> Value {
    let dir = tempfile::tempdir().unwrap();
    let ctx = ToolContext::new(dir.path().to_path_buf(), Arc::new(DenyAll));
    serde_json::from_str(&ShowMediaTool.execute(args, &ctx).await.unwrap()).unwrap()
}

#[test]
fn a_picture_is_the_searchs_best_page_that_has_one_without_tracking() {
    let found = json!({"query": {"pages": {
        "9": {"index": 3, "title": "Giant panda", "thumbnail": {"source": "https://thumb.wikimedia.org/g.jpg"}},
        "2": {"index": 1, "title": "Red Panda (disambiguation)"},
        "5": {"index": 2, "title": "Red panda", "thumbnail": {"source": "https://thumb.wikimedia.org/r.jpg?utm_source=en.wikipedia.org&utm_campaign=api"}}
    }}});
    assert_eq!(
        first_image(&found).unwrap(),
        json!({"kind": "image", "url": "https://thumb.wikimedia.org/r.jpg", "title": "Red panda", "source": "Wikipedia"})
    );
    assert_eq!(first_image(&json!({"batchcomplete": ""})), None, "no hits");
}

#[test]
fn a_gif_is_big_enough_to_see_and_small_enough_to_load() {
    let gif = |index: u64, name: &str, width: u64, size: u64| {
        json!({"index": index, "title": format!("File:{name}.gif"),
               "imageinfo": [{"url": format!("https://upload.wikimedia.org/{name}.gif"), "width": width, "size": size}]})
    };
    let found = json!({"query": {"pages": {
        "-1": gif(1, "tiny", 154, 1_000_000),
        "-2": gif(2, "huge", 600, 17_601_309),
        "-3": gif(3, "good", 800, 217_998),
    }}});
    assert_eq!(first_gif(&found).unwrap()["title"], "good");
    let only_small = json!({"query": {"pages": {"-1": gif(1, "tiny", 154, 1_000_000)}}});
    assert_eq!(first_gif(&only_small).unwrap()["title"], "tiny");
}

#[test]
fn a_model_is_the_first_anyone_may_see_as_an_embed() {
    let uid = "775d6629622740de8a5ed61a959c7506";
    let found = json!({"results": [
        {"uid": "aaaa", "name": "Adults only", "isAgeRestricted": true},
        {"uid": "x/../y", "name": "Not an id", "isAgeRestricted": false},
        {"uid": uid, "name": "Human Heart", "isAgeRestricted": false, "user": {"displayName": "neshallads"}}
    ]});
    let media = first_model(&found).unwrap();
    assert_eq!(
        media["url"],
        format!("https://sketchfab.com/models/{uid}/embed")
    );
    assert_eq!(media["kind"], "model");
    // The card hides Sketchfab's own name bar, so it carries the credit.
    assert_eq!(media["source"], "by neshallads · Sketchfab");
}

/// The App reads the media out of a 500-character preview of the result: one
/// that would be cut is passed over for the next.
#[test]
fn an_answer_too_long_for_the_call_is_passed_over() {
    let long = format!("https://thumb.wikimedia.org/{}.jpg", "%E3".repeat(200));
    let found = json!({"query": {"pages": {
        "1": {"index": 1, "title": "Long", "thumbnail": {"source": long}},
        "2": {"index": 2, "title": "Short", "thumbnail": {"source": "https://thumb.wikimedia.org/s.jpg"}}
    }}});
    let media = first_image(&found).unwrap();
    assert_eq!(media["title"], "Short");
    assert!(json!({ "media": media }).to_string().len() < 500);
}

#[tokio::test]
async fn an_ask_it_cannot_look_up_says_why() {
    assert!(run(args("image", " ")).await["error"].is_string());
    let wrong = run(args("hologram", "cat")).await;
    assert!(wrong["error"].as_str().unwrap().contains("kind must be"));
}

/// `cargo test -p regent-tools show_media -- --ignored --nocapture`
#[tokio::test]
#[ignore = "asks Wikipedia, YouTube and Sketchfab"]
async fn every_kind_is_found_for_real() {
    for (kind, query) in [
        ("image", "red panda"),
        ("gif", "four stroke engine"),
        ("video", "how tides work"),
        ("model", "human heart"),
    ] {
        let started = std::time::Instant::now();
        let found = run(args(kind, query)).await;
        println!("{kind} in {:?}: {found}", started.elapsed());
        assert_eq!(found["media"]["kind"], kind, "{found}");
    }
}

#[test]
fn a_busy_search_is_an_error_and_never_no_such_picture() {
    let busy = json!({"error": {"code": "cirrussearch-too-busy-error", "info": "Search is busy"}});
    assert_eq!(find::refusal(&busy).as_deref(), Some("Search is busy"));
    assert_eq!(find::refusal(&json!({"batchcomplete": ""})), None);
}

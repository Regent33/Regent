//! `POST /call/screen`: Butler's Share screen switch (file-size rule; a
//! submodule of the HTTP tests, sharing their harness).

use super::{app, req};
use axum::body::Body;
use axum::http::StatusCode;
use std::time::{Duration, SystemTime};
use tower::ServiceExt;

#[tokio::test]
async fn sharing_the_screen_needs_the_call_token_and_off_is_immediate() {
    // One temp home for every test that writes under it (the env is shared).
    let home = super::super::call_side::tests::shared_home();
    let marker = home.join("voice").join("screen-share.on");
    let (app, _) = app();
    let post = |token: Option<&str>, body: &'static str| {
        let mut r = req("POST", "/call/screen").header("content-type", "application/json");
        if let Some(t) = token {
            r = r.header("x-call-token", t);
        }
        r.body(Body::from(body)).unwrap()
    };

    let drive_by = app.clone().oneshot(post(None, "{}")).await.unwrap();
    assert_eq!(drive_by.status(), StatusCode::UNAUTHORIZED);
    assert!(!marker.exists(), "a page without the token shares nothing");

    let on = app
        .clone()
        .oneshot(post(Some("sekrit"), r#"{"on":true}"#))
        .await
        .unwrap();
    assert_eq!(on.status(), StatusCode::OK);
    assert!(marker.exists());

    // Every beat must move the marker's time, which is what point_at reads.
    // Rewriting an empty file with nothing left it alone, so sharing lapsed
    // 10 s after it was switched on (found driving the App, 2026-10-18).
    let old = SystemTime::now() - Duration::from_secs(60);
    let file = std::fs::File::options().write(true).open(&marker).unwrap();
    file.set_modified(old).unwrap();
    drop(file);
    let beat = app
        .clone()
        .oneshot(post(Some("sekrit"), r#"{"on":true}"#))
        .await
        .unwrap();
    assert_eq!(beat.status(), StatusCode::OK);
    let age = std::fs::metadata(&marker)
        .and_then(|m| m.modified())
        .unwrap()
        .elapsed()
        .unwrap();
    assert!(
        age < Duration::from_secs(5),
        "the beat refreshed it: {age:?}"
    );

    let off = app
        .oneshot(post(Some("sekrit"), r#"{"on":false}"#))
        .await
        .unwrap();
    assert_eq!(off.status(), StatusCode::OK);
    assert!(!marker.exists(), "off takes effect now, not in 10 s");
}

#[tokio::test]
async fn an_unknown_call_or_missing_switch_cannot_start_screen_sharing() {
    let _ = super::super::call_side::tests::shared_home();
    let (app, _) = app();
    let request = |id: Option<&str>, body: &'static str| {
        let mut r = req("POST", "/call/screen").header("x-call-token", "sekrit");
        if let Some(id) = id {
            r = r.header("x-call-session", id);
        }
        r.body(Body::from(body)).unwrap()
    };
    let unknown = app
        .clone()
        .oneshot(request(Some("unknown"), r#"{"on":true}"#))
        .await
        .unwrap();
    assert_eq!(unknown.status(), StatusCode::NOT_FOUND);
    let empty = app.oneshot(request(None, "{}")).await.unwrap();
    assert_eq!(empty.status(), StatusCode::BAD_REQUEST);
}

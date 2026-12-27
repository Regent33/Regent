//! Unit tests for `/call/camera` (file-size rule; #[path]).
use super::super::tests::{app, req};
use axum::body::Body;
use axum::http::StatusCode;
use std::path::Path;
use std::sync::OnceLock;
use tower::ServiceExt;

/// One temp `REGENT_HOME` for every test here that writes under it: the env
/// is process-wide, so two tests each setting their own would race.
pub(in crate::infra::http) fn shared_home() -> &'static Path {
    static HOME: OnceLock<tempfile::TempDir> = OnceLock::new();
    HOME.get_or_init(|| {
        let dir = tempfile::tempdir().unwrap();
        // SAFETY: set once, before any request that reads it is made.
        unsafe { std::env::set_var("REGENT_HOME", dir.path()) };
        dir
    })
    .path()
}

fn post(token: Option<&str>, body: String) -> axum::http::Request<Body> {
    let mut r = req("POST", "/call/camera").header("content-type", "application/json");
    if let Some(t) = token {
        r = r.header("x-call-token", t);
    }
    r.body(Body::from(body)).unwrap()
}

fn status_file() -> std::path::PathBuf {
    shared_home().join("voice").join("camera-status.json")
}

#[tokio::test]
async fn camera_status_is_token_gated_validated_and_written() {
    let _ = shared_home();
    let (app, _) = app();
    let _ = std::fs::remove_file(status_file()); // the only test touching it

    let drive_by = app
        .clone()
        .oneshot(post(None, r#"{"state":"off"}"#.into()))
        .await
        .unwrap();
    assert_eq!(drive_by.status(), StatusCode::UNAUTHORIZED);
    let wrong = app
        .clone()
        .oneshot(post(Some("nope"), r#"{"state":"off"}"#.into()))
        .await
        .unwrap();
    assert_eq!(wrong.status(), StatusCode::UNAUTHORIZED);
    assert!(
        !status_file().exists(),
        "a page without the token writes nothing"
    );

    let bad = app
        .clone()
        .oneshot(post(Some("sekrit"), r#"{"state":"sideways"}"#.into()))
        .await
        .unwrap();
    assert_eq!(bad.status(), StatusCode::BAD_REQUEST);
    let junk = app
        .oneshot(post(Some("sekrit"), "nope".into()))
        .await
        .unwrap();
    assert_eq!(junk.status(), StatusCode::BAD_REQUEST);
    assert!(!status_file().exists());

    // A right token writes it, with the device trimmed to 80 chars.
    let (app, _) = self::app();
    let long = "x".repeat(300);
    let body = format!(r#"{{"state":"black","device":"{long}"}}"#);
    let res = app.oneshot(post(Some("sekrit"), body)).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let v: serde_json::Value =
        serde_json::from_slice(&std::fs::read(status_file()).unwrap()).unwrap();
    assert_eq!(v["state"], "black");
    assert_eq!(v["device"].as_str().unwrap().chars().count(), 80);
    assert!(v["at"].as_u64().unwrap() > 0);
}

#[test]
fn concurrent_status_writes_never_trip_over_each_other() {
    // Two POSTs at once used to share one temp file: interleaved bytes, or a
    // rename of a file the other had just moved (a 500 to the call page).
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_path_buf();
    let failures: usize = (0..8)
        .map(|n| {
            let path = path.clone();
            std::thread::spawn(move || {
                let status = format!("{{\"state\":\"on\",\"device\":\"cam {n}\"}}");
                (0..60)
                    .filter(|_| super::write_status(&path, &status).is_err())
                    .count()
            })
        })
        .collect::<Vec<_>>()
        .into_iter()
        .map(|t| t.join().unwrap())
        .sum();
    assert_eq!(failures, 0, "a write failed");
    let last = std::fs::read_to_string(path.join("camera-status.json")).unwrap();
    assert!(
        serde_json::from_str::<serde_json::Value>(&last).is_ok(),
        "{last}"
    );
    let leftovers = std::fs::read_dir(&path)
        .unwrap()
        .filter(|e| {
            e.as_ref()
                .unwrap()
                .file_name()
                .to_string_lossy()
                .ends_with(".tmp")
        })
        .count();
    assert_eq!(leftovers, 0, "temp files left behind");
}

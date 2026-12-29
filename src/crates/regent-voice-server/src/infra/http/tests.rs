//! Security-gate behavior tests for the HTTP surface.

use super::{AppState, router};
use crate::infra::engines::Engines;
use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use std::sync::Arc;
use tokio::sync::RwLock;
use tower::ServiceExt;

use super::pages::CALL_PROTOCOL;

#[path = "screen_tests.rs"]
mod screen;

pub(super) fn app() -> (Router, Arc<AppState>) {
    let state = Arc::new(AppState {
        engines: RwLock::new(Engines::default()),
        deacon: RwLock::new(None),
        agent_note: RwLock::new("test".into()),
        // Tests never spawn a real deacon: keep the retry gate far away.
        agent_retry_at: RwLock::new(Some(
            std::time::Instant::now() + std::time::Duration::from_secs(3600),
        )),
        token: "sekrit".into(),
        address: "127.0.0.1:8000".into(),
        last_heard: Arc::default(),
        cards: Arc::default(),
        live: Arc::default(),
        early: Arc::default(),
        ready: Arc::default(),
        rest: Default::default(),
    });
    (router(Arc::clone(&state)), state)
}

pub(super) fn req(method: &str, uri: &str) -> axum::http::request::Builder {
    Request::builder()
        .method(method)
        .uri(uri)
        .header(header::HOST, "localhost:8000")
}

#[tokio::test]
async fn health_identifies_the_call_protocol_for_stale_server_detection() {
    let (app, _) = app();
    let response = app
        .oneshot(req("GET", "/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let body = axum::body::to_bytes(response.into_body(), 1_000_000)
        .await
        .unwrap();
    let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(value["call_protocol"], CALL_PROTOCOL);
}

/// What a program that only holds the port can't answer.
#[tokio::test]
async fn it_shows_that_it_is_regents_own_to_whoever_asks() {
    let (app, _) = app();
    let ask = async |nonce: &str| {
        let asked = req("GET", &format!("/prove?nonce={nonce}"));
        let answer = app.clone().oneshot(asked.body(Body::empty()).unwrap());
        let answer = answer.await.unwrap();
        let status = answer.status();
        let body = axum::body::to_bytes(answer.into_body(), 1000).await;
        (status, String::from_utf8(body.unwrap().to_vec()).unwrap())
    };
    let nonce = "00112233445566778899aabbccddeeff";
    let expected = crate::domain::proof::proof("127.0.0.1:8000", nonce, "sekrit");
    assert_eq!(ask(nonce).await, (StatusCode::OK, expected));
    let (status, said) = ask("short").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(!said.contains("sekrit"), "{said}");
}

#[tokio::test]
async fn non_local_host_is_forbidden() {
    let (app, _) = app();
    let r = Request::builder()
        .method("GET")
        .uri("/health")
        .header(header::HOST, "evil.tld")
        .body(Body::empty())
        .unwrap();
    assert_eq!(
        app.oneshot(r).await.unwrap().status(),
        StatusCode::FORBIDDEN
    );
}

#[path = "call_tests.rs"]
mod calls;

#[tokio::test]
async fn cors_grant_only_for_the_call_ui_origin() {
    let (app, _) = app();
    let allowed = req("GET", "/health")
        .header(header::ORIGIN, "http://localhost:3000")
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(allowed).await.unwrap();
    assert_eq!(
        res.headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .unwrap(),
        "http://localhost:3000"
    );
    let other = req("GET", "/health")
        .header(header::ORIGIN, "http://attacker.example")
        .body(Body::empty())
        .unwrap();
    let res = app.oneshot(other).await.unwrap();
    assert!(
        res.headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_none(),
        "no CORS grant for unknown origins — the browser blocks the read"
    );
}

/// A page can't read the answer, but its form post would still have been
/// transcribed, on this computer or on the owner's account.
#[tokio::test]
async fn another_web_page_cannot_make_the_server_work() {
    let (app, _) = app();
    let post = |origin: Option<&'static str>| {
        let app = app.clone();
        async move {
            let mut r = req("POST", "/v1/audio/transcriptions")
                .header(header::CONTENT_TYPE, "multipart/form-data; boundary=x");
            if let Some(origin) = origin {
                r = r.header(header::ORIGIN, origin);
            }
            let r = r.body(Body::from("--x--\r\n")).unwrap();
            app.oneshot(r).await.unwrap().status()
        }
    };
    for page in ["http://attacker.example", "null", "http://localhost:9000"] {
        assert_eq!(post(Some(page)).await, StatusCode::FORBIDDEN, "{page}");
    }
    // It has no pages of its own any more, so none is let through as one.
    let own = "http://localhost:8000";
    assert_eq!(post(Some(own)).await, StatusCode::FORBIDDEN);
    // The App, and a program (which sends no origin), are asked for the token.
    for page in [Some("tauri://localhost"), None] {
        assert_eq!(post(page).await, StatusCode::UNAUTHORIZED, "{page:?}");
    }
}

#[tokio::test]
async fn preflight_answers_for_the_allowed_origin() {
    let (app, _) = app();
    let r = req("OPTIONS", "/call/turn")
        .header(header::ORIGIN, "http://localhost:3000")
        .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
        .body(Body::empty())
        .unwrap();
    let res = app.oneshot(r).await.unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let allow = res
        .headers()
        .get(header::ACCESS_CONTROL_ALLOW_HEADERS)
        .unwrap();
    assert!(allow.to_str().unwrap().contains("x-call-token"));
}

/// Sandbox critic C3: any local process can ask, so no route hands the token
/// out. The App reads it over IPC. The call page in the browser was retired on
/// 2026-12-29.
#[tokio::test]
async fn there_is_no_page_and_no_route_that_hands_out_the_token() {
    let (app, _) = app();
    for path in ["/", "/call", "/ui/style.css"] {
        let r = req("GET", path).body(Body::empty()).unwrap();
        let status = app.clone().oneshot(r).await.unwrap().status();
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
    }
    for path in ["/call/token", "/health"] {
        let r = req("GET", path).body(Body::empty()).unwrap();
        let res = app.clone().oneshot(r).await.unwrap();
        let body = axum::body::to_bytes(res.into_body(), 1_000_000)
            .await
            .unwrap();
        assert!(!String::from_utf8_lossy(&body).contains("sekrit"), "{path}");
    }
}

#[test]
fn the_token_is_published_only_inside_the_regent_home() {
    let dir = tempfile::tempdir().unwrap();
    let file = super::publish_token(dir.path(), "sekrit").unwrap();
    assert_eq!(file, dir.path().join("voice-call.token"));
    assert_eq!(std::fs::read_to_string(file).unwrap(), "sekrit");
}

// A server the CLI started never got the App's grant, and Butler failed.
#[tokio::test]
async fn the_desktop_app_is_granted_without_an_env_grant_and_lookalikes_are_not() {
    let (app, _) = app();
    let grant = |origin: &'static str| {
        let app = app.clone();
        async move {
            let r = req("OPTIONS", "/call/turn")
                .header(header::ORIGIN, origin)
                .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
                .body(Body::empty())
                .unwrap();
            let res = app.oneshot(r).await.unwrap();
            res.headers()
                .get(header::ACCESS_CONTROL_ALLOW_HEADERS)
                .map(|h| h.to_str().unwrap().to_owned())
        }
    };
    let allowed = grant("http://tauri.localhost")
        .await
        .expect("the App is granted");
    assert!(allowed.contains("x-call-session"), "{allowed}");
    assert_eq!(grant("http://tauri.localhost.evil.example").await, None);
}

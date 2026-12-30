use super::super::tests::{app, req};
use crate::infra::engines::AsrEngine;
use axum::Router;
use axum::body::Body;
use axum::http::StatusCode;
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

/// Hears the text the "recording" is.
struct Local;
impl AsrEngine for Local {
    fn transcribe(&self, audio: &[u8], _: Option<&str>) -> Result<String, String> {
        Ok(String::from_utf8_lossy(audio).into_owned())
    }
    fn local_preview(&self) -> Option<(Arc<dyn AsrEngine>, Option<String>)> {
        Some((Arc::new(Local), None))
    }
}

/// Only this service hears it: nothing may go out while they still talk.
struct Hosted;
impl AsrEngine for Hosted {
    fn transcribe(&self, _: &[u8], _: Option<&str>) -> Result<String, String> {
        panic!("sent out to be heard ahead")
    }
}

async fn ask(app: &Router, session: &str, audio: Vec<u8>) -> (StatusCode, Value) {
    let request = req("POST", "/call/ahead")
        .header("x-call-token", "sekrit")
        .header("x-call-session", session)
        .body(Body::from(audio))
        .unwrap();
    let reply = app.clone().oneshot(request).await.unwrap();
    let status = reply.status();
    let body = axum::body::to_bytes(reply.into_body(), 10_000)
        .await
        .unwrap();
    (status, serde_json::from_slice(&body).unwrap_or_default())
}

#[tokio::test]
async fn the_words_so_far_reach_the_agent_and_its_answer_the_app() {
    let (app, state) = app();
    let (deacon, mut seen) = crate::infra::deacon::fake::deacon();
    let session = deacon.begin_session().await.unwrap();
    *state.deacon.write().await = Some(deacon);
    let nothing = json!({"done": false, "again": false});

    state.engines.write().await.asr = Some(Arc::new(Hosted));
    let (_, reply) = ask(&app, &session, b"test".to_vec()).await;
    assert_eq!(reply, nothing);

    state.engines.write().await.asr = Some(Arc::new(Local));
    let (_, reply) = ask(&app, &session, vec![b'a'; super::MOST + 1]).await;
    assert_eq!(reply, nothing, "too long to be a first request");
    let (_, reply) = ask(&app, &session, b"test".to_vec()).await;
    assert_eq!(reply, json!({"done": true, "again": false}));

    let mut called = Vec::new();
    while let Ok(method) = seen.try_recv() {
        called.push(method);
    }
    assert_eq!(called, ["session.create", "turn.ahead"], "asked just once");

    let (status, _) = ask(&app, "someone-elses", b"test".to_vec()).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn it_needs_the_token_and_a_session() {
    let (app, _) = app();
    let bad = req("POST", "/call/ahead").body(Body::empty()).unwrap();
    let status = app.clone().oneshot(bad).await.unwrap().status();
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let nobody = req("POST", "/call/ahead")
        .header("x-call-token", "sekrit")
        .body(Body::empty())
        .unwrap();
    let status = app.oneshot(nobody).await.unwrap().status();
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

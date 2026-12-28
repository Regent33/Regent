use super::super::tests::{app, req};
use crate::infra::call_asr::CallAsr;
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
}

/// Only a hosted service could hear it.
struct Hosted;
impl AsrEngine for Hosted {
    fn transcribe(&self, _: &[u8], _: Option<&str>) -> Result<String, String> {
        panic!("the room was sent out")
    }
}

async fn ask(app: &Router, uri: &str, token: &str, said: &'static str) -> (StatusCode, Value) {
    let request = req("POST", uri)
        .header("x-call-token", token)
        .body(Body::from(said))
        .unwrap();
    let reply = app.clone().oneshot(request).await.unwrap();
    let status = reply.status();
    let body = axum::body::to_bytes(reply.into_body(), 10_000)
        .await
        .unwrap();
    (status, serde_json::from_slice(&body).unwrap_or_default())
}

#[tokio::test]
async fn it_answers_the_phrase_and_never_repeats_other_talk() {
    let (app, state) = app();
    state.engines.write().await.asr = Some(Arc::new(CallAsr::new(Some(Arc::new(Local)))));
    let no = json!({"wake": false, "again": false, "rest": ""});
    let other = "The parcel is under the stairs.";
    assert_eq!(ask(&app, "/call/wake", "sekrit", other).await.1, no);
    assert_eq!(
        ask(
            &app,
            "/call/wake?done=1",
            "sekrit",
            "Hey Regent, open Notepad."
        )
        .await
        .1,
        json!({"wake": true, "again": false, "rest": "open Notepad."})
    );
    assert_eq!(
        ask(&app, "/call/wake", "sekrit", "Hey").await.1["again"],
        true
    );
    assert_eq!(ask(&app, "/call/wake?done=1", "sekrit", "Hey").await.1, no);
}

#[tokio::test]
async fn words_said_over_his_voice_are_heard_here_and_never_sent_out() {
    let (app, state) = app();
    state.engines.write().await.asr = Some(Arc::new(CallAsr::new(Some(Arc::new(Local)))));
    let (status, heard) = ask(&app, "/call/words", "sekrit", " No, wait. ").await;
    assert_eq!(
        (status, heard),
        (StatusCode::OK, json!({"heard": "No, wait."}))
    );
    let guess = ask(&app, "/call/words", "guess", "No.").await.0;
    assert_eq!(guess, StatusCode::UNAUTHORIZED);
    state.engines.write().await.asr = Some(Arc::new(Hosted));
    let away = ask(&app, "/call/words", "sekrit", "No.").await.0;
    assert_eq!(away, StatusCode::SERVICE_UNAVAILABLE);
}

#[tokio::test]
async fn it_needs_the_token_and_a_recognizer_on_this_computer() {
    let (app, state) = app();
    let status = async |token| ask(&app, "/call/wake", token, "Hey Regent").await.0;
    assert_eq!(status("guess").await, StatusCode::UNAUTHORIZED);
    state.engines.write().await.asr = Some(Arc::new(Hosted));
    assert_eq!(status("sekrit").await, StatusCode::SERVICE_UNAVAILABLE);
}

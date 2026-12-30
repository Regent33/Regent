use super::super::tests::{app, req};
use crate::infra::engines::AsrEngine;
use axum::Router;
use axum::body::Body;
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

struct Hears(&'static str, bool);
impl AsrEngine for Hears {
    fn transcribe(&self, _: &[u8], _: Option<&str>) -> Result<String, String> {
        Ok(self.0.into())
    }
    fn local_preview(&self) -> Option<(Arc<dyn AsrEngine>, Option<String>)> {
        Some((Arc::new(Hears(self.0, false)), None))
    }
    fn hosted_active(&self) -> bool {
        self.1
    }
}

/// Half a second of a tone, then `quiet` samples of nothing.
fn wav(quiet: usize) -> Vec<u8> {
    let sound = (0..8000).map(|i| if i % 40 < 20 { 6000 } else { -6000 });
    let samples: Vec<i16> = sound.chain(std::iter::repeat_n(0, quiet)).collect();
    regent_speech::wav::encode(&regent_kernel::AudioBuffer::new(samples, 16000, 1))
}

async fn ask(app: &Router, audio: Vec<u8>) -> Value {
    let request = req("POST", "/call/prepare?note=Asked%20from%20Chrome.")
        .header("x-call-token", "sekrit")
        .header("x-call-session", "s1")
        .body(Body::from(audio))
        .unwrap();
    let reply = app.clone().oneshot(request).await.unwrap();
    let body = axum::body::to_bytes(reply.into_body(), 10_000).await;
    serde_json::from_slice(&body.unwrap()).unwrap_or_default()
}

/// What the App hears back, and whether the agent started on an answer.
async fn prepared(asr: Hears, quiet: usize) -> (Value, bool) {
    after(None, asr, quiet).await
}

/// `last`: what this computer heard of the turn before, and a hosted listener.
async fn after(last: Option<[&str; 2]>, asr: Hears, quiet: usize) -> (Value, bool) {
    let (app, state) = app();
    let (deacon, mut seen) = crate::infra::deacon::fake::deacon();
    deacon.begin_session().await.unwrap();
    *state.deacon.write().await = Some(deacon);
    state.engines.write().await.asr = Some(Arc::new(asr));
    if let Some([here, hosted]) = last {
        state.ready.compare(here, hosted);
    }
    let reply = ask(&app, wav(quiet)).await;
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    let mut started = false;
    while let Ok(method) = seen.try_recv() {
        started |= method == "turn.head_start";
    }
    (reply, started)
}

/// "Could you help me write an email?" is what a listener makes of the first
/// half of "... an email to my boss?". While the voice goes on, so may they.
#[tokio::test]
async fn a_whole_question_starts_the_answer_once_the_voice_fades() {
    let whole = || Hears("What time is it?", false);
    let (reply, started) = prepared(whole(), 0).await;
    assert_eq!(
        reply,
        json!({"complete": true, "again": true, "more": false})
    );
    assert!(!started);
    assert!(prepared(whole(), 700).await.1);
}

#[tokio::test]
async fn half_a_sentence_never_starts_it() {
    let (reply, started) = prepared(Hears("Would you please", false), 1600).await;
    assert_eq!(reply["complete"], false, "a pause is no proof");
    assert!(!started);
}

#[tokio::test]
async fn words_that_were_whole_stay_whole_when_a_mark_is_missing() {
    let (app, state) = app();
    let (deacon, _seen) = crate::infra::deacon::fake::deacon();
    deacon.begin_session().await.unwrap();
    *state.deacon.write().await = Some(deacon);
    for (hears, complete) in [
        ("What time is it", false),
        ("What time is it?", true),
        ("What time is it", true),
        ("What time is it in", false),
    ] {
        state.engines.write().await.asr = Some(Arc::new(Hears(hears, false)));
        assert_eq!(ask(&app, wav(1600)).await["complete"], complete, "{hears}");
    }
}

/// The hosted listener's words are the turn's, whatever the marks around them. A request made for other words
/// would be wasted every time, so it stops while the two hear differently.
#[tokio::test]
async fn beside_a_hosted_listener_it_counts_while_both_hear_alike() {
    let asked = || Hears("What time is it?", true);
    let (reply, started) = prepared(asked(), 1600).await;
    assert_eq!(reply["complete"], true);
    assert!(started);
    let unlike = Some(["And on the rest now.", "Anong oras na?"]);
    let (reply, started) = after(unlike, asked(), 1600).await;
    // It is their turn's end all the same: only the answer isn't begun.
    assert_eq!(
        reply,
        json!({"complete": true, "again": true, "more": false})
    );
    assert!(!started);
    let alike = Some([" Thank you", "Thank you."]);
    assert!(after(alike, asked(), 1600).await.1);
}

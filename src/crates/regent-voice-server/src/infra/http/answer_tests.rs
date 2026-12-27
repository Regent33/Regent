//! `/call/answer` and the card it answers (A7).
use crate::domain::spoken_answer::Heard;
use crate::infra::deacon::fake;
use crate::infra::http::tests::{app, req};
use axum::body::Body;
use axum::http::StatusCode;
use serde_json::json;
use tower::ServiceExt;

/// A tapped card is done: words said after the tap start a turn as usual,
/// and are never held back for a card that no longer waits.
#[tokio::test]
async fn a_tapped_card_no_longer_waits() {
    let (app, state) = app();
    let (rpc, _seen) = fake::deacon();
    *state.deacon.write().await = Some(rpc);
    state.cards.put(
        "",
        &json!({"id": "approve-1", "questions": [
            {"id": "allow", "prompt": "Allow it?", "kind": "confirm"}]}),
        "",
    );
    assert_eq!(state.cards.answer("", "hmm"), Heard::Waits, "up before");
    let tap = req("POST", "/call/answer")
        .header("x-call-token", "sekrit")
        .body(Body::from(
            r#"{"questionnaire_id":"approve-1","answers":[],"cancelled":false}"#,
        ))
        .unwrap();
    assert_eq!(app.oneshot(tap).await.unwrap().status(), StatusCode::OK);
    assert_eq!(state.cards.answer("", "hmm"), Heard::NewTurn);
}

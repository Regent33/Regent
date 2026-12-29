use super::*;

#[tokio::test]
async fn call_turn_requires_the_token() {
    let (app, _) = app();
    let bad = req("POST", "/call/turn").body(Body::empty()).unwrap();
    assert_eq!(
        app.clone().oneshot(bad).await.unwrap().status(),
        StatusCode::UNAUTHORIZED
    );
    let good = req("POST", "/call/turn")
        .header("x-call-token", "sekrit")
        .body(Body::empty())
        .unwrap();
    assert_eq!(app.oneshot(good).await.unwrap().status(), StatusCode::OK);
}

#[tokio::test]
async fn call_text_is_token_gated_and_validates_input() {
    let (app, _) = app();
    let bad = req("POST", "/call/text").body(Body::from("hello")).unwrap();
    assert_eq!(
        app.clone().oneshot(bad).await.unwrap().status(),
        StatusCode::UNAUTHORIZED
    );
    let blank = req("POST", "/call/text")
        .header("x-call-token", "sekrit")
        .body(Body::from("   "))
        .unwrap();
    assert_eq!(
        app.clone().oneshot(blank).await.unwrap().status(),
        StatusCode::BAD_REQUEST
    );
    let good = req("POST", "/call/text")
        .header("x-call-token", "sekrit")
        .body(Body::from("hello"))
        .unwrap();
    assert_eq!(app.oneshot(good).await.unwrap().status(), StatusCode::OK);
}

/// `/call/answer` resumes a paused agent turn, so it is gated exactly like
/// `/call/turn`: a drive-by page must not be able to answer a question the
/// user is being asked. The size cap and the JSON check are the other two
/// halves of the same boundary.
#[tokio::test]
async fn call_answer_is_token_gated_and_validates_input() {
    let (app, _) = app();
    let anonymous = req("POST", "/call/answer")
        .body(Body::from(r#"{"questionnaire_id":"q","answers":[]}"#))
        .unwrap();
    assert_eq!(
        app.clone().oneshot(anonymous).await.unwrap().status(),
        StatusCode::UNAUTHORIZED
    );

    let not_json = req("POST", "/call/answer")
        .header("x-call-token", "sekrit")
        .body(Body::from("not json at all"))
        .unwrap();
    assert_eq!(
        app.clone().oneshot(not_json).await.unwrap().status(),
        StatusCode::BAD_REQUEST
    );

    let too_big = req("POST", "/call/answer")
        .header("x-call-token", "sekrit")
        .body(Body::from(vec![b'x'; 64 * 1024 + 1]))
        .unwrap();
    assert_eq!(
        app.clone().oneshot(too_big).await.unwrap().status(),
        StatusCode::PAYLOAD_TOO_LARGE
    );

    // Authorised and well-formed, but no call is up: the answer has nowhere to
    // go, and that is reported rather than swallowed as a success.
    let orphan = req("POST", "/call/answer")
        .header("x-call-token", "sekrit")
        .body(Body::from(r#"{"questionnaire_id":"q","answers":[]}"#))
        .unwrap();
    assert_eq!(
        app.oneshot(orphan).await.unwrap().status(),
        StatusCode::SERVICE_UNAVAILABLE
    );
}

#[tokio::test]
async fn call_session_is_token_gated() {
    let (app, _) = app();
    let missing = req("POST", "/call/session").body(Body::empty()).unwrap();
    assert_eq!(
        app.clone().oneshot(missing).await.unwrap().status(),
        StatusCode::UNAUTHORIZED
    );
    let allowed = req("POST", "/call/session")
        .header("x-call-token", "sekrit")
        .body(Body::empty())
        .unwrap();
    assert_eq!(
        app.oneshot(allowed).await.unwrap().status(),
        StatusCode::SERVICE_UNAVAILABLE
    );
}

#[tokio::test]
async fn preparing_speech_requires_the_token_and_a_live_named_session() {
    let (app, _) = app();
    for (token, expected) in [
        ("", StatusCode::UNAUTHORIZED),
        ("sekrit", StatusCode::BAD_REQUEST),
    ] {
        let request = req("POST", "/call/prepare")
            .header("x-call-token", token)
            .body(Body::empty())
            .unwrap();
        assert_eq!(
            app.clone().oneshot(request).await.unwrap().status(),
            expected
        );
    }
}

#[tokio::test]
async fn interruption_probe_requires_call_token() {
    let (app, _) = app();
    let bad = req("POST", "/call/verify").body(Body::empty()).unwrap();
    assert_eq!(
        app.oneshot(bad).await.unwrap().status(),
        StatusCode::UNAUTHORIZED
    );
}

/// Asked in the first seconds after start-up, a question waits for the voice
/// instead of coming back as text with an error.
#[tokio::test]
async fn a_question_asked_while_the_voice_loads_waits_for_it() {
    let (app, state) = app();
    *state.engines.write().await = Engines::unavailable(crate::infra::local::LOADING);
    let loading = Arc::clone(&state);
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
        *loading.engines.write().await = Engines::unavailable("loaded by now");
    });
    let asked = req("POST", "/call/text")
        .header("x-call-token", "sekrit")
        .body(Body::from("hello"))
        .unwrap();
    let reply = app.oneshot(asked).await.unwrap().into_body();
    let lines = axum::body::to_bytes(reply, 1_000_000).await.unwrap();
    let lines = String::from_utf8_lossy(&lines);
    assert!(lines.contains("loaded by now"), "{lines}");
}

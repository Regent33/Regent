//! `/call/file`: who may hand a file to a call.
use crate::infra::deacon::fake;
use crate::infra::http::tests::{app, req};
use axum::body::Body;
use axum::http::StatusCode;
use tower::ServiceExt;

async fn posted(session: Option<&str>, token: &str) -> StatusCode {
    let (app, state) = app();
    let (rpc, _seen) = fake::deacon();
    assert_eq!(rpc.begin_session().await.as_deref(), Some("s1"));
    *state.deacon.write().await = Some(rpc);
    let mut post = req("POST", "/call/file?name=cat.png").header("x-call-token", token);
    if let Some(session) = session {
        post = post.header("x-call-session", session);
    }
    let post = post.body(Body::from("abc")).unwrap();
    app.oneshot(post).await.unwrap().status()
}

#[tokio::test]
async fn only_a_call_of_ours_with_the_token_can_be_handed_a_file() {
    assert_eq!(posted(Some("s1"), "wrong").await, StatusCode::UNAUTHORIZED);
    assert_eq!(posted(None, "sekrit").await, StatusCode::BAD_REQUEST);
    assert_eq!(posted(Some("s9"), "sekrit").await, StatusCode::NOT_FOUND);
    assert_eq!(posted(Some("s1"), "sekrit").await, StatusCode::OK);
}

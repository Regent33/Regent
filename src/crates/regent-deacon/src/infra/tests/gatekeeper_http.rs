//! The Gatekeeper layer's HTTP adapter against a real local server
//! (127.0.0.1:0): every status System One documents, a slow endpoint, an
//! oversized body, a redirect, a dropped and a refused connection, and a key
//! that must never reach a log line.

use super::ReqwestJsonHttp;
use axum::Router;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::post;
use regent_gatekeeper::{HttpError, JsonHttp, MAX_RESPONSE_BYTES};
use serde_json::json;
use std::time::Duration;
use tokio::io::AsyncReadExt;

pub(super) const KEY: &str = "tsk-gatekeeper-http-test-0123456789";
pub(super) const T: Duration = Duration::from_millis(800);

async fn answer(headers: HeaderMap) -> impl IntoResponse {
    let bearer = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok());
    if bearer != Some(&format!("Bearer {KEY}")) {
        return (StatusCode::UNAUTHORIZED, "bad key").into_response();
    }
    let body = json!({
        "model": "jev-1.13.0",
        "answers": {"ok": {"type": "noul", "noul": 0.97}},
        "usage": {"input_tokens": 120, "output_tokens": 0}
    });
    (StatusCode::OK, axum::Json(body)).into_response()
}

pub(super) async fn serve() -> String {
    let app = Router::new()
        .route("/ok/systemone", post(answer))
        .route(
            "/busy/systemone",
            post(|| async {
                (
                    StatusCode::TOO_MANY_REQUESTS,
                    [(header::RETRY_AFTER, "7")],
                    "slow down",
                )
            }),
        )
        .route(
            "/overloaded/systemone",
            post(|| async { StatusCode::from_u16(529).unwrap() }),
        )
        .route(
            "/slow/systemone",
            post(|| async {
                tokio::time::sleep(Duration::from_secs(5)).await;
                "late"
            }),
        )
        .route(
            "/huge/systemone",
            post(|| async { vec![b'x'; MAX_RESPONSE_BYTES * 2] }),
        )
        .route(
            "/redirect/systemone",
            post(|| async {
                (
                    StatusCode::TEMPORARY_REDIRECT,
                    [(header::LOCATION, "http://127.0.0.1:9/steal")],
                )
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    format!("http://{addr}")
}

async fn post_to(url: &str) -> Result<regent_gatekeeper::HttpReply, HttpError> {
    ReqwestJsonHttp::new()
        .post_json(url, KEY, &json!({"model": "m"}), T)
        .await
}

#[tokio::test]
async fn statuses_reach_the_backend_with_the_servers_retry_hint() {
    let base = serve().await;
    let ok = post_to(&format!("{base}/ok/systemone")).await.unwrap();
    assert_eq!(ok.status, 200, "the bearer key arrived intact");
    let busy = post_to(&format!("{base}/busy/systemone")).await.unwrap();
    assert_eq!((busy.status, busy.retry_after_secs), (429, Some(7)));
    assert_eq!(
        post_to(&format!("{base}/overloaded/systemone"))
            .await
            .unwrap()
            .status,
        529
    );
    let bad = ReqwestJsonHttp::new()
        .post_json(&format!("{base}/ok/systemone"), "wrong", &json!({}), T)
        .await
        .unwrap();
    assert_eq!(bad.status, 401);
}

#[tokio::test]
async fn slow_oversized_and_redirecting_endpoints_are_contained() {
    let base = serve().await;
    assert_eq!(
        post_to(&format!("{base}/slow/systemone")).await,
        Err(HttpError::Timeout)
    );
    let huge = post_to(&format!("{base}/huge/systemone")).await.unwrap();
    assert_eq!(
        huge.body.len(),
        MAX_RESPONSE_BYTES + 1,
        "cut one past the parser's cap"
    );
    let redirect = post_to(&format!("{base}/redirect/systemone"))
        .await
        .unwrap();
    assert_eq!(redirect.status, 307, "never followed: the key stays put");
}

#[tokio::test]
async fn dropped_and_refused_connections_are_errors_never_answers() {
    // Accept, read the request, hang up without replying.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        if let Ok((mut socket, _)) = listener.accept().await {
            let mut buf = [0_u8; 2048];
            let _ = socket.read(&mut buf).await;
        }
    });
    assert!(post_to(&format!("http://{addr}/systemone")).await.is_err());

    // Nothing listening: offline, which the breaker treats as "stop asking".
    // A generous budget on purpose: Windows retries a refused SYN for ~2 s
    // before reporting it, so under a 450 ms turn deadline a refused connect
    // there surfaces as a timeout. The classification is what's pinned here.
    let closed = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = closed.local_addr().unwrap().port();
    drop(closed);
    let refused = ReqwestJsonHttp::new()
        .post_json(
            &format!("http://127.0.0.1:{port}/systemone"),
            KEY,
            &json!({}),
            Duration::from_secs(10),
        )
        .await;
    assert!(
        matches!(refused, Err(HttpError::Unreachable(_))),
        "{refused:?}"
    );
}

#[tokio::test]
async fn a_key_never_travels_over_plain_http_to_another_host() {
    let err = post_to("http://example.invalid/v1/systemone")
        .await
        .unwrap_err();
    assert!(
        matches!(&err, HttpError::Transport(why) if why.contains("refusing")),
        "{err:?}"
    );
}

//! Unit tests for the System One backend: every status the API documents.

use super::{OPENROUTER_BASE, SystemOneBackend};
use crate::domain::contracts::{BackendError, DecisionBackend, HttpError, HttpReply};
use crate::domain::entities::answer::BackendId;
use crate::tests::support::{FakeHttp, Step, answer_body, fail, ok, questions, state, status};
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;

const T: Duration = Duration::from_millis(450);

/// Each test owns its env var name: tests run in parallel in one process.
fn backend(env: &str, http: &Arc<FakeHttp>) -> SystemOneBackend {
    SystemOneBackend::new(
        BackendId::OpenRouter,
        None,
        "typesafe/jev-1.13",
        vec![env.into()],
        http.clone(),
    )
}

fn set(env: &str, value: &str) {
    // SAFETY: each test uses a unique variable name no other code reads.
    unsafe { std::env::set_var(env, value) };
}

#[test]
fn urls_default_per_route_and_take_an_override() {
    let http = Arc::new(FakeHttp::default());
    assert_eq!(
        backend("GK_T_URL", &http).url(),
        format!("{OPENROUTER_BASE}/systemone")
    );
    let typesafe = SystemOneBackend::new(
        BackendId::TypeSafe,
        None,
        "jev-1.13.0",
        vec![],
        http.clone(),
    );
    assert_eq!(typesafe.url(), "https://api.typesafe.ai/v1/systemone");
    let local = SystemOneBackend::new(
        BackendId::TypeSafe,
        Some("http://127.0.0.1:8080/v1/ "),
        "m",
        vec![],
        http,
    );
    assert_eq!(local.url(), "http://127.0.0.1:8080/v1/systemone");
}

#[tokio::test]
async fn no_key_means_no_request() {
    let http = Arc::new(FakeHttp::default());
    let b = backend("GK_T_NOKEY_UNSET", &http);
    assert!(!b.has_key());
    assert_eq!(
        b.evaluate(&state(), &questions(), T).await,
        Err(BackendError::NoKey)
    );
    assert_eq!(http.calls(), 0, "nothing leaves without a key");
}

#[tokio::test]
async fn the_first_set_key_wins_and_is_read_live() {
    let http = Arc::new(FakeHttp::with(vec![ok(answer_body("jev-1.13.0"))]));
    let b = SystemOneBackend::new(
        BackendId::OpenRouter,
        None,
        "typesafe/jev-1.13",
        vec!["GK_T_DEDICATED_UNSET".into(), "GK_T_FALLBACK_KEY".into()],
        http.clone(),
    );
    assert!(!b.has_key());
    set("GK_T_FALLBACK_KEY", "sk-or-v1-fallback");
    let d = b.evaluate(&state(), &questions(), T).await.unwrap();
    let (url, bearer, body) = http.seen.lock().unwrap()[0].clone();
    assert_eq!(url, format!("{OPENROUTER_BASE}/systemone"));
    assert_eq!(bearer, "sk-or-v1-fallback");
    assert_eq!(body["model"], "typesafe/jev-1.13");
    assert_eq!(body["state"], json!({"user_message": "hello there"}));
    assert_eq!(d.model_answered, "jev-1.13.0");
    assert!(
        (d.cost_usd - 0.000_042).abs() < 1e-12,
        "priced from tokens when no usage.cost"
    );
}

async fn outcome(env: &str, step: Step) -> BackendError {
    set(env, "k-123456789012345");
    let http = Arc::new(FakeHttp::with(vec![step]));
    backend(env, &http)
        .evaluate(&state(), &questions(), T)
        .await
        .unwrap_err()
}

#[tokio::test]
async fn an_invalid_key_is_auth() {
    assert_eq!(
        outcome("GK_T_401", status(401, json!({"error": "bad key"}))).await,
        BackendError::Auth
    );
}

#[tokio::test]
async fn rate_limits_and_overload_are_busy_with_the_servers_hint() {
    let step = Step {
        delay: Duration::ZERO,
        reply: Ok(HttpReply {
            status: 429,
            retry_after_secs: Some(7),
            body: vec![],
        }),
    };
    assert_eq!(
        outcome("GK_T_429", step).await,
        BackendError::Busy {
            retry_after_secs: Some(7)
        }
    );
    assert_eq!(
        outcome("GK_T_529", status(529, json!({}))).await,
        BackendError::Busy {
            retry_after_secs: None
        }
    );
}

#[tokio::test]
async fn a_rejected_body_never_reaches_the_error_text() {
    // A validation error may echo the request: the key, and state text the
    // ledger must never hold. Only the status survives.
    let echoed = json!({"error": "invalid request: user said 'my secret plan'",
                        "authorization": "Bearer sk-or-v1-abcdefghijklmnopqrstuvwxyz"});
    let BackendError::Rejected(why) = outcome("GK_T_422", status(422, echoed)).await else {
        panic!("422 must be Rejected");
    };
    assert_eq!(why, "HTTP 422");
}

#[tokio::test]
async fn a_reply_without_usage_still_costs_something() {
    // SAFETY: a variable name only this test uses.
    unsafe { std::env::set_var("GK_T_NOUSAGE", "k-123456789012345") };
    let mut body = answer_body("jev-1.13.0");
    body.as_object_mut().unwrap().remove("usage");
    let http = Arc::new(FakeHttp::with(vec![ok(body)]));
    let d = backend("GK_T_NOUSAGE", &http)
        .evaluate(&state(), &questions(), T)
        .await
        .unwrap();
    assert!(d.input_tokens > 0, "estimated from the request");
    assert!(d.cost_usd > 0.0, "so it draws down the daily cap");
}

#[tokio::test]
async fn down_slow_and_broken_endpoints_map_to_their_errors() {
    let e = outcome("GK_T_DOWN", fail(HttpError::Unreachable("dns".into()))).await;
    assert_eq!(e, BackendError::Unreachable("dns".into()));
    let slow = Step {
        delay: Duration::from_secs(5),
        reply: Ok(HttpReply {
            status: 200,
            retry_after_secs: None,
            body: vec![],
        }),
    };
    assert_eq!(outcome("GK_T_SLOW", slow).await, BackendError::Timeout);
    assert_eq!(
        outcome("GK_T_500", status(500, json!({}))).await,
        BackendError::Server("HTTP 500".into())
    );
    let e = outcome("GK_T_GARBAGE", status(200, json!({"answers": {}}))).await;
    assert!(matches!(e, BackendError::BadResponse(_)), "{e:?}");
}

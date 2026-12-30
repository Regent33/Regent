//! Unit tests for `discord_interactions` (extracted for the file-size rule; same
//! module tree via #[path] — `use super::*` still sees the parent).

use super::*;
use crate::domain::errors::DeaconError;
use crate::infra::http_listener::ChatReply;
use async_trait::async_trait;
use axum::http::Request;
use ed25519_dalek::{Signer, SigningKey};
use regent_gateway::AuthSnapshot;
use tower::ServiceExt;

struct StubChat;
#[async_trait]
impl ChatService for StubChat {
    async fn chat(&self, _s: Option<String>, _m: String) -> Result<ChatReply, DeaconError> {
        Ok(ChatReply {
            session: "s".into(),
            reply: "ok".into(),
        })
    }
}

fn keypair() -> (SigningKey, String) {
    let sk = SigningKey::from_bytes(&[7u8; 32]);
    let pk_hex = hex::encode(sk.verifying_key().to_bytes());
    (sk, pk_hex)
}

#[test]
fn verifies_valid_signature_and_rejects_tampering() {
    let (sk, pk) = keypair();
    let (ts, body) = ("1700000000", br#"{"type":1}"#.as_slice());
    let mut msg = ts.as_bytes().to_vec();
    msg.extend_from_slice(body);
    let sig = hex::encode(sk.sign(&msg).to_bytes());

    assert!(verify(&pk, &sig, ts, body));
    assert!(
        !verify(&pk, &sig, "1700000001", body),
        "timestamp is signed"
    );
    assert!(!verify(&pk, &sig, ts, br#"{"type":2}"#), "body is signed");
    assert!(!verify(&pk, "zz", ts, body), "garbage signature");
}

#[test]
fn parses_ping_and_command() {
    assert!(matches!(parse(br#"{"type":1}"#), Some(Interaction::Ping)));
    let cmd = br#"{"type":2,"application_id":"app1","token":"tok1","channel_id":"C9",
        "data":{"name":"ask","options":[{"name":"q","value":"hello there"}]}}"#;
    match parse(cmd) {
        Some(Interaction::Command(c)) => {
            assert_eq!(c.text, "hello there");
            assert_eq!(c.channel, "C9");
            assert_eq!(c.application_id, "app1");
            assert_eq!(c.token, "tok1");
        }
        _ => panic!("expected a command"),
    }
    // Discord sends a bare `/stop` as the name `stop`.
    let bare = br#"{"type":2,"application_id":"app1","token":"tok1","data":{"name":"stop"}}"#;
    assert!(matches!(parse(bare), Some(Interaction::Command(c)) if c.text == "/stop"));
}

fn app(pk: &str, people: AuthSnapshot) -> Router {
    router(
        pk.to_owned(),
        Arc::new(StubChat),
        Arc::new(AuthPolicy::new(people)),
        Arc::new(RateLimiter::per_minute(0)),
        Arc::new(QueueGate::new(0)),
        Arc::new(Seen::in_memory()),
    )
}

async fn post(app: &Router, sig: String, ts: &str, body: &str) -> (StatusCode, String) {
    let req = Request::post("/discord/interactions")
        .header(SIG_HEADER, sig)
        .header(TS_HEADER, ts)
        .body(axum::body::Body::from(body.to_owned()))
        .unwrap();
    let answer = app.clone().oneshot(req).await.unwrap();
    let status = answer.status();
    let body = axum::body::to_bytes(answer.into_body(), usize::MAX).await;
    (status, String::from_utf8(body.unwrap().to_vec()).unwrap())
}

fn sign(sk: &SigningKey, ts: &str, body: &str) -> String {
    hex::encode(sk.sign(format!("{ts}{body}").as_bytes()).to_bytes())
}

fn now() -> String {
    chrono::Utc::now().timestamp().to_string()
}

async fn post_signed(sk: &SigningKey, pk: &str, body: &str, tamper: bool, ts: &str) -> StatusCode {
    let sig = match tamper {
        true => "00".to_owned(),
        false => sign(sk, ts, body),
    };
    post(&app(pk, AuthSnapshot::default()), sig, ts, body)
        .await
        .0
}

/// The answer to a command goes to whoever sent the request, and `/pair` says a
/// code: somebody who recorded one must not get it.
#[tokio::test]
async fn a_recorded_command_works_once_and_a_group_gets_no_operator_code() {
    let (sk, pk) = keypair();
    let owner = AuthSnapshot {
        allowlist: ["discord:U1".to_owned()].into(),
        ..AuthSnapshot::default()
    };
    let app = app(&pk, owner);
    let pair = |id: &str, whose: &str| {
        format!(
            r#"{{"type":2,"id":"{id}","application_id":"a","token":"t","channel_id":"C",{whose},
            "data":{{"name":"ask","options":[{{"name":"q","value":"/pair operator"}}]}}}}"#
        )
    };
    let alone = r#""user":{"id":"U1"}"#;
    let (recorded, ts) = (pair("1", alone), now());
    let sig = sign(&sk, &ts, &recorded);
    let (status, answer) = post(&app, sig.clone(), &ts, &recorded).await;
    assert_eq!(status, StatusCode::OK);
    assert!(answer.contains("PAIR-"), "{answer}");
    let (status, answer) = post(&app, sig, &ts, &recorded).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{answer}");

    let on_a_server = r#""guild_id":"G","member":{"user":{"id":"U1"}}"#;
    let several = r#""context":2,"user":{"id":"U1"}"#;
    for (id, whose, code) in [
        ("2", on_a_server, false),
        ("3", several, false),
        ("4", alone, true),
    ] {
        let body = pair(id, whose);
        let (_, answer) = post(&app, sign(&sk, &ts, &body), &ts, &body).await;
        assert_eq!(answer.contains("PAIR-"), code, "{answer}");
    }
}

#[tokio::test]
async fn ping_with_valid_signature_returns_ok() {
    let (sk, pk) = keypair();
    assert_eq!(
        post_signed(&sk, &pk, r#"{"type":1}"#, false, &now()).await,
        StatusCode::OK
    );
}

#[tokio::test]
async fn an_old_request_sent_again_is_refused() {
    let (sk, pk) = keypair();
    assert_eq!(
        post_signed(&sk, &pk, r#"{"type":1}"#, false, "1700000000").await,
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn bad_signature_is_unauthorized() {
    let (sk, pk) = keypair();
    assert_eq!(
        post_signed(&sk, &pk, r#"{"type":1}"#, true, &now()).await,
        StatusCode::UNAUTHORIZED
    );
}

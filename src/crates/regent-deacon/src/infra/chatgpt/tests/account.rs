//! A sign-in from the first page to the last token, with a made-up OpenAI and
//! a browser that is a request. Nothing here leaves this computer.

use super::saved::Saved;
use super::*;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD as BASE64;
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use rsa::pkcs1::EncodeRsaPrivateKey;
use rsa::traits::PublicKeyParts;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::LazyLock;

#[path = "sign_out.rs"]
mod sign_out;

type Fields = HashMap<String, String>;

static KEY: LazyLock<rsa::RsaPrivateKey> =
    LazyLock::new(|| rsa::RsaPrivateKey::new(&mut rand_core::OsRng, 2048).unwrap());

/// What the made-up OpenAI does, and what it was asked.
#[derive(Clone)]
struct OpenAi {
    /// The nonce it signs; the one it was given when empty.
    nonce: String,
    scope: String,
    /// How long it thinks about a token.
    slow: std::time::Duration,
    /// It turns every token down with this.
    no: Option<(u16, Value)>,
    page: Arc<Mutex<Fields>>,
    asked: Arc<Mutex<Vec<(String, Fields)>>>,
}

impl Default for OpenAi {
    fn default() -> Self {
        Self {
            nonce: String::new(),
            scope: "openid chatgpt.tokens.use.direct".into(),
            slow: std::time::Duration::ZERO,
            no: None,
            page: Arc::default(),
            asked: Arc::default(),
        }
    }
}

/// The fields of a form, or of an address.
fn fields(query: &str) -> Fields {
    let url = reqwest::Url::parse(&format!("http://x/?{query}")).unwrap();
    url.query_pairs().into_owned().collect()
}

async fn token(State(ai): State<OpenAi>, form: String) -> (StatusCode, Json<Value>) {
    let form = fields(&form);
    ai.asked
        .lock()
        .unwrap()
        .push(("token".into(), form.clone()));
    tokio::time::sleep(ai.slow).await;
    if let Some((status, body)) = ai.no {
        return (StatusCode::from_u16(status).unwrap(), Json(body));
    }
    let page = ai.page.lock().unwrap().clone();
    let bought = ai.asked.lock().unwrap().len();
    if form["grant_type"] == "refresh_token" && form["refresh_token"] != "refresh-1" {
        let over = json!({"error": "refresh_token_reused"});
        return (StatusCode::BAD_REQUEST, Json(over));
    }
    if form["grant_type"] == "authorization_code" {
        // The proof fits the page that was opened.
        let proof = BASE64.encode(Sha256::digest(&form["code_verifier"]));
        assert_eq!(proof, page["code_challenge"]);
        assert_eq!(form["redirect_uri"], page["redirect_uri"]);
        assert_eq!(form["code"], "the-code");
    }
    let nonce = Some(ai.nonce.clone()).filter(|nonce| !nonce.is_empty());
    let claims = json!({"iss": "https://auth.openai.com", "aud": form["client_id"],
        "exp": now() + 600, "email": "me@example.com",
        "nonce": nonce.or_else(|| page.get("nonce").cloned())});
    let mut header = Header::new(Algorithm::RS256);
    header.kid = Some("k1".into());
    let pem = KEY.to_pkcs1_pem(rsa::pkcs1::LineEnding::LF).unwrap();
    let key = EncodingKey::from_rsa_pem(pem.as_bytes()).unwrap();
    let body = json!({"access_token": format!("access-{bought}"), "token_type": "Bearer",
        "refresh_token": format!("refresh-{bought}"), "expires_in": 3600, "scope": ai.scope,
        "id_token": encode(&header, &claims, &key).unwrap()});
    (StatusCode::OK, Json(body))
}

async fn keys() -> Json<Value> {
    let part = |n: &rsa::BigUint| BASE64.encode(n.to_bytes_be());
    Json(
        json!({"keys": [{"kty": "RSA", "alg": "RS256", "use": "sig", "kid": "k1",
        "n": part(KEY.n()), "e": part(KEY.e())}]}),
    )
}

async fn models(headers: HeaderMap) -> Json<Value> {
    assert!(
        headers["authorization"]
            .to_str()
            .unwrap()
            .starts_with("Bearer access-")
    );
    Json(
        json!({"models": [{"slug": "gpt-6-luna", "visibility": "list"},
        {"slug": "gpt-old", "visibility": "hide"}, {"slug": "gpt-6-sol", "visibility": "list"}]}),
    )
}

async fn revoke(State(ai): State<OpenAi>, form: String) {
    let form = fields(&form);
    ai.asked.lock().unwrap().push(("revoke".into(), form));
}

fn in_memory(saved: Saved) -> Keep {
    Keep::Memory(Arc::new(tokio::sync::Mutex::new(saved)), Arc::default())
}

async fn account_at(ai: OpenAi, saved: Saved) -> Arc<Account> {
    let app = Router::new()
        .route("/api/accounts/oauth/token", post(token))
        .route("/api/accounts/oauth/revoke", post(revoke))
        .route("/.well-known/jwks.json", get(keys))
        .route("/v1/models", get(models))
        .with_state(ai);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await });
    Account::new(Wire::new(&url, &url), in_memory(saved))
}

/// Opens the page and comes back from it with `answer`. The page's fields.
async fn visit(account: &Arc<Account>, ai: &OpenAi, answer: &str) -> Fields {
    visit_as(false, account, ai, answer).await
}

async fn visit_as(another: bool, account: &Arc<Account>, ai: &OpenAi, answer: &str) -> Fields {
    let url = account.sign_in(another, async { Ok(()) }).await.unwrap();
    assert!(account.status().await.unwrap().waiting);
    let page = fields(url.split_once('?').unwrap().1);
    *ai.page.lock().unwrap() = page.clone();
    let back = format!("{}?state={}&{answer}", page["redirect_uri"], page["state"]);
    reqwest::get(back).await.unwrap();
    for _ in 0..200 {
        if !account.status().await.unwrap().waiting {
            return page;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    panic!("it never ended");
}

#[tokio::test]
async fn signing_in_twice_introduces_regent_once() {
    let ai = OpenAi::default();
    let account = account_at(ai.clone(), Saved::default()).await;
    assert!(!account.status().await.unwrap().signed_in);
    assert!(
        account
            .token(None)
            .await
            .unwrap_err()
            .to_string()
            .contains("signed out")
    );

    let first = visit(&account, &ai, "code=the-code&client_id=oaiapp_1").await;
    assert_eq!(first["client_id"], "dynamic_agent_client");
    assert_eq!(first["agent_name_hint"], "Regent");
    assert!(first["redirect_uri"].starts_with("http://127.0.0.1:"));
    let status = account.status().await.unwrap();
    assert!(status.signed_in && status.error.is_none(), "{status:?}");
    assert_eq!(status.who.as_deref(), Some("me@example.com"));
    assert_eq!(account.token(None).await.unwrap(), "access-1");
    assert_eq!(account.models().await.unwrap(), ["gpt-6-luna", "gpt-6-sol"]);

    assert!(account.sign_out().await.unwrap());
    let status = account.status().await.unwrap();
    assert!(!status.signed_in && status.who.is_none());
    assert!(account.token(None).await.is_err());
    let asked = ai.asked.lock().unwrap().last().unwrap().clone();
    assert_eq!(asked.0, "revoke");
    assert_eq!(asked.1["token"], "refresh-1");
    assert!(!account.sign_out().await.unwrap(), "already out");

    let second = visit(&account, &ai, "code=the-code").await;
    assert_eq!(second["client_id"], "oaiapp_1");
    assert_eq!(second["ext_agent_host_id"], first["ext_agent_host_id"]);
    assert!(!second.contains_key("agent_name_hint"));
    for fresh in ["state", "nonce", "code_challenge"] {
        assert_ne!(second[fresh], first[fresh], "{fresh}");
    }
    assert!(account.status().await.unwrap().signed_in);

    // Another account: OpenAI's name for Regent belonged to the first one.
    let other = visit_as(true, &account, &ai, "code=the-code&client_id=oaiapp_2").await;
    assert_eq!(other["client_id"], "dynamic_agent_client");
    let saved = account.keep.open().await.unwrap().saved;
    assert_eq!(saved.client_id.as_deref(), Some("oaiapp_2"));
}

#[tokio::test]
async fn a_sign_in_that_is_not_right_saves_nothing() {
    let from_elsewhere = OpenAi {
        nonce: "another attempt's".into(),
        ..OpenAi::default()
    };
    let without_the_plan = OpenAi {
        scope: "openid email".into(),
        ..OpenAi::default()
    };
    let fine = OpenAi::default;
    let known = Saved {
        client_id: Some("oaiapp_1".into()),
        ..Saved::default()
    };
    let yes = "code=the-code&client_id=oaiapp_1";
    for (ai, saved, answer, why) in [
        (
            from_elsewhere,
            Saved::default(),
            yes,
            "didn't come from OpenAI",
        ),
        (
            without_the_plan,
            Saved::default(),
            yes,
            "wasn't allowed to use your plan",
        ),
        (
            fine(),
            Saved::default(),
            "error=access_denied",
            "didn't let Regent",
        ),
        (fine(), Saved::default(), "code=the-code", "didn't work"),
        (
            fine(),
            known,
            "code=the-code&client_id=oaiapp_2",
            "didn't work",
        ),
    ] {
        let account = account_at(ai.clone(), saved).await;
        visit(&account, &ai, answer).await;
        let status = account.status().await.unwrap();
        assert!(!status.signed_in, "{answer}");
        assert!(status.error.unwrap().contains(why), "{answer}");
    }
}

fn signed_in(until: u64) -> Saved {
    Saved {
        client_id: Some("oaiapp_1".into()),
        grant: Some(Grant {
            access: "access-0".into(),
            refresh: "refresh-1".into(),
            until,
        }),
        ..Saved::default()
    }
}

#[tokio::test]
async fn an_old_token_is_traded_once_however_many_ask() {
    let ai = OpenAi::default();
    let account = account_at(ai.clone(), signed_in(now() + 30)).await;
    let ask = || async { account.token(None).await.unwrap() };
    let got = tokio::join!(ask(), ask(), ask());
    let new = "access-1".to_owned();
    assert_eq!(got, (new.clone(), new.clone(), new));
    assert_eq!(ai.asked.lock().unwrap().len(), 1);
    // The one that bought it is spent; asking for a newer one ends it.
    assert!(account.token(Some("another")).await.is_ok());
    ai.asked.lock().unwrap().push(Default::default());
    account.keep.open().await.unwrap();
    let mut open = account.keep.open().await.unwrap();
    open.saved.grant.as_mut().unwrap().refresh = "spent".into();
    open.save().unwrap();
    drop(open);
    let over = account.token(Some("access-1")).await.unwrap_err();
    assert!(over.to_string().contains("Sign in again"), "{over}");
    assert!(!account.status().await.unwrap().signed_in);
}

/// Stopping a request while it fetched a new token lost it, and the next one
/// was told that they are signed out.
#[tokio::test]
async fn a_request_that_is_dropped_loses_no_token() {
    let ai = OpenAi {
        slow: Duration::from_millis(150),
        ..OpenAi::default()
    };
    let account = account_at(ai.clone(), signed_in(now() + 30)).await;
    let dropped = tokio::time::timeout(Duration::from_millis(40), account.token(None)).await;
    assert!(dropped.is_err(), "it was still on its way");
    assert_eq!(account.token(None).await.unwrap(), "access-1");
    assert_eq!(ai.asked.lock().unwrap().len(), 1, "asked for once");
    let saved = account.keep.open().await.unwrap().saved.grant.unwrap();
    assert_eq!(saved.access, "access-1");
}

#[tokio::test]
async fn only_openais_own_words_end_a_sign_in() {
    let object = json!({"error": {"code": "refresh_token_expired"}});
    for (status, body, over) in [
        (400, json!({"error": "invalid_grant"}), true),
        (401, object, true),
        (403, json!({}), false), // a company's proxy
        (400, json!({"error": "invalid_client"}), false),
        (503, json!({"error": "server_error"}), false),
    ] {
        let ai = OpenAi {
            no: Some((status, body)),
            ..OpenAi::default()
        };
        let account = account_at(ai, signed_in(now() + 30)).await;
        assert!(account.token(None).await.is_err());
        let still = account.status().await.unwrap().signed_in;
        assert_eq!(still, !over, "{status}");
    }
}

#[tokio::test]
async fn a_token_that_another_program_renewed_is_used() {
    let ai = OpenAi::default();
    let account = account_at(ai.clone(), signed_in(now() + 600)).await;
    assert_eq!(account.token(None).await.unwrap(), "access-0");
    let mut open = account.keep.open().await.unwrap();
    open.saved.grant.as_mut().unwrap().access = "from the other one".into();
    open.save().unwrap();
    drop(open);
    let renewed = account.token(Some("access-0")).await.unwrap();
    assert_eq!(renewed, "from the other one");
    assert!(ai.asked.lock().unwrap().is_empty());
}

#[tokio::test]
#[ignore = "uses this computer's key store, with a made-up sign-in it deletes"]
async fn the_key_store_keeps_it() {
    let home = tempfile::tempdir().unwrap();
    let keep = Keep::System(home.path().to_owned());
    let mut open = keep.open().await.unwrap();
    assert!(open.saved.grant.is_none());
    open.saved = signed_in(7);
    open.saved.grant.as_mut().unwrap().access = "a".repeat(6000);
    open.save().unwrap();
    drop(open);
    let again = keep.open().await.unwrap();
    assert_eq!(again.saved.grant.as_ref().unwrap().access.len(), 6000);
    drop(again);
    let before = keep.changed();
    let mut again = keep.open().await.unwrap();
    again.save().unwrap();
    assert_eq!(keep.changed(), before, "renewed, not signed in again");
    again.begin_again().unwrap();
    assert_ne!(keep.changed(), before);
    again.forget();
    drop(again);
    assert!(keep.open().await.unwrap().saved.grant.is_none());
}

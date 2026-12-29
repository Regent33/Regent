//! The local route: where it asks, what it needs, and what a fault becomes.

use super::{LOCAL_BASE, LocalBackend};
use crate::domain::contracts::{BackendError, DecisionBackend, HttpError};
use crate::domain::entities::answer::{Answer, BackendId};
use crate::tests::support::{FakeHttp, Step, fail, ok, questions, state, status};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;

const T: Duration = Duration::from_millis(450);

fn said(answers: Value) -> Value {
    json!({"model": "qwen3:1.7b", "choices": [{"message": {"content": answers.to_string()}}],
           "usage": {"prompt_tokens": 312, "completion_tokens": 40}})
}

fn good() -> Value {
    said(json!({"greeting": "yes", "tier": "quick", "tier__how_sure": "likely"}))
}

#[tokio::test]
async fn it_asks_the_server_on_this_computer_without_a_key_or_a_price() {
    let http = Arc::new(FakeHttp::with(vec![ok(good())]));
    let b = LocalBackend::new(None, " qwen3:1.7b ", http.clone());
    let d = b.evaluate(&state(), &questions(), T).await.unwrap();
    let (url, bearer, body) = http.seen.lock().unwrap()[0].clone();
    assert_eq!(url, format!("{LOCAL_BASE}/chat/completions"));
    assert_eq!(bearer, "", "no key goes along");
    assert_eq!(body["model"], "qwen3:1.7b");
    assert_eq!((d.backend, d.cost_usd), (BackendId::Local, 0.0));
    assert_eq!(d.input_tokens, 312);
    assert_eq!(d.answers["greeting"], Answer::Noul { noul: 0.95 });
}

#[test]
fn another_server_is_a_base_url_away() {
    let http = Arc::new(FakeHttp::default());
    let b = LocalBackend::new(Some("http://127.0.0.1:1234/v1/ "), "m", http);
    assert_eq!(b.url(), "http://127.0.0.1:1234/v1/chat/completions");
}

#[tokio::test]
async fn without_a_model_nothing_is_asked() {
    let http = Arc::new(FakeHttp::default());
    let b = LocalBackend::new(None, "  ", http.clone());
    assert!(!b.has_key());
    let asked = b.evaluate(&state(), &questions(), T).await;
    assert_eq!(asked, Err(BackendError::NoKey));
    assert_eq!(http.calls(), 0);
}

#[tokio::test]
async fn faults_say_what_is_wrong() {
    let ask = |step: Step| async {
        let http = Arc::new(FakeHttp::with(vec![step]));
        let b = LocalBackend::new(None, "m", http);
        b.evaluate(&state(), &questions(), T).await.unwrap_err()
    };
    // Ollama answers 404 for a model that was never pulled.
    let missing = ask(status(404, json!({"error": "model 'm' not found"}))).await;
    assert!(matches!(missing, BackendError::Rejected(why) if why.contains("not on this computer")));
    let stopped = ask(fail(HttpError::Unreachable("refused".into()))).await;
    assert_eq!(stopped, BackendError::Unreachable("refused".into()));
    let odd = ask(ok(said(json!({"greeting": "yes"})))).await;
    assert!(matches!(odd, BackendError::BadResponse(_)));
}

use super::*;
use regent_kernel::ChatMessage;

// OpenRouter's own answers, 2026-12-26.
const KEY: &str = r#"{"error":{"message":"This request requires more credits, or fewer max_tokens. You requested up to 65536 tokens, but can only afford 65278. To increase, visit … and adjust the key's monthly limit","code":402,"metadata":{"limit_source":"openrouter_key_limit","scope":"key_limit"}}}"#;
const EMPTY: &str = r#"{"error":{"message":"This request requires more credits, or fewer max_tokens. You requested up to 131072 tokens, but can only afford 11. To increase, visit … and add more credits","code":402,"metadata":{"limit_source":"openrouter_credits"}}}"#;
const BUSY: &str = r#"{"error":{"message":"This request would exceed your available credits given your current in-flight requests.","code":402,"metadata":{"reason":"in_flight_budget_exhausted"}}}"#;

fn request() -> ChatRequest {
    ChatRequest::new("system", vec![ChatMessage::user("hi")])
}

fn refused(body: &str) -> Result<(), ProviderError> {
    Err(ProviderError::Api {
        status: 402,
        body: body.into(),
    })
}

#[test]
fn the_three_refusals_are_told_apart() {
    assert_eq!(Credit::of(KEY), Credit::KeyLimit);
    assert_eq!(
        Credit::of("Key limit exceeded (weekly limit)."),
        Credit::KeyLimit
    );
    assert_eq!(Credit::of(BUSY), Credit::Busy);
    assert_eq!(Credit::of(EMPTY), Credit::Empty);
    assert_eq!(Credit::of("Insufficient balance"), Credit::Empty);
    // A key that may not use a model is not a key without money.
    let barred = "Your API key's project has no access to this model";
    let refusal = crate::infra::http::refused(403, None, barred);
    assert!(matches!(refusal, ProviderError::Auth { status: 403 }));
}

#[test]
fn a_refused_request_asks_again_for_what_can_be_paid() {
    let again = |body| again(&request(), &refused(body)).map(|r| r.max_tokens.unwrap());
    assert_eq!(again(KEY), Some(58_750));
    assert_eq!(again(BUSY), Some(4_000));
    assert_eq!(again(EMPTY), None, "11 tokens are no answer");
    assert_eq!(again("Insufficient balance"), None);
    // One that already asked for less gains nothing from asking for more.
    let mut small = request();
    small.max_tokens = Some(512);
    assert!(super::again(&small, &refused(BUSY)).is_none());
}

#[test]
fn only_a_host_that_sets_the_price_aside_gets_a_limit() {
    let limit = |base: &str, effort| {
        let mut body = json!({});
        room(
            base,
            &ChatRequest {
                effort,
                ..request()
            },
            &mut body,
        );
        body["max_tokens"].as_u64()
    };
    let openrouter = "https://openrouter.ai/api";
    assert_eq!(limit(openrouter, Effort::Default), Some(32_000));
    assert_eq!(
        limit(openrouter, Effort::Max),
        None,
        "it thinks in there too"
    );
    assert_eq!(limit("https://api.openai.com", Effort::Default), None);
}

/// Where nobody takes an answer that long, OpenRouter says there is nobody.
#[test]
fn a_limit_of_ours_that_a_model_cannot_take_is_lowered() {
    let refused = |status, body: &str| {
        Err::<(), _>(ProviderError::Api {
            status,
            body: body.into(),
        })
    };
    let words = "No endpoints found that support max_tokens 32000";
    let lower = again(&request(), &refused(404, words)).unwrap();
    assert_eq!(lower.max_tokens, Some(4_000));
    assert!(again(&lower, &refused(404, words)).is_none(), "once");
    assert!(again(&request(), &refused(404, "no such model")).is_none());
}

/// A host with little money left: refuses until it is asked for no more than
/// it can pay for. What it was asked for each time.
async fn poor(refusal: &'static str) -> (String, std::sync::Arc<std::sync::Mutex<Vec<u64>>>) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let asked = std::sync::Arc::<std::sync::Mutex<Vec<u64>>>::default();
    let seen = std::sync::Arc::clone(&asked);
    tokio::spawn(async move {
        while let Ok((mut io, _)) = listener.accept().await {
            let (mut text, mut buffer) = (String::new(), [0; 4096]);
            let body = loop {
                let n = io.read(&mut buffer).await.unwrap();
                text.push_str(&String::from_utf8_lossy(&buffer[..n]));
                let body = text.split_once("\r\n\r\n").map(|(_, body)| body);
                if let Some(body) = body.and_then(|b| serde_json::from_str::<Value>(b).ok()) {
                    break body;
                }
            };
            let limit = body["max_tokens"].as_u64().unwrap_or(65_536);
            seen.lock().unwrap().push(limit);
            let (status, reply) = match limit <= 65_278 {
                true => (
                    "200 OK",
                    r#"{"choices":[{"message":{"content":"hello"},"finish_reason":"stop"}]}"#,
                ),
                false => ("402 Payment Required", refusal),
            };
            let head = format!(
                "HTTP/1.1 {status}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                reply.len()
            );
            io.write_all(format!("{head}{reply}").as_bytes())
                .await
                .unwrap();
        }
    });
    (url, asked)
}

#[tokio::test]
async fn a_key_with_money_left_answers_after_all() {
    use crate::{ChatProvider, OpenAiCompatChat, OpenAiCompatChatConfig};
    for (refusal, then) in [(KEY, Some(58_750)), (BUSY, Some(4_000)), (EMPTY, None)] {
        let (url, asked) = poor(refusal).await;
        let model = OpenAiCompatChat::new(OpenAiCompatChatConfig::new(url, "k", "m"));
        let answer = model.complete(&request()).await;
        let asked = asked.lock().unwrap().clone();
        match then {
            Some(smaller) => {
                assert_eq!(answer.unwrap().message.content.as_deref(), Some("hello"));
                assert_eq!(asked, [65_536, smaller]);
            }
            None => {
                assert!(answer.is_err());
                assert_eq!(asked, [65_536], "asking an empty account again is no use");
            }
        }
    }
}

/// Said as an agent's turn says it: the kind of the error is words by then.
#[test]
fn only_what_passes_by_itself_is_worth_waiting_for() {
    let after = |error: ProviderError| ask_again_in(&error.to_string()).map(|wait| wait.as_secs());
    let refused = |status, body: &str| ProviderError::Api {
        status,
        body: body.into(),
    };
    let plan = r#"{"error":{"code":"subscription_sharing_usage_limit"}}"#;
    assert_eq!(after(refused(402, plan)), Some(1_800));
    assert_eq!(after(ProviderError::Network("reset".into())), Some(120));
    assert_eq!(after(refused(503, "busy")), Some(120));
    let limited = ProviderError::RateLimited {
        retry_after_ms: None,
    };
    assert_eq!(after(limited), Some(120));
    // Money, a wrong key and a broken request stay what they are.
    assert_eq!(after(refused(402, "no credit")), None);
    assert_eq!(after(ProviderError::Auth { status: 401 }), None);
    assert_eq!(after(refused(400, "bad request")), None);
}

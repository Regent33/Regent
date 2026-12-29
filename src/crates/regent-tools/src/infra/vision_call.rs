//! The vision request itself: one question about one picture, to one model.
//! Split from `vision_analyze.rs` (file-size rule).

use super::vision_plan::{self, Look, PLAN};
use super::vision_route::{nonempty_env, other_key, refused, tail};
use super::vision_timing::Timed;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

const VISION_TIMEOUT_SECS: u64 = 120;

/// Models that can't answer without thinking (they said so once).
fn thinkers<T>(ask: impl FnOnce(&mut BTreeSet<String>) -> T) -> T {
    static MUST_THINK: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
    ask(&mut MUST_THINK.lock().unwrap_or_else(PoisonError::into_inner))
}

/// One route's answer, on its other key too when the first is refused. Without
/// `think` the model is asked to answer at once: GPT-6 Luna read a screen in
/// 2.1 s then (3.7 at most), and in 3.9 s (6.6) when it thought first, which
/// it did every other time (94 real reads, 2026-12-26).
pub(super) async fn ask_route(
    base: &str,
    model: &str,
    key: &str,
    question: &str,
    data_url: &str,
    think: bool,
) -> Result<String, String> {
    let think = think || thinkers(|must| must.contains(model));
    let mut asked = call_vision(base, model, key, question, data_url, think).await;
    if !think && asked.as_ref().is_err_and(|e| e.starts_with("HTTP 400")) {
        thinkers(|must| must.insert(model.to_owned()));
        asked = call_vision(base, model, key, question, data_url, true).await;
    }
    let error = match asked {
        Ok(answer) => return Ok(answer),
        Err(error) => error,
    };
    if base == PLAN {
        return Err(format!("vision_analyze failed: {error}"));
    }
    // The vision key refused (out of credit, bad, limited): once more on the
    // provider's own key, as the call's voice switches keys.
    if refused(&error)
        && let Some(other) = other_key(base, key, nonempty_env)
    {
        tracing::warn!(key = %tail(key), "vision key refused; reading on the provider's key");
        return call_vision(base, model, &other, question, data_url, think)
            .await
            .map_err(|e| {
                format!(
                    "vision_analyze failed on both keys (…{}, …{}): {e}",
                    tail(key),
                    tail(&other)
                )
            });
    }
    Err(format!(
        "vision_analyze failed (vision key …{}): {error}",
        tail(key)
    ))
}

/// Set by the deacon from `model.fast`.
const FAST_ENV: &str = "REGENT_VISION_FAST";

/// The request. A thinking model (GLM 5.3 Flash) spent all 2,000 tokens
/// thinking about a screenshot and answered nothing, 9-12 s for an empty
/// reply, so the screen read failed and the model read it again (measured
/// 2026-10-19). Low effort answers in ~3 s with the same accuracy; OpenRouter
/// takes it for every model, other providers may refuse an unknown field.
/// The larger cap keeps any thinking model from starving the answer.
pub(super) fn vision_body(
    base: &str,
    model: &str,
    question: &str,
    data_url: &str,
    think: bool,
) -> Value {
    let mut body = json!({
        "model": model,
        "max_tokens": 4000,
        "temperature": 0.1,
        "messages": [{
            "role": "user",
            "content": [
                {"type": "text", "text": question},
                {"type": "image_url", "image_url": {"url": data_url}}
            ]
        }]
    });
    if base.contains("openrouter.ai") {
        body["reasoning"] = json!({"effort": if think { "low" } else { "none" }});
        // The fastest host, not the cheapest: the screen read sits in front of
        // a Ctrl + Alt answer (see regent-providers' `payload_for`).
        body["provider"] = json!({"sort": "latency"});
    } else if base.trim_end_matches('/') == "https://integrate.api.nvidia.com/v1"
        && model == "z-ai/glm-5.3-flash"
    {
        // NVIDIA GLM-5.3-Flash defaults to maximum effort even for short screen reads.
        body["reasoning_effort"] = json!("low");
    }
    body
}

/// One OpenAI-compatible vision completion: a user message with a text part and
/// an `image_url` part (the base64 data URL). Returns the assistant text.
pub(super) async fn call_vision(
    base: &str,
    model: &str,
    key: &str,
    question: &str,
    data_url: &str,
    think: bool,
) -> Result<String, String> {
    let mut timed = Timed::new(model, data_url);
    let answer = if base == PLAN {
        let (model, question) = (model.to_owned(), question.to_owned());
        let data_url = data_url.to_owned();
        let look = Look {
            model,
            question,
            data_url,
            think,
        };
        vision_plan::look(look).await
    } else {
        let body = vision_body(base, model, question, data_url, think);
        request(base, key, body, &mut timed).await
    };
    timed.ended(&answer);
    answer
}

async fn request(
    base: &str,
    key: &str,
    mut body: Value,
    timed: &mut Timed<'_>,
) -> Result<String, String> {
    let url = format!("{}/chat/completions", base.trim_end_matches('/'));
    // Fast mode (`model.fast`) counts for a look at the screen too. OpenRouter
    // uses the model's normal hosts when it has no fast one.
    if base.contains("openrouter.ai") && std::env::var(FAST_ENV).as_deref() == Ok("1") {
        body["service_tier"] = json!("fast");
    }
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(VISION_TIMEOUT_SECS))
        .build()
        .map_err(|e| e.to_string())?;
    let request = client.post(&url);
    // No key: a keyless (local) provider on a route of its own.
    let request = if key.is_empty() {
        request
    } else {
        request.bearer_auth(key)
    };
    let resp = request
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("request failed: {}", super::net::with_causes(&e)))?;
    timed.first();
    let status = resp.status();
    let v: Value = resp
        .json()
        .await
        .map_err(|e| format!("bad response: {e}"))?;
    if !status.is_success() {
        let msg = v["error"]["message"].as_str().unwrap_or("unknown error");
        return Err(format!("HTTP {}: {msg}", status.as_u16()));
    }
    timed.used(&v["usage"]);
    let content = v["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("")
        .trim()
        .to_owned();
    if content.is_empty() {
        return Err("model returned empty content".into());
    }
    Ok(content)
}

#[cfg(test)]
#[path = "tests/vision_call.rs"]
mod tests;

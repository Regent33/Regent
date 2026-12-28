//! SSE streaming for the OpenAI-compatible chat endpoint. Same wire shapes as
//! `adapters.rs`, delivered incrementally: `delta.content` fragments reach the
//! sink as they arrive, tool-call fragments accumulate by index, and the final
//! `ChatResponse` matches what `parse_response` would produce non-streaming.

mod accumulator;

use crate::domain::contracts::DeltaSink;
use crate::domain::entities::{ChatRequest, ChatResponse};
use crate::domain::errors::ProviderError;
use crate::infra::http::{network_error, refused};
use crate::infra::openai_compat::{OpenAiCompatChatConfig, payload_for};
use crate::infra::sse::Events;
use accumulator::{StreamAccumulator, thought};
use futures::StreamExt;
use serde_json::Value;
use std::sync::atomic::{AtomicBool, Ordering};

/// One streaming attempt: open the SSE stream, feed each `data:` line to the
/// accumulator, forward content fragments to `on_delta`. No retry — a partial
/// stream can't be replayed without double-emitting deltas. `begun` is set at
/// the first sign of an answer.
pub(super) async fn stream_once(
    client: &reqwest::Client,
    config: &OpenAiCompatChatConfig,
    request: &ChatRequest,
    on_delta: DeltaSink<'_>,
    begun: &AtomicBool,
) -> Result<ChatResponse, ProviderError> {
    let url = format!(
        "{}{}",
        config.base_url.trim_end_matches('/'),
        config.api_path
    );
    let mut payload = payload_for(config, request);
    payload["stream"] = Value::Bool(true);
    payload["stream_options"] = serde_json::json!({"include_usage": true});
    let response = crate::infra::http::bearer(client.post(&url), &config.api_key)
        .timeout(config.timeout)
        .json(&payload)
        .send()
        .await
        .map_err(|e| network_error(&e))?;
    let status = response.status().as_u16();
    if !(200..=299).contains(&status) {
        let retry_after_ms = crate::infra::http::retry_after_ms(response.headers());
        let body = response.text().await.unwrap_or_default();
        return Err(refused(status, retry_after_ms, &body));
    }

    let mut stream = response.bytes_stream();
    let mut events = Events::default();
    let mut acc = StreamAccumulator::default();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| network_error(&e))?;
        for event in events.push(&chunk) {
            if begins(&event) {
                begun.store(true, Ordering::Relaxed);
            }
            if let Some(sink) = &request.on_call {
                sink.event(&event);
            }
            if let Some(sink) = &request.on_thinking {
                sink.send(thought(&event));
            }
            if let Some(fragment) = acc.push(&event) {
                on_delta(&fragment);
            }
        }
    }
    Ok(acc.finish())
}

/// Words, thinking or a tool call. A host's first events often hold only the
/// role, or nothing yet.
fn begins(event: &Value) -> bool {
    let delta = event.pointer("/choices/0/delta").and_then(Value::as_object);
    let empty = |v: &Value| v.is_null() || v == "" || v.as_array().is_some_and(Vec::is_empty);
    delta.is_some_and(|delta| delta.iter().any(|(key, v)| key != "role" && !empty(v)))
}

#[cfg(test)]
#[path = "openai_stream_tests.rs"]
mod tests;

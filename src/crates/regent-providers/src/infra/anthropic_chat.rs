//! Native Anthropic Messages API (`POST /v1/messages`) with `x-api-key` auth,
//! content-block tool calling, prompt-cache breakpoints, and SSE streaming.
//! Rust has no official Anthropic SDK, so this is a raw HTTP adapter (per the
//! claude-api guidance) sharing `or-core` retry/backoff. Wire translation lives
//! in the `anthropic` module.

use crate::domain::contracts::{ChatProvider, DeltaSink};
use crate::domain::entities::{ChatRequest, ChatResponse};
use crate::domain::errors::ProviderError;
use crate::domain::thinking::WithoutThinking;
use crate::fast::{self, FastMode};
use crate::infra::anthropic;
use crate::infra::http::{run_with_retry, truncate};
use crate::infra::sse::Events;
use crate::infra::window_discovery;
use async_trait::async_trait;
use futures::StreamExt;
use or_core::RetryPolicy;
use reqwest::Client;
use std::fmt;
use std::time::Duration;

pub struct AnthropicChat {
    config: AnthropicChatConfig,
    client: Client,
    retry: RetryPolicy,
}

#[derive(Clone)]
pub struct AnthropicChatConfig {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    pub anthropic_version: String,
    pub timeout: Duration,
}

impl AnthropicChatConfig {
    #[must_use]
    pub fn new(
        base_url: impl Into<String>,
        api_key: impl Into<String>,
        model: impl Into<String>,
    ) -> Self {
        let base = base_url.into();
        Self {
            base_url: if base.is_empty() {
                "https://api.anthropic.com".to_owned()
            } else {
                base
            },
            api_key: api_key.into(),
            model: model.into(),
            anthropic_version: "2023-06-01".to_owned(),
            timeout: crate::infra::http::REQUEST_TIMEOUT,
        }
    }
}

impl fmt::Debug for AnthropicChat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AnthropicChat")
            .field("base_url", &self.config.base_url)
            .field("model", &self.config.model)
            .field("api_key", &"[REDACTED]")
            .finish()
    }
}

impl AnthropicChat {
    #[must_use]
    pub fn new(config: AnthropicChatConfig) -> Self {
        let client = crate::infra::http::client().build().unwrap_or_default();
        // Best-effort live window discovery (never blocks or fails new()):
        // Anthropic's model-metadata endpoint knows windows the static table
        // can't (unlisted or freshly-released models).
        window_discovery::spawn_anthropic_discovery(
            client.clone(),
            config.base_url.clone(),
            config.api_key.clone(),
            config.anthropic_version.clone(),
            config.model.clone(),
        );
        Self {
            config,
            client,
            retry: RetryPolicy::default_llm(),
        }
    }

    #[must_use]
    pub fn with_retry(mut self, retry: RetryPolicy) -> Self {
        self.retry = retry;
        self
    }

    async fn call_once(&self, request: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        let url = format!("{}/v1/messages", self.config.base_url.trim_end_matches('/'));
        let mut payload = anthropic::build_payload(&self.config.model, request);
        fast::apply(request, self.fast_mode(), fast::SPEED, &mut payload);
        let http_response = self
            .client
            .post(&url)
            .header("x-api-key", &self.config.api_key)
            .header("anthropic-version", &self.config.anthropic_version)
            .header("content-type", "application/json")
            .timeout(self.config.timeout)
            .json(&payload)
            .send()
            .await
            .map_err(|e| ProviderError::Network(e.to_string()))?;
        let status = http_response.status().as_u16();
        let retry_after_ms = crate::infra::http::retry_after_ms(http_response.headers());
        let body_text = http_response
            .text()
            .await
            .map_err(|e| ProviderError::Network(e.to_string()))?;
        match status {
            200..=299 => {
                let body: serde_json::Value = serde_json::from_str(&body_text)
                    .map_err(|e| ProviderError::Parse(e.to_string()))?;
                anthropic::parse_response(&body)
            }
            401 | 403 => Err(ProviderError::Auth { status }),
            429 => Err(ProviderError::RateLimited { retry_after_ms }),
            // Redact before logging/surfacing — an error body can echo our key.
            _ => Err(ProviderError::Api {
                status,
                body: truncate(&regent_kernel::redact_secrets(&body_text), 600),
            }),
        }
    }

    /// One streaming attempt: open the SSE stream, feed each `data:` event to
    /// the accumulator, forward text fragments to `on_delta`. No retry — a
    /// partial stream can't be safely replayed.
    async fn stream_once(
        &self,
        request: &ChatRequest,
        on_delta: DeltaSink<'_>,
    ) -> Result<ChatResponse, ProviderError> {
        let url = format!("{}/v1/messages", self.config.base_url.trim_end_matches('/'));
        let mut payload = anthropic::build_streaming_payload(&self.config.model, request);
        fast::apply(request, self.fast_mode(), fast::SPEED, &mut payload);
        let response = self
            .client
            .post(&url)
            .header("x-api-key", &self.config.api_key)
            .header("anthropic-version", &self.config.anthropic_version)
            .header("content-type", "application/json")
            .timeout(self.config.timeout)
            .json(&payload)
            .send()
            .await
            .map_err(|e| ProviderError::Network(e.to_string()))?;

        let status = response.status().as_u16();
        if !(200..=299).contains(&status) {
            let retry_after_ms = crate::infra::http::retry_after_ms(response.headers());
            let body = response.text().await.unwrap_or_default();
            return match status {
                401 | 403 => Err(ProviderError::Auth { status }),
                429 => Err(ProviderError::RateLimited { retry_after_ms }),
                _ => Err(ProviderError::Api {
                    status,
                    body: truncate(&regent_kernel::redact_secrets(&body), 600),
                }),
            };
        }

        let mut stream = response.bytes_stream();
        let mut events = Events::default();
        let mut acc = anthropic::StreamAccumulator::new();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| ProviderError::Network(e.to_string()))?;
            for event in events.push(&chunk) {
                if let Some(sink) = &request.on_call {
                    sink.event(&event);
                }
                if let Some(sink) = &request.on_thinking
                    && let Some(thought) = event.pointer("/delta/thinking")
                {
                    sink.send(thought.as_str().unwrap_or_default());
                }
                if let Some(delta) = acc.push(&event) {
                    on_delta(&delta);
                }
            }
        }
        let mut response = acc.finish();
        // Only a turn with a budget sends its thinking back. A signed block is
        // refused once anything before it changed, and Regent's notes and
        // pruning change it.
        if request.thinking_budget.is_none() {
            response.message.thinking_signature = None;
        }
        Ok(response)
    }
}

#[async_trait]
impl ChatProvider for AnthropicChat {
    async fn complete(&self, request: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        let done = run_with_retry(&self.retry, || self.call_once(request)).await;
        match fast::again(request, self.fast_mode(), &done) {
            Some(normal) => run_with_retry(&self.retry, || self.call_once(&normal)).await,
            None => done,
        }
    }

    async fn complete_streaming(
        &self,
        request: &ChatRequest,
        on_delta: DeltaSink<'_>,
    ) -> Result<ChatResponse, ProviderError> {
        // Single attempt — a partial SSE stream can't be replayed without
        // double-emitting deltas, so streaming opts out of the retry loop.
        let done = self.stream_once(request, on_delta).await;
        match fast::again(request, self.fast_mode(), &done) {
            Some(normal) => self.stream_once(&normal, on_delta).await,
            None => done,
        }
    }

    fn fast_mode(&self) -> FastMode {
        fast::anthropic(&self.config.base_url, &self.config.model)
    }

    fn model(&self) -> &str {
        &self.config.model
    }

    fn without_thinking(&self) -> WithoutThinking {
        crate::effort::anthropic_without_thinking(&self.config.model).0
    }

    /// Discovered window (the models endpoint's `max_input_tokens`, fetched
    /// in the background by `new`) first, static family table second.
    fn context_window(&self) -> Option<u32> {
        window_discovery::discovered_window(&self.config.base_url, &self.config.model)
            .or_else(|| crate::domain::model_windows::window_for_model(self.model()))
    }
}

//! Any OpenAI-compatible chat-completions endpoint with native tool calling.
//! One adapter serves every such provider — the base URL is the only thing
//! that changes — so the named presets below (OpenAI, OpenRouter, Groq,
//! DeepSeek, Together, Ollama) are just `new` with the right URL.

mod pictured;
mod presets;

use crate::credit;
use crate::domain::contracts::{ChatProvider, DeltaSink};
use crate::domain::entities::{ChatRequest, ChatResponse};
use crate::domain::errors::ProviderError;
use crate::domain::thinking::WithoutThinking;
use crate::fast::{self, FastMode};
use crate::infra::adapters::{build_payload, parse_response};
use crate::infra::http::{network_error, refused, run_with_retry};
use crate::infra::openai_stream::stream_once;
use crate::infra::{seeing, window_discovery};
use crate::own_server;
use async_trait::async_trait;
use or_core::RetryPolicy;
use pictured::FIRST_SIGN;
pub use presets::OpenAiCompatChatConfig;
use reqwest::Client;
use std::fmt;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

pub struct OpenAiCompatChat {
    config: OpenAiCompatChatConfig,
    client: Client,
    retry: RetryPolicy,
}

impl fmt::Debug for OpenAiCompatChat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OpenAiCompatChat")
            .field("base_url", &self.config.base_url)
            .field("model", &self.config.model)
            .field("api_key", &"[REDACTED]")
            .finish()
    }
}

/// OpenRouter's catalog endpoint lives under `{base}/v1` — one string used by
/// both the fetch and the cache lookup so the key always matches.
pub(crate) fn openrouter_discovery_base(base_url: &str) -> String {
    format!("{}/v1", base_url.trim_end_matches('/'))
}

/// Known to take pictures: only OpenRouter's catalogue says so.
fn sees_pictures(config: &OpenAiCompatChatConfig) -> bool {
    seeing::sees_pictures(&openrouter_discovery_base(&config.base_url), &config.model)
}

/// The request body for this endpoint. On OpenRouter, a model has many hosts
/// and the default pick favours price: for GLM 5.3 Flash that was a slow fp4
/// host, where one real voice turn took 16-20 s against 1.3-2.2 s on the
/// fastest (replayed 2026-10-20). Sorting by latency only reorders the hosts,
/// so no model loses one.
pub(crate) fn payload_for(
    config: &OpenAiCompatChatConfig,
    request: &ChatRequest,
) -> serde_json::Value {
    let request = &*request.for_model(sees_pictures(config));
    let mut payload = build_payload(&config.model, request);
    if config.base_url.contains("openrouter.ai") {
        payload["provider"] = serde_json::json!({"sort": "latency"});
    }
    match config.own {
        Some(_) => own_server::apply(request.effort, &mut payload),
        None => (request.effort).apply(&config.base_url, &config.model, &mut payload),
    }
    let has = fast::at(&config.base_url, &config.model);
    fast::apply(request, has, fast::TIER, &mut payload);
    credit::room(&config.base_url, request, &mut payload);
    payload
}

impl OpenAiCompatChat {
    #[must_use]
    pub fn new(config: OpenAiCompatChatConfig) -> Self {
        // Best-effort live window discovery — OpenRouter is the one
        // OpenAI-compatible host with a catalog that exposes context_length;
        // everything else stays on the static table / config override.
        if config.base_url.contains("openrouter") {
            window_discovery::spawn_openrouter_discovery(openrouter_discovery_base(
                &config.base_url,
            ));
        }
        Self {
            config,
            // A connect timeout bounds a down endpoint that won't accept the
            // connection (no healthy host needs >10s); a hung endpoint that
            // connects but never finishes is bounded by the total per-request
            // `.timeout(config.timeout)` on each send below. NO read timeout:
            // a large-prefill model can legitimately take >60s before its first
            // SSE byte, and a fixed read timeout mistook that slow first token
            // for a dead stream and failed over early (Nemotron regression).
            client: crate::infra::http::client()
                .connect_timeout(Duration::from_secs(10))
                .resolve_to_addrs("localhost", &regent_kernel::this_computer::LOCALHOST)
                .build()
                .unwrap_or_else(|_| Client::new()),
            retry: RetryPolicy::default_llm(),
        }
    }

    #[must_use]
    pub fn with_retry(mut self, retry: RetryPolicy) -> Self {
        self.retry = retry;
        self
    }

    async fn call_once(&self, request: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        let url = format!(
            "{}{}",
            self.config.base_url.trim_end_matches('/'),
            self.config.api_path
        );
        let payload = payload_for(&self.config, request);
        let http_response =
            crate::infra::http::bearer(self.client.post(&url), &self.config.api_key)
                .timeout(self.config.timeout)
                .json(&payload)
                .send()
                .await
                .map_err(|e| network_error(&e))?;
        let status = http_response.status().as_u16();
        let retry_after_ms = crate::infra::http::retry_after_ms(http_response.headers());
        let body_text = http_response.text().await.map_err(|e| network_error(&e))?;
        match status {
            200..=299 => {
                let body: serde_json::Value = serde_json::from_str(&body_text)
                    .map_err(|e| ProviderError::Parse(e.to_string()))?;
                parse_response(&body)
            }
            _ => Err(refused(status, retry_after_ms, &body_text)),
        }
    }
}

impl OpenAiCompatChat {
    /// The request to try once more, without what was refused before a word
    /// was said: a longer answer than can be paid for, the fast queue, or an
    /// effort the model doesn't have.
    fn plainer<T>(
        &self,
        request: &ChatRequest,
        done: &Result<T, ProviderError>,
    ) -> Option<ChatRequest> {
        let payable = credit::again(request, done);
        let normal = payable.or_else(|| fast::again(request, self.fast_mode(), done));
        normal.or_else(|| {
            self.config
                .own
                .and_then(|_| own_server::again(request, done))
        })
    }

    async fn completed(&self, request: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        let request = &*request.for_model(self.sees_pictures());
        if request.picture.is_some() {
            // Only a stream tells a model at work from a silent one.
            let quiet = |_: &str| {};
            let send = || self.send_picture(request, &quiet, FIRST_SIGN);
            return run_with_retry(&self.retry, send).await;
        }
        run_with_retry(&self.retry, || self.call_once(request)).await
    }

    /// Single attempt — a partial SSE stream can't be replayed without
    /// double-emitting deltas (same policy as the Anthropic adapter).
    async fn streamed(
        &self,
        request: &ChatRequest,
        on_delta: DeltaSink<'_>,
    ) -> Result<ChatResponse, ProviderError> {
        let request = &*request.for_model(self.sees_pictures());
        if request.picture.is_some() {
            return self.send_picture(request, on_delta, FIRST_SIGN).await;
        }
        let begun = AtomicBool::new(false);
        stream_once(&self.client, &self.config, request, on_delta, &begun).await
    }
}

#[async_trait]
impl ChatProvider for OpenAiCompatChat {
    async fn complete(&self, request: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        let done = self.completed(request).await;
        match self.plainer(request, &done) {
            Some(plainer) => self.completed(&plainer).await,
            None => done,
        }
    }

    async fn complete_streaming(
        &self,
        request: &ChatRequest,
        on_delta: DeltaSink<'_>,
    ) -> Result<ChatResponse, ProviderError> {
        let done = self.streamed(request, on_delta).await;
        match self.plainer(request, &done) {
            Some(plainer) => self.streamed(&plainer, on_delta).await,
            None => done,
        }
    }

    fn fast_mode(&self) -> FastMode {
        fast::at(&self.config.base_url, &self.config.model)
    }

    fn model(&self) -> &str {
        &self.config.model
    }

    fn sees_pictures(&self) -> bool {
        sees_pictures(&self.config)
    }

    fn without_thinking(&self) -> WithoutThinking {
        match self.config.own {
            Some(kind) => own_server::without_thinking(kind, &self.config.model),
            None => crate::effort::without_thinking(&self.config.base_url, &self.config.model).0,
        }
    }

    /// Discovered window (OpenRouter catalog, fetched in the background by
    /// `new`) first, static family table second. Non-OpenRouter hosts never
    /// populate the cache, so they read straight through to the table.
    fn context_window(&self) -> Option<u32> {
        window_discovery::discovered_window(
            &openrouter_discovery_base(&self.config.base_url),
            &self.config.model,
        )
        .or_else(|| crate::domain::model_windows::window_for_model(self.model()))
    }
}

#[cfg(test)]
#[path = "openai_compat_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/keyless.rs"]
mod keyless_tests;

//! Where an OpenAI-compatible endpoint is, and the named presets.

use crate::ProviderKind;
use reqwest::{Client, RequestBuilder};
use std::time::Duration;

#[derive(Clone)]
pub struct OpenAiCompatChatConfig {
    pub base_url: String,
    pub api_path: String,
    pub api_key: String,
    pub model: String,
    pub timeout: Duration,
    /// A server you run, which has its own way with effort and thinking.
    pub own: Option<ProviderKind>,
}

impl OpenAiCompatChatConfig {
    #[must_use]
    pub fn new(
        base_url: impl Into<String>,
        api_key: impl Into<String>,
        model: impl Into<String>,
    ) -> Self {
        Self {
            base_url: base_url.into(),
            api_path: "/v1/chat/completions".to_owned(),
            api_key: api_key.into(),
            model: model.into(),
            timeout: crate::infra::http::REQUEST_TIMEOUT,
            own: None,
        }
    }
}

impl OpenAiCompatChatConfig {
    /// A POST to this endpoint with its key.
    pub(crate) fn post(&self, client: &Client) -> RequestBuilder {
        let url = format!("{}{}", self.base_url.trim_end_matches('/'), self.api_path);
        crate::infra::http::bearer(client.post(url), &self.api_key)
    }

    /// OpenAI (`api.openai.com`).
    #[must_use]
    pub fn openai(api_key: impl Into<String>, model: impl Into<String>) -> Self {
        Self::new("https://api.openai.com", api_key, model)
    }

    /// OpenRouter (`openrouter.ai`) — hundreds of models behind one key.
    #[must_use]
    pub fn openrouter(api_key: impl Into<String>, model: impl Into<String>) -> Self {
        Self::new("https://openrouter.ai/api", api_key, model)
    }

    /// Groq (`api.groq.com`) — fast hosted open models.
    #[must_use]
    pub fn groq(api_key: impl Into<String>, model: impl Into<String>) -> Self {
        Self::new("https://api.groq.com/openai", api_key, model)
    }

    /// DeepSeek (`api.deepseek.com`).
    #[must_use]
    pub fn deepseek(api_key: impl Into<String>, model: impl Into<String>) -> Self {
        Self::new("https://api.deepseek.com", api_key, model)
    }

    /// Together AI (`api.together.xyz`).
    #[must_use]
    pub fn together(api_key: impl Into<String>, model: impl Into<String>) -> Self {
        Self::new("https://api.together.xyz", api_key, model)
    }

    /// Local Ollama (`localhost:11434`, no key) via OpenAI compatibility.
    #[must_use]
    pub fn ollama(model: impl Into<String>) -> Self {
        Self::new("http://localhost:11434", "", model)
    }
}

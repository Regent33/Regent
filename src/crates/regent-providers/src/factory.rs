//! Builds a wire adapter from a `ProviderKind` plus key and optional base
//! override. Shared by the deacon (per-session factory) and the gateway.
//! `Anthropic` is the native adapter; every other kind is the OpenAI-compatible
//! adapter pointed at the right base URL + api path (both from
//! `ProviderKind::openai_base_path`). An explicit `base_url` override always
//! wins over the kind's default host.

use crate::provider_kind::ProviderKind;
use crate::{
    AnthropicChat, AnthropicChatConfig, ChatProvider, OpenAiCompatChat, OpenAiCompatChatConfig,
    PLAN, SIGN_IN_AGAIN, Unavailable,
};
use std::sync::Arc;

/// The provider for `model` on `kind`, keyed with `api_key`.
#[must_use]
pub fn chat_provider(
    kind: ProviderKind,
    api_key: &str,
    base_url_override: Option<&str>,
    model: &str,
) -> Arc<dyn ChatProvider> {
    match kind {
        // Its owner is signed in or not; there is no key to build it with.
        ProviderKind::ChatGpt => {
            Arc::new(Unavailable::new(model, format!("{PLAN}{SIGN_IN_AGAIN}")))
        }
        ProviderKind::Anthropic => {
            // Empty base -> AnthropicChatConfig fills in api.anthropic.com.
            let base = base_url_override.unwrap_or_default().to_owned();
            Arc::new(AnthropicChat::new(AnthropicChatConfig::new(
                base,
                api_key.to_owned(),
                model.to_owned(),
            )))
        }
        other => {
            // Per-provider base + path; the config `base_url` overrides the
            // host but the kind still owns the api path (e.g. Gemini's
            // /chat/completions vs the standard /v1/chat/completions).
            let (default_base, api_path) = other.openai_base_path();
            let base = base_url_override.unwrap_or(default_base);
            let (base, api_path) = join_base_and_path(base, api_path);
            let mut cfg = OpenAiCompatChatConfig::new(base, api_key.to_owned(), model.to_owned());
            cfg.api_path = api_path;
            cfg.own = Some(other).filter(|kind| crate::own_server::is(*kind));
            Arc::new(OpenAiCompatChat::new(cfg))
        }
    }
}

/// The OpenAI-style base URL (endpoint minus `/chat/completions`) the active
/// provider serves — what `vision_analyze`/`read_document` need to follow the
/// user's provider instead of a hardcoded default. `None` for Anthropic and a
/// ChatGPT plan (their wire shape is not this one).
#[must_use]
pub fn openai_style_base(kind: ProviderKind, base_url_override: Option<&str>) -> Option<String> {
    if matches!(kind, ProviderKind::Anthropic | ProviderKind::ChatGpt) {
        return None;
    }
    let (default_base, api_path) = kind.openai_base_path();
    let base = base_url_override.unwrap_or(default_base);
    let (base, path) = join_base_and_path(base, api_path);
    let endpoint = format!("{base}{path}");
    Some(
        endpoint
            .trim_end_matches('/')
            .trim_end_matches("/chat/completions")
            .to_owned(),
    )
}

/// Compose a (possibly user-pasted) base URL with the kind's api path without
/// doubling segments. Users configure bases like "https://openrouter.ai/api/v1"
/// or even the full endpoint; blindly appending "/v1/chat/completions" produced
/// ".../api/v1/v1/chat/completions" — an HTML 404 page from the host.
pub fn join_base_and_path(base: &str, api_path: &str) -> (String, String) {
    let base = base.trim_end_matches('/');
    if base.ends_with(api_path) {
        return (base.to_owned(), String::new());
    }
    if let Some(head) = api_path.strip_suffix("/chat/completions")
        && !head.is_empty()
        && base.ends_with(head)
    {
        return (base.to_owned(), "/chat/completions".to_owned());
    }
    (base.to_owned(), api_path.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_and_path_compose_without_doubling_segments() {
        let path = "/v1/chat/completions";
        // Plain host -> kind path appended untouched.
        assert_eq!(
            join_base_and_path("https://openrouter.ai/api", path),
            ("https://openrouter.ai/api".into(), path.to_owned())
        );
        // Base already carries "/v1" (the user's real config) -> no double /v1.
        assert_eq!(
            join_base_and_path("https://openrouter.ai/api/v1", path),
            (
                "https://openrouter.ai/api/v1".into(),
                "/chat/completions".into()
            )
        );
        // Base IS the full endpoint -> nothing appended.
        assert_eq!(
            join_base_and_path("https://x.dev/api/v1/chat/completions", path),
            (
                "https://x.dev/api/v1/chat/completions".into(),
                String::new()
            )
        );
        // Trailing slash tolerated.
        assert_eq!(
            join_base_and_path("https://ollama.com/", path),
            ("https://ollama.com".into(), path.to_owned())
        );
    }

    #[test]
    fn a_provider_is_built_for_the_given_model() {
        let provider = chat_provider(ProviderKind::Groq, "k", None, "llama-3.3-70b");
        assert_eq!(provider.model(), "llama-3.3-70b");
    }
}

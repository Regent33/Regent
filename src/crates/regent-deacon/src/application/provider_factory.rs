//! Builds the per-session provider factory from config. A factory (not a fixed
//! provider) lets `model.set` rebuild per session. The wire adapters and the
//! base-URL rules live in `regent-providers` (the gateway shares them).

use crate::application::provider_registry::RegistryError;
use crate::domain::config::ProviderKind;
use crate::domain::contracts::ProviderFactory;
use regent_providers::factory::chat_provider;
pub use regent_providers::factory::openai_style_base;
use regent_providers::{ChatGptChat, ChatProvider, Unavailable};
use std::sync::Arc;

/// Builds a factory that constructs a provider for a given model name. The
/// deacon still boots without a key; the first question then hears that there is
/// none, and nothing is sent. (A new user was told the provider had "rejected"
/// a key they never gave.) A server at an address of its own may need no key.
#[must_use]
pub fn make_provider_factory(
    kind: ProviderKind,
    api_key: String,
    base_url_override: Option<String>,
) -> ProviderFactory {
    Arc::new(move |model: &str| -> Arc<dyn ChatProvider> {
        if kind == ProviderKind::ChatGpt {
            // Signed in to, so there is no key; and always at OpenAI, whatever
            // address the config names: the token opens the owner's account.
            let account = crate::infra::chatgpt::account();
            let api = account.api().to_owned();
            return Arc::new(ChatGptChat::new(&api, model, account));
        }
        if api_key.is_empty() && !kind.is_local() && base_url_override.is_none() {
            let (provider, env) = (kind.name().to_owned(), kind.key_env_var().to_owned());
            let why = match regent_kernel::key_lock::why_not_opened(&env) {
                Some(why) => RegistryError::LockedKey { provider, why },
                None => RegistryError::MissingKey { provider, env },
            };
            return Arc::new(Unavailable::new(model, why.to_string()));
        }
        chat_provider(kind, &api_key, base_url_override.as_deref(), model)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_kinds_map_to_their_hosts() {
        // Base/path now live on ProviderKind; spot-check the host halves here.
        assert_eq!(
            ProviderKind::Groq.openai_base_path().0,
            "https://api.groq.com/openai"
        );
        assert_eq!(
            ProviderKind::Ollama.openai_base_path().0,
            "http://localhost:11434"
        );
        // Each key goes only to its own host: openai is not an OpenRouter alias.
        assert_eq!(
            ProviderKind::Openai.openai_base_path().0,
            "https://api.openai.com"
        );
        assert_eq!(
            ProviderKind::OpenRouter.openai_base_path().0,
            "https://openrouter.ai/api"
        );
        // A non-standard path is respected (Gemini has no /v1 segment).
        assert_eq!(
            ProviderKind::Gemini.openai_base_path().1,
            "/chat/completions"
        );
    }

    #[tokio::test]
    async fn without_a_key_the_answer_says_so() {
        let ask = regent_providers::ChatRequest::new(
            "s",
            vec![regent_kernel::ChatMessage::user("hello")],
        );
        let hosted =
            make_provider_factory(ProviderKind::Groq, String::new(), None)("llama-3.3-70b");
        let said = hosted.complete(&ask).await.unwrap_err().to_string();
        assert!(
            said.contains("provider 'groq' has no API key (set $GROQ_API_KEY)"),
            "{said}"
        );
    }

    #[test]
    fn factory_builds_a_provider_for_the_given_model() {
        let factory = make_provider_factory(ProviderKind::Groq, "k".into(), None);
        assert_eq!(factory("llama-3.3-70b").model(), "llama-3.3-70b");
    }

    #[test]
    fn base_url_override_wins_over_the_default() {
        // Just exercises the override branch — Anthropic with a custom base.
        let factory = make_provider_factory(
            ProviderKind::Anthropic,
            "k".into(),
            Some("https://x".into()),
        );
        assert_eq!(factory("claude").model(), "claude");
    }
}

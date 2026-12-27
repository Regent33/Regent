//! What the chat apps (Telegram, Slack, ...) run on when it isn't what the App
//! runs on.

use super::ProviderSpec;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GatewayConfig {
    /// `provider/model` for every chat that comes in over a messaging app.
    /// Unset: the main model with its fallbacks and its key, as in the App.
    pub model: Option<String>,
}

impl GatewayConfig {
    pub(super) fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// The model of their own, when one is set. Blank counts as unset.
    #[must_use]
    pub fn own_model(&self) -> Option<&str> {
        self.model
            .as_deref()
            .map(str::trim)
            .filter(|m| !m.is_empty())
    }

    /// A model nobody can serve is refused when it is chosen, not when somebody
    /// writes. With no `providers` there is one provider, which takes any id.
    pub fn validate(&self, providers: &HashMap<String, ProviderSpec>) -> Result<(), String> {
        let Some(model) = self.own_model().filter(|_| !providers.is_empty()) else {
            return Ok(());
        };
        let named = model.split_once('/');
        if named.is_some_and(|(name, id)| providers.contains_key(name) && !id.is_empty()) {
            return Ok(());
        }
        let mut names: Vec<_> = providers.keys().map(String::as_str).collect();
        names.sort_unstable();
        Err(format!(
            "gateway.model: '{model}' must be <provider>/<model>, with a provider you have set up ({})",
            names.join(", ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(model: &str, names: &[&str]) -> Result<(), String> {
        let providers = names
            .iter()
            .map(|n| ((*n).to_owned(), ProviderSpec::default()))
            .collect();
        let model = Some(model.to_owned());
        GatewayConfig { model }.validate(&providers)
    }

    #[test]
    fn only_a_model_of_a_provider_you_have_is_taken() {
        assert_eq!(check("groq/llama", &["groq"]), Ok(()));
        assert_eq!(check("openrouter/z-ai/glm", &["openrouter"]), Ok(()));
        assert_eq!(check("  ", &["groq"]), Ok(()), "blank is unset");
        assert_eq!(check("any-id", &[]), Ok(()), "one provider takes any id");
        for wrong in ["llama", "groq/", "mistral/large"] {
            let error = check(wrong, &["groq"]).unwrap_err();
            assert!(error.contains(wrong) && error.contains("(groq)"), "{error}");
        }
    }
}

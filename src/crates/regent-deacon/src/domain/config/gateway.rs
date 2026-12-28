//! What the chat apps (Telegram, Slack, ...) run on when it isn't what the App
//! runs on.

use super::ProviderSpec;
use super::side_models::known_model;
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
    /// writes.
    pub fn validate(&self, providers: &HashMap<String, ProviderSpec>) -> Result<(), String> {
        self.own_model()
            .map_or(Ok(()), |m| known_model("gateway.model", m, providers))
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

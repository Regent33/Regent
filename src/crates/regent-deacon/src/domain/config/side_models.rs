//! What holds for the models that work behind a chat (`model.review`,
//! `model.summary`, `model.agents`) and for a mixture of several.

use super::{ModelConfig, MomGroupConfig, ProviderSpec};
use std::collections::HashMap;

fn named(model: &Option<String>) -> Option<&str> {
    model.as_deref().map(str::trim).filter(|m| !m.is_empty())
}

impl ModelConfig {
    /// The models for work behind a chat, by their setting. Blank is unset.
    fn side(&self) -> [(&'static str, Option<&str>); 3] {
        [
            ("model.review", named(&self.review)),
            ("model.summary", named(&self.summary)),
            ("model.agents", named(&self.agents)),
        ]
    }

    /// A model nobody can serve is refused when it is chosen. Only what
    /// changed counts: removing a provider must stay possible.
    pub fn validate_side(
        &self,
        before: Option<&Self>,
        providers: &HashMap<String, ProviderSpec>,
    ) -> Result<(), String> {
        let before = before.map(Self::side);
        for (at, (path, model)) in self.side().into_iter().enumerate() {
            if let Some(model) = model
                && before.is_none_or(|b| b[at].1 != Some(model))
            {
                known_model(path, model, providers)?;
            }
        }
        Ok(())
    }
}

/// `<provider>/<model>`, with a provider that is set up. With no `providers`
/// there is one provider, which takes any id.
pub(super) fn known_model(
    path: &str,
    model: &str,
    providers: &HashMap<String, ProviderSpec>,
) -> Result<(), String> {
    let named = model.split_once('/');
    if providers.is_empty()
        || named.is_some_and(|(name, id)| providers.contains_key(name) && !id.is_empty())
    {
        return Ok(());
    }
    let mut names: Vec<_> = providers.keys().map(String::as_str).collect();
    names.sort_unstable();
    Err(format!(
        "{path}: '{model}' must be <provider>/<model>, with a provider you have set up ({})",
        names.join(", ")
    ))
}

/// Every proposer is a paid call, and one word starts them all.
const MOST_PROPOSERS: usize = 8;

impl MomGroupConfig {
    pub fn validate(&self, name: &str) -> Result<(), String> {
        let asked = self.max_proposers.max(self.proposers.len());
        if asked > MOST_PROPOSERS {
            return Err(format!(
                "mom.{name}: {asked} proposers are too many; {MOST_PROPOSERS} is the most"
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_side_model_needs_a_provider_that_is_set_up() {
        let providers = HashMap::from([("groq".to_owned(), ProviderSpec::default())]);
        let with = |model: &str| ModelConfig {
            summary: Some(model.to_owned()),
            ..ModelConfig::default()
        };
        assert_eq!(with("groq/llama").validate_side(None, &providers), Ok(()));
        assert_eq!(with(" ").validate_side(None, &providers), Ok(()));
        let error = with("mistral/large").validate_side(None, &providers);
        let error = error.unwrap_err();
        assert!(error.contains("model.summary") && error.contains("(groq)"));
        // One that was there before never blocks another setting.
        let old = with("mistral/large");
        assert_eq!(old.validate_side(Some(&old), &providers), Ok(()));
    }

    #[test]
    fn a_mixture_has_a_most() {
        let group = |n: usize, max_proposers| MomGroupConfig {
            proposers: vec!["groq/llama".to_owned(); n],
            max_proposers,
            ..MomGroupConfig::default()
        };
        assert!(group(8, 0).validate("wise").is_ok());
        assert!(group(9, 0).validate("wise").is_err());
        assert!(group(2, 500).validate("wise").is_err());
    }
}

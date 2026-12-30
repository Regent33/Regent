//! The model somebody starts with when they add their first key.

use super::ProviderKind;

/// A middle one: it uses tools well and isn't the dearest. `None`: they choose.
#[must_use]
pub fn starter(kind: ProviderKind) -> Option<&'static str> {
    Some(match kind {
        ProviderKind::Anthropic => "claude-sonnet-5-6",
        ProviderKind::Openai => "gpt-6.1-terra",
        ProviderKind::OpenRouter => "openai/gpt-6.1-terra",
        ProviderKind::Groq => "openai/gpt-oss-120b",
        ProviderKind::DeepSeek => "deepseek-flash",
        ProviderKind::Mistral => "mistral-large-latest",
        ProviderKind::Xai => "grok-4.7",
        ProviderKind::Gemini => "gemini-3.8-flash",
        ProviderKind::Moonshot => "kimi-k3",
        ProviderKind::Zhipu => "glm-5.3",
        ProviderKind::Nvidia => "z-ai/glm-5.3-flash",
        ProviderKind::OllamaCloud => "glm-5.4",
        ProviderKind::OpenCodeGo => "glm-5.4",
        ProviderKind::AlibabaPlan => "qwen4-max",
        ProviderKind::MimoPlan => "mimo-v2.6-pro",
        ProviderKind::StepPlan => "step-5",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::config::ProviderModels;

    #[test]
    fn a_starter_is_one_of_its_providers_models() {
        for kind in ProviderKind::ALL {
            if let Some(model) = starter(kind) {
                assert!(kind.default_models().contains(&model), "{model}");
            }
        }
    }
}

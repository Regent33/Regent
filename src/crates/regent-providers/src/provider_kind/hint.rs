//! What a provider's API key usually looks like and where to get one: the
//! API Keys page's sub-label. One match, so a new kind cannot reach Settings
//! without a row. A shape is a prefix only (`sk-or-…`), never a real key;
//! `None` where the key has no fixed prefix. Servers you run have no keys page.

use super::ProviderKind;

/// The sub-label data for one provider's key row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyHint {
    /// The key's usual prefix, ending in `…`.
    pub shape: Option<&'static str>,
    /// The provider's own page for creating a key.
    pub url: Option<&'static str>,
}

const fn hint(shape: Option<&'static str>, url: &'static str) -> KeyHint {
    KeyHint {
        shape,
        url: Some(url),
    }
}

impl ProviderKind {
    /// The key row's sub-label data. See the module docs.
    #[must_use]
    pub const fn key_hint(self) -> KeyHint {
        match self {
            Self::Anthropic => hint(
                Some("sk-ant-…"),
                "https://console.anthropic.com/settings/keys",
            ),
            Self::Openai => hint(Some("sk-…"), "https://platform.openai.com/api-keys"),
            Self::OpenRouter => hint(Some("sk-or-…"), "https://openrouter.ai/settings/keys"),
            Self::Groq => hint(Some("gsk_…"), "https://console.groq.com/keys"),
            Self::DeepSeek => hint(Some("sk-…"), "https://platform.deepseek.com/api_keys"),
            Self::Together => hint(None, "https://api.together.ai/settings/api-keys"),
            Self::OllamaCloud => hint(None, "https://ollama.com/settings/keys"),
            Self::Mistral => hint(None, "https://console.mistral.ai/api-keys"),
            Self::Xai => hint(Some("xai-…"), "https://console.x.ai"),
            Self::Gemini => hint(Some("AIza…"), "https://aistudio.google.com/apikey"),
            Self::Moonshot => hint(
                Some("sk-…"),
                "https://platform.moonshot.ai/console/api-keys",
            ),
            Self::Zhipu => hint(None, "https://open.bigmodel.cn/usercenter/apikeys"),
            Self::DashScope => hint(
                Some("sk-…"),
                "https://www.alibabacloud.com/help/en/model-studio/get-api-key",
            ),
            Self::Fireworks => hint(Some("fw_…"), "https://fireworks.ai/account/api-keys"),
            Self::Cerebras => hint(Some("csk-…"), "https://cloud.cerebras.ai"),
            Self::Perplexity => hint(Some("pplx-…"), "https://www.perplexity.ai/settings/api"),
            Self::Minimax => hint(
                None,
                "https://www.minimax.io/platform/user-center/basic-information/interface-key",
            ),
            Self::Nvidia => hint(
                Some("nvapi-…"),
                "https://build.nvidia.com/settings/api-keys",
            ),
            Self::SambaNova => hint(None, "https://cloud.sambanova.ai/apis"),
            Self::Hyperbolic => hint(None, "https://app.hyperbolic.xyz/settings"),
            Self::Novita => hint(None, "https://novita.ai/settings/key-management"),
            Self::DeepInfra => hint(None, "https://deepinfra.com/dash/keys"),
            Self::SiliconFlow => hint(Some("sk-…"), "https://cloud.siliconflow.cn/account/ak"),
            Self::Nebius => hint(None, "https://studio.nebius.com/settings/api-keys"),
            Self::Chutes => hint(Some("cpk_…"), "https://chutes.ai/app/api"),
            Self::Venice => hint(None, "https://venice.ai/settings/api"),
            Self::Cohere => hint(None, "https://dashboard.cohere.com/api-keys"),
            Self::GitHubModels => hint(
                Some("github_pat_…"),
                "https://github.com/settings/personal-access-tokens",
            ),
            Self::OpenCodeGo => hint(None, "https://opencode.ai/auth"),
            Self::AlibabaPlan => hint(
                Some("sk-sp-…"),
                "https://www.alibabacloud.com/help/en/model-studio/token-plan-overview",
            ),
            Self::MimoPlan => hint(
                Some("tp-…"),
                "https://mimo.mi.com/docs/en-US/tokenplan/Token%20Plan/quick-access",
            ),
            Self::StepPlan => hint(
                None,
                "https://platform.stepfun.ai/docs/en/step-plan/integrations/reasoning-api",
            ),
            // Servers you run: any key is one you set on the server yourself.
            Self::Ollama
            | Self::LmStudio
            | Self::LlamaCpp
            | Self::Vllm
            | Self::LiteLlm
            | Self::ChatGpt => KeyHint {
                shape: None,
                url: None,
            },
        }
    }
}

#[cfg(test)]
#[path = "tests/hint.rs"]
mod tests;

//! Key env var and key resolution for `ProviderKind`.

use super::{MAX_KEY_SLOTS, ProviderKind};

impl ProviderKind {
    /// The conventional env var holding this provider's API key.
    #[must_use]
    pub fn key_env_var(self) -> &'static str {
        match self {
            Self::Anthropic => "ANTHROPIC_API_KEY",
            Self::Openai => "OPENAI_API_KEY",
            Self::OpenRouter => "OPENROUTER_API_KEY",
            Self::Groq => "GROQ_API_KEY",
            Self::DeepSeek => "DEEPSEEK_API_KEY",
            Self::Together => "TOGETHER_API_KEY",
            // Local Ollama is normally keyless (the registry treats an empty
            // `api_key_env` as such); the hosted service always needs this one.
            Self::Ollama | Self::OllamaCloud => "OLLAMA_API_KEY",
            Self::Mistral => "MISTRAL_API_KEY",
            Self::Xai => "XAI_API_KEY",
            Self::Gemini => "GEMINI_API_KEY",
            Self::Moonshot => "MOONSHOT_API_KEY",
            Self::Zhipu => "ZHIPU_API_KEY",
            Self::DashScope => "DASHSCOPE_API_KEY",
            Self::Fireworks => "FIREWORKS_API_KEY",
            Self::Cerebras => "CEREBRAS_API_KEY",
            Self::Perplexity => "PERPLEXITY_API_KEY",
            Self::Minimax => "MINIMAX_API_KEY",
            Self::Nvidia => "NVIDIA_API_KEY",
            Self::SambaNova => "SAMBANOVA_API_KEY",
            Self::Hyperbolic => "HYPERBOLIC_API_KEY",
            Self::Novita => "NOVITA_API_KEY",
            Self::DeepInfra => "DEEPINFRA_API_KEY",
            Self::SiliconFlow => "SILICONFLOW_API_KEY",
            Self::Nebius => "NEBIUS_API_KEY",
            Self::Chutes => "CHUTES_API_KEY",
            Self::Venice => "VENICE_API_KEY",
            Self::Cohere => "COHERE_API_KEY",
            // GitHub Models authenticates with a PAT, not a bespoke key.
            Self::GitHubModels => "GITHUB_TOKEN",
            // Servers you run: normally keyless, exactly like local Ollama —
            // the registry treats an unset var as "no key needed". Named anyway
            // so a proxy you HAVE put behind a key (LiteLLM's master key, an
            // authenticated vLLM) has somewhere to put it.
            Self::LmStudio => "LMSTUDIO_API_KEY",
            Self::LlamaCpp => "LLAMACPP_API_KEY",
            Self::Vllm => "VLLM_API_KEY",
            Self::LiteLlm => "LITELLM_API_KEY",
            Self::OpenCodeGo => "OPENCODE_API_KEY",
            Self::AlibabaPlan => "ALIBABA_TOKEN_PLAN_API_KEY",
            Self::MimoPlan => "XIAOMI_API_KEY",
            Self::StepPlan => "STEPFUN_API_KEY",
            // Signed in to, never a key.
            Self::ChatGpt => "",
        }
    }

    /// Resolve the API key: this provider's own env var and its numbered
    /// slots, never a generic key that may belong to someone else (an `ollama`
    /// provider is not handed the key issued for another host). A provider
    /// bound to a different var does so through its config `api_key_env`,
    /// which the registry reads itself.
    ///
    /// Multiple keys per provider: the base var is slot 1; if it's unset-or-empty
    /// we fall through to `<BASE>_2`, `<BASE>_3`, … (first non-empty wins). This
    /// is failover-on-startup only — the chosen key is fixed for the process.
    /// CEILING: there is NO per-request rotation. If slot 1 is set but gets
    /// rate-limited mid-session we do not hop to `_2`; doing that would mean
    /// threading a live key selector through every request path, which this
    /// deliberately avoids.
    #[must_use]
    pub fn resolve_key(self) -> String {
        let base = self.key_env_var();
        for slot in 1..=MAX_KEY_SLOTS {
            // Slot 1 is the unsuffixed base; slots 2..=N are `<BASE>_2`, `<BASE>_3`, …
            let var = if slot == 1 {
                base.to_owned()
            } else {
                format!("{base}_{slot}")
            };
            if let Ok(v) = std::env::var(&var)
                && !v.trim().is_empty()
            {
                return v;
            }
        }
        String::new()
    }
}

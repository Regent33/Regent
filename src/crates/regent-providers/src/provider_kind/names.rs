//! Wire name, display label, and parsing for `ProviderKind`. Adding a variant
//! means one line in each `match` here (and in `key` / `endpoint`).

use super::ProviderKind;

impl ProviderKind {
    /// The lowercase wire name (the `serde` form `parse` accepts back).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Anthropic => "anthropic",
            Self::Openai => "openai",
            Self::OpenRouter => "openrouter",
            Self::Groq => "groq",
            Self::DeepSeek => "deepseek",
            Self::Together => "together",
            Self::Ollama => "ollama",
            Self::OllamaCloud => "ollama-cloud",
            Self::Mistral => "mistral",
            Self::Xai => "xai",
            Self::Gemini => "gemini",
            Self::Moonshot => "moonshot",
            Self::Zhipu => "zhipu",
            Self::DashScope => "dashscope",
            Self::Fireworks => "fireworks",
            Self::Cerebras => "cerebras",
            Self::Perplexity => "perplexity",
            Self::Minimax => "minimax",
            Self::Nvidia => "nvidia",
            Self::SambaNova => "sambanova",
            Self::Hyperbolic => "hyperbolic",
            Self::Novita => "novita",
            Self::DeepInfra => "deepinfra",
            Self::SiliconFlow => "siliconflow",
            Self::Nebius => "nebius",
            Self::Chutes => "chutes",
            Self::Venice => "venice",
            Self::Cohere => "cohere",
            Self::GitHubModels => "github-models",
            Self::LmStudio => "lmstudio",
            Self::LlamaCpp => "llamacpp",
            Self::Vllm => "vllm",
            Self::LiteLlm => "litellm",
            Self::OpenCodeGo => "opencode-go",
            Self::AlibabaPlan => "alibaba-plan",
            Self::MimoPlan => "mimo-plan",
            Self::StepPlan => "stepfun-plan",
            Self::ChatGpt => "chatgpt",
        }
    }

    /// Human display name, for pickers and the API Keys page. Kept next to
    /// `name()` so a new variant cannot reach a menu without one.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Anthropic => "Anthropic",
            Self::Openai => "OpenAI",
            Self::OpenRouter => "OpenRouter",
            Self::Groq => "Groq",
            Self::DeepSeek => "DeepSeek",
            Self::Together => "Together",
            // Two distinct kinds must not share one display name: the setup
            // wizard's picker is generated from `ALL`, so "Ollama" appeared
            // twice with nothing to tell the local daemon from the hosted
            // service. "(local)" matches how the other run-it-yourself
            // servers are labelled below.
            Self::Ollama => "Ollama (local)",
            Self::OllamaCloud => "Ollama Cloud",
            Self::Mistral => "Mistral",
            Self::Xai => "xAI (Grok)",
            Self::Gemini => "Google Gemini",
            Self::Moonshot => "Moonshot (Kimi)",
            Self::Zhipu => "Zhipu (GLM/Z.AI)",
            Self::DashScope => "DashScope (Qwen)",
            Self::Fireworks => "Fireworks",
            Self::Cerebras => "Cerebras",
            Self::Perplexity => "Perplexity",
            Self::Minimax => "MiniMax (key or Token Plan)",
            Self::Nvidia => "NVIDIA (NIM)",
            Self::SambaNova => "SambaNova",
            Self::Hyperbolic => "Hyperbolic",
            Self::Novita => "Novita AI",
            Self::DeepInfra => "DeepInfra",
            Self::SiliconFlow => "SiliconFlow",
            Self::Nebius => "Nebius AI Studio",
            Self::Chutes => "Chutes",
            Self::Venice => "Venice AI",
            Self::Cohere => "Cohere",
            Self::GitHubModels => "GitHub Models",
            Self::LmStudio => "LM Studio (local)",
            Self::LlamaCpp => "llama.cpp (local)",
            Self::Vllm => "vLLM (local)",
            Self::LiteLlm => "LiteLLM proxy (local)",
            Self::OpenCodeGo => "OpenCode Go plan",
            Self::AlibabaPlan => "Alibaba Token Plan (Qwen, GLM, Kimi)",
            Self::MimoPlan => "Xiaomi MiMo Token Plan",
            Self::StepPlan => "StepFun Step Plan",
            Self::ChatGpt => "ChatGPT plan",
        }
    }

    /// Parse a lowercase provider name (the `serde` wire form). `None` for an
    /// unknown value so callers can keep their configured fallback.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "anthropic" => Self::Anthropic,
            "openai" => Self::Openai,
            "openrouter" => Self::OpenRouter,
            "groq" => Self::Groq,
            "deepseek" => Self::DeepSeek,
            "together" => Self::Together,
            "ollama" => Self::Ollama,
            "ollama-cloud" => Self::OllamaCloud,
            "mistral" => Self::Mistral,
            "xai" => Self::Xai,
            "gemini" => Self::Gemini,
            "moonshot" => Self::Moonshot,
            "zhipu" => Self::Zhipu,
            "dashscope" => Self::DashScope,
            "fireworks" => Self::Fireworks,
            "cerebras" => Self::Cerebras,
            "perplexity" => Self::Perplexity,
            "minimax" => Self::Minimax,
            "nvidia" => Self::Nvidia,
            "sambanova" => Self::SambaNova,
            "hyperbolic" => Self::Hyperbolic,
            "novita" => Self::Novita,
            "deepinfra" => Self::DeepInfra,
            "siliconflow" => Self::SiliconFlow,
            "nebius" => Self::Nebius,
            "chutes" => Self::Chutes,
            "venice" => Self::Venice,
            "cohere" => Self::Cohere,
            "github-models" => Self::GitHubModels,
            "lmstudio" => Self::LmStudio,
            "llamacpp" => Self::LlamaCpp,
            "vllm" => Self::Vllm,
            "litellm" => Self::LiteLlm,
            "opencode-go" => Self::OpenCodeGo,
            "alibaba-plan" => Self::AlibabaPlan,
            "mimo-plan" => Self::MimoPlan,
            "stepfun-plan" => Self::StepPlan,
            "chatgpt" => Self::ChatGpt,
            _ => return None,
        })
    }

    /// Parses the `REGENT_PROVIDER` env override; unknown values keep `fallback`.
    #[must_use]
    pub fn from_env_or(fallback: Self) -> Self {
        std::env::var("REGENT_PROVIDER")
            .ok()
            .and_then(|v| Self::parse(v.trim()))
            .unwrap_or(fallback)
    }
}

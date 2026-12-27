//! Curated per-provider model catalogs (pure data). Split from
//! `provider_catalog.rs` (file-size rule).

use super::provider_kind::ProviderKind;

/// The curated catalog is the deacon's data; `ProviderKind` itself lives in
/// `regent-providers`, so the method is an extension trait here.
pub trait ProviderModels {
    /// Commonly-valid model ids for this kind, for the picker when the provider
    /// has no configured `models:` list. Empty is valid (free-text fallback).
    fn default_models(self) -> &'static [&'static str];
}

impl ProviderModels for ProviderKind {
    fn default_models(self) -> &'static [&'static str] {
        match self {
            Self::Anthropic => &[
                "claude-fable-5-2",
                "claude-opus-5-6",
                "claude-sonnet-5-6",
                "claude-haiku-5-5",
                // Opus and Sonnet 5.6 listed 2026-12-25 (OpenRouter's public list).
                "claude-opus-5-5",
                "claude-sonnet-5-5",
                // Fable 5.1 GA 2026-09-01. Mythos 5.1 is the same weights with
                // relaxed safeguards and is invitation-only (Project
                // Glasswing), so it is deliberately not listed here.
                "claude-fable-5-1",
                "claude-fable-5",
                "claude-opus-5",
                "claude-opus-4-8",
                "claude-opus-4-7",
                "claude-opus-4-6",
                "claude-sonnet-5",
                "claude-sonnet-4-6",
                "claude-haiku-4-5",
            ],
            // GPT-5.6 family GA 2026-07-09 (Sol flagship — the bare "gpt-5.6"
            // alias routes to it — Terra balanced, Luna cost-optimized).
            Self::Openai => &[
                "gpt-6.3-astra",
                "gpt-6.2-astra",
                "gpt-6.2-astra-pro",
                "gpt-6.2-sol",
                "gpt-6.2-sol-pro",
                "gpt-6.1-sol",
                "gpt-6.1-terra",
                "gpt-6-sol",
                "gpt-6-luna",
                // GPT-6.1 (Sol, Terra), 6.2 (Astra, Sol, + -pro) and 6.3 Astra
                // (2026-12-11), all 1.05M. Listed 2026-12-16 from OpenRouter.
                // GPT-6 Astra GA 2026-09-03: 1.05M window, the flagship for
                // long-horizon agentic/computer-use work. "-pro" is the
                // higher-compute tier of the same model.
                "gpt-6-astra",
                "gpt-6-astra-pro",
                "gpt-5.6-sol",
                "gpt-5.6-terra",
                "gpt-5.6-luna",
                "gpt-5.6-cyber",
                "gpt-5.5",
                "gpt-5.5-pro",
                "gpt-4.1",
                "gpt-4.1-mini",
                "gpt-4o",
                "gpt-4o-mini",
                "o3",
                "o4-mini",
            ],
            // OpenRouter ids are org-prefixed, exactly as the live catalog
            // serves them (dots and all). The list lives in model_lists_hosted.
            Self::OpenRouter => super::model_lists_hosted::OPENROUTER_MODELS,
            Self::Groq => &[
                "llama-3.3-70b-versatile",
                "llama-3.1-8b-instant",
                "openai/gpt-oss-120b",
                "openai/gpt-oss-20b",
                "meta-models/muse-spark-open",
                "minimaxai/minimax-m2.7",
                "qwen/qwen3.8-27b",
            ],
            // DeepSeek's native API serves exactly two rolling aliases — both
            // always point at the newest release, so two IS the full catalog.
            Self::DeepSeek => &["deepseek-chat", "deepseek-reasoner"],
            Self::Together => super::model_lists_hosted::TOGETHER_MODELS,
            // Mistral's `-latest` aliases roll forward with each release.
            Self::Mistral => &[
                "mistral-large-latest",
                "mistral-large-4-0",
                "mistral-small-latest",
                "mistral-small-2603",
                "codestral-latest",
                "magistral-medium-latest",
                "ministral-8b-latest",
            ],
            // Grok 4.7 GA 2026-09-22 (500k window), the current flagship.
            Self::Xai => &[
                "grok-4.7",
                "grok-4.6",
                "grok-4.5",
                "grok-4.3",
                "grok-4",
                "grok-3",
                "grok-3-mini",
            ],
            Self::Gemini => &[
                "gemini-4-neon",
                "gemini-4-hydrogen",
                "gemini-4-carbon",
                "gemini-4-argon",
                // Gemini 4 (Neon, Hydrogen, Carbon, Argon) GA 2026-11, 1M windows.
                // Gemini 3.8 Flash GA 2026-09-02, 3.7 Flash GA 2026-08-13.
                "gemini-3.8-flash",
                "gemini-3.7-flash",
                "gemini-3.6-flash",
                "gemini-3.5-flash",
                "gemini-3.5-flash-lite",
                "gemini-3.1-flash-lite",
                "gemini-2.5-pro",
                "gemini-2.5-flash",
                "gemini-2.0-flash",
            ],
            Self::Moonshot => &["kimi-k3.1-pro", "kimi-k3.1-pro-highspeed", "kimi-k3"],
            // Zhipu / Z.AI GLM family.
            Self::Zhipu => &[
                "glm-5.4",
                "glm-5.3-prime",
                "glm-5.3-flashx",
                "glm-5.3",
                "glm-5.3-flash",
                "glm-5.2",
                "glm-5.1",
                "glm-4.7",
                "glm-4.6",
                "glm-4.5",
                "glm-4.5-air",
            ],
            // DashScope = Alibaba Qwen (compatible mode) — rolling aliases.
            Self::DashScope => &[
                "qwen4-max",
                "qwen4-35b-a3b",
                "qwen3.7-plus",
                "qwen3.8-max",
                "qwen3.8-flash",
                "qwen-max",
                "qwen-plus",
                "qwen-turbo",
                "qwen-long",
                "qwen-coder-plus",
            ],
            Self::Fireworks => super::model_lists_hosted::FIREWORKS_MODELS,
            Self::Cerebras => &["gpt-oss-120b", "qwen-3.8-27b", "inkling-2-small"],
            Self::Perplexity => &[
                "sonar",
                "sonar-pro",
                "sonar-pro-search",
                "sonar-reasoning",
                "sonar-reasoning-pro",
                "sonar-deep-research",
            ],
            Self::Minimax => &[
                "MiniMax-M4",
                "MiniMax-M3.1-Flash",
                "MiniMax-M3",
                "MiniMax-M2",
                "MiniMax-M1",
                "MiniMax-Text-01",
            ],
            // NVIDIA NIM (build.nvidia.com) — org-prefixed ids, same slug shape
            // the OpenRouter list above uses for the nemotron family. Verified
            // 2026-09-07 against the live `integrate.api.nvidia.com/v1/models`
            // listing: eight previously-curated ids had been retired there
            // (glm-5.2, the llama-3.3/llama-4 meta slugs, deepseek-r1,
            // qwen2.5-coder, kimi-k2-instruct), so a picked id 404'd.
            Self::Nvidia => super::model_lists_hosted::NVIDIA_MODELS,
            // Local: pulled models arrive LIVE (providers.models queries the
            // daemon's /api/tags and they lead the list); these curated
            // `:cloud` tags fill in after — runnable through a signed-in local
            // daemon without pulling, so a fresh install still gets a pickable
            // catalog instead of a bare free-text field (owner ask 2026-07-17).
            Self::Ollama => super::provider_catalog::OLLAMA_LOCAL_CLOUD_TAGS,
            // Hosted: a real catalog, unlike the local daemon, because it is the
            // same list for everyone. Lives in provider_catalog so the existing
            // `kind: ollama` + `base_url: ollama.com` configs share it.
            Self::OllamaCloud => super::provider_catalog::OLLAMA_CLOUD_MODELS,
            // Open-weights hosts. They serve the same public checkpoints under
            // Hugging Face `org/model` slugs, so one shared list is honest for
            // all of them — per this module's rule, an id only appears where the
            // slug convention is the provider's own documented form.
            Self::DeepInfra
            | Self::Novita
            | Self::Nebius
            | Self::Hyperbolic
            | Self::SiliconFlow
            | Self::Chutes => super::model_lists_hosted::OPEN_WEIGHTS_MODELS,
            Self::SambaNova => &[
                "GLM-5.3",
                "MiniMax-M3.1-Flash",
                "gemma-4-31B-it",
                "gpt-oss-120b",
            ],
            Self::Venice => super::model_lists_hosted::VENICE_MODELS,
            Self::Cohere => &[
                "command-a-plus-05-2026",
                "command-a-03-2025",
                "command-a-reasoning-08-2025",
                "command-a-vision-07-2025",
                "command-r7b-12-2024",
                "command-r-plus-08-2024",
            ],
            Self::GitHubModels => &[
                "openai/gpt-4.1",
                "openai/gpt-4o",
                "openai/o4-mini",
                "meta/Llama-3.3-70B-Instruct",
                "mistral-ai/mistral-large-2411",
            ],
            // Servers you run: only the machine knows what is loaded, exactly
            // like local Ollama. Empty ⇒ the picker's free-text field, which
            // beats guessing at someone else's checkpoint.
            Self::LmStudio | Self::LlamaCpp | Self::Vllm | Self::LiteLlm => &[],
            // Each plan has its own list, asked for at the sign-in.
            Self::ChatGpt => &[],
        }
    }
}

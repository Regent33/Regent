//! `ProviderKind` — the wire protocol Regent speaks to, and everything that
//! differs per provider: the `REGENT_PROVIDER` parse, the conventional key env
//! var, key resolution, and the OpenAI-compatible base URL + api path.
//!
//! Adding a provider = one enum variant + one line in each `match` here. Every
//! variant except `Anthropic` (native Messages API) is OpenAI-compatible and
//! differs only by `(base_url, api_path)` — several providers do NOT use the
//! standard `/v1/chat/completions` path, so both halves are encoded here.
//!
//! Lives here (not in the deacon) so the gateway builds its providers from
//! config.yaml with the same table; the deacon re-exports it.
//!
//! Split by responsibility: this file holds the enum and the kind sets
//! (`ALL`, local / key-needing); `names` the wire name, label and parse; `key`
//! the key env var and resolution; `endpoint` the base URL + api path.

mod endpoint;
mod hint;
mod key;
mod names;

pub use hint::KeyHint;

use serde::{Deserialize, Serialize};

/// How many numbered key slots we probe for one provider: slot 1 is the
/// unsuffixed base var, slots 2..=N are `<BASE>_2` … `<BASE>_N`. Shared with
/// `env.*` so the settable/list surface agrees with what the runtime reads.
pub const MAX_KEY_SLOTS: usize = 8;

/// Which provider the deacon speaks to. `Anthropic` uses the native Messages
/// API; every other variant is an OpenAI-compatible endpoint differing only by
/// base URL + api path (both overridable — `base_url` via config). `Openai`
/// keeps its historical OpenRouter default for back-compat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ProviderKind {
    #[default]
    Anthropic,
    Openai,
    OpenRouter,
    Groq,
    DeepSeek,
    Together,
    Ollama,
    /// Ollama's hosted service. Same wire protocol as local Ollama, different
    /// endpoint and a key — precisely the relationship Openai/OpenRouter and
    /// Groq/DeepSeek already have, so it earns a variant rather than living on
    /// as a local `ollama` entry someone remembered to repoint at ollama.com.
    /// Renamed explicitly: the lowercase default would be `ollamacloud`.
    #[serde(rename = "ollama-cloud")]
    OllamaCloud,
    Mistral,
    Xai,
    Gemini,
    Moonshot,
    Zhipu,
    DashScope,
    Fireworks,
    Cerebras,
    Perplexity,
    Minimax,
    Nvidia,
    // --- open-weights hosts: same OpenAI-compatible wire, HF-style model ids ---
    SambaNova,
    Hyperbolic,
    Novita,
    DeepInfra,
    SiliconFlow,
    Nebius,
    Chutes,
    Venice,
    Cohere,
    #[serde(rename = "github-models")]
    GitHubModels,
    // --- servers you run: keyless by default, like local Ollama ---
    #[serde(rename = "lmstudio")]
    LmStudio,
    #[serde(rename = "llamacpp")]
    LlamaCpp,
    #[serde(rename = "vllm")]
    Vllm,
    #[serde(rename = "litellm")]
    LiteLlm,
    // --- flat-rate plans with a key of their own, whose makers allow agents
    // like Regent in general (ADR-056); not those for named programs only ---
    #[serde(rename = "opencode-go")]
    OpenCodeGo,
    #[serde(rename = "alibaba-plan")]
    AlibabaPlan,
    #[serde(rename = "mimo-plan")]
    MimoPlan,
    #[serde(rename = "stepfun-plan")]
    StepPlan,
    /// OpenAI's models on somebody's ChatGPT plan. They sign in instead of
    /// pasting a key, so it is in no list of keys: see [`Self::ALL`].
    ChatGpt,
}

impl ProviderKind {
    /// Every kind that is added with a key or an address (not `ChatGpt`, which
    /// is added by signing in), in menu order (Anthropic first, local Ollama
    /// last — hosted Ollama sits with the other hosted services, next to it).
    /// The setup wizard's provider picker is generated from this, so adding an
    /// enum variant automatically reaches onboarding.
    pub const ALL: [Self; 37] = [
        Self::Anthropic,
        Self::Openai,
        Self::OpenRouter,
        Self::Groq,
        Self::DeepSeek,
        Self::Together,
        Self::Mistral,
        Self::Xai,
        Self::Gemini,
        Self::Moonshot,
        Self::Zhipu,
        Self::DashScope,
        Self::Fireworks,
        Self::Cerebras,
        Self::Perplexity,
        Self::Minimax,
        Self::Nvidia,
        Self::SambaNova,
        Self::Hyperbolic,
        Self::Novita,
        Self::DeepInfra,
        Self::SiliconFlow,
        Self::Nebius,
        Self::Chutes,
        Self::Venice,
        Self::Cohere,
        Self::GitHubModels,
        Self::OllamaCloud,
        Self::OpenCodeGo,
        Self::AlibabaPlan,
        Self::MimoPlan,
        Self::StepPlan,
        // Run-it-yourself servers last, next to local Ollama.
        Self::LmStudio,
        Self::LlamaCpp,
        Self::Vllm,
        Self::LiteLlm,
        Self::Ollama,
    ];

    /// Whether this kind normally points at a server the user runs. These
    /// endpoints may still be protected by an optional key, but onboarding
    /// must not require one just to reach a default local installation.
    #[must_use]
    pub const fn is_local(self) -> bool {
        matches!(
            self,
            Self::Ollama | Self::LmStudio | Self::LlamaCpp | Self::Vllm | Self::LiteLlm
        )
    }

    /// Whether first-run setup must collect an API key for this kind.
    #[must_use]
    pub const fn needs_key(self) -> bool {
        !self.is_local() && !matches!(self, Self::ChatGpt)
    }
}

//! OpenAI-compatible base URL + api path for `ProviderKind`.

use super::ProviderKind;

impl ProviderKind {
    /// The OpenAI-compatible `(base_url, api_path)` for this provider. The final
    /// endpoint is `base_url + api_path`. Most use `/v1/chat/completions`, but
    /// Gemini/Zhipu/Perplexity mount chat-completions at a different path — so
    /// the path is per-provider, not a global constant. `Anthropic` returns its
    /// own host but the factory routes it to the native adapter, not this.
    #[must_use]
    pub fn openai_base_path(self) -> (&'static str, &'static str) {
        const CHAT: &str = "/v1/chat/completions";
        match self {
            Self::Anthropic => ("https://api.anthropic.com", CHAT),
            // OPENAI_API_KEY only ever goes to OpenAI; OpenRouter is its own kind.
            Self::Openai => ("https://api.openai.com", CHAT),
            Self::OpenRouter => ("https://openrouter.ai/api", CHAT),
            Self::Groq => ("https://api.groq.com/openai", CHAT),
            Self::DeepSeek => ("https://api.deepseek.com", CHAT),
            Self::Together => ("https://api.together.xyz", CHAT),
            Self::Ollama => ("http://localhost:11434", CHAT),
            // Ollama's hosted service speaks the same OpenAI-compatible surface
            // as the local daemon, just off-machine and behind a key.
            Self::OllamaCloud => ("https://ollama.com", CHAT),
            Self::Mistral => ("https://api.mistral.ai", CHAT),
            Self::Xai => ("https://api.x.ai", CHAT),
            // Gemini's OpenAI-compat surface mounts chat under /v1beta/openai.
            Self::Gemini => (
                "https://generativelanguage.googleapis.com/v1beta/openai",
                "/chat/completions",
            ),
            Self::Moonshot => ("https://api.moonshot.ai", CHAT),
            // Zhipu (GLM/Z.AI) mounts under /api/paas/v4, no /v1.
            Self::Zhipu => ("https://open.bigmodel.cn/api/paas/v4", "/chat/completions"),
            Self::DashScope => ("https://dashscope-intl.aliyuncs.com/compatible-mode", CHAT),
            Self::Fireworks => ("https://api.fireworks.ai/inference", CHAT),
            Self::Cerebras => ("https://api.cerebras.ai", CHAT),
            // Perplexity's endpoint has no /v1 segment.
            Self::Perplexity => ("https://api.perplexity.ai", "/chat/completions"),
            Self::Minimax => ("https://api.minimax.io", CHAT),
            // NVIDIA NIM (build.nvidia.com) — OpenAI-compatible hosted endpoint.
            Self::Nvidia => ("https://integrate.api.nvidia.com", CHAT),
            Self::SambaNova => ("https://api.sambanova.ai", CHAT),
            Self::Hyperbolic => ("https://api.hyperbolic.xyz", CHAT),
            // Novita and DeepInfra mount the OpenAI surface under their own
            // prefix, so the /v1 lives in the base, not the path.
            Self::Novita => ("https://api.novita.ai/v3/openai", "/chat/completions"),
            Self::DeepInfra => ("https://api.deepinfra.com/v1/openai", "/chat/completions"),
            Self::SiliconFlow => ("https://api.siliconflow.cn", CHAT),
            Self::Nebius => ("https://api.studio.nebius.com", CHAT),
            Self::Chutes => ("https://llm.chutes.ai", CHAT),
            // Venice mounts under /api/v1.
            Self::Venice => ("https://api.venice.ai/api", CHAT),
            // Cohere serves an OpenAI-compatible surface under /compatibility.
            Self::Cohere => ("https://api.cohere.ai/compatibility", CHAT),
            Self::GitHubModels => ("https://models.github.ai/inference", "/chat/completions"),
            Self::OpenCodeGo => ("https://opencode.ai/inference/go/openai", CHAT),
            Self::AlibabaPlan => (
                "https://token-plan.ap-southeast-1.maas.aliyuncs.com/compatible-mode",
                CHAT,
            ),
            Self::MimoPlan => ("https://token-plan-sgp.xiaomimimo.com", CHAT),
            Self::StepPlan => ("https://api.stepfun.ai/step_plan", CHAT),
            // Local servers' documented default ports. Every one is overridable
            // via the provider's `base_url`, which is how a moved port or a
            // remote box on the LAN is reached.
            Self::LmStudio => ("http://localhost:1234", CHAT),
            Self::LlamaCpp => ("http://localhost:8080", CHAT),
            Self::Vllm => ("http://localhost:8000", CHAT),
            Self::LiteLlm => ("http://localhost:4000", CHAT),
            // Only its own adapter speaks this one.
            Self::ChatGpt => ("https://api.openai.com", "/v1/responses"),
        }
    }
}

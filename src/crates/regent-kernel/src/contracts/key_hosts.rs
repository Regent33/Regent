//! Which key var belongs to which host. A key is only ever sent to the host it
//! was issued for, so a request to a URL with no key of its own may borrow the
//! key of THAT host (an OpenRouter base reads `OPENROUTER_API_KEY`) and
//! nothing else. Mirrors `ProviderKind::openai_base_path` / `key_env_var` in
//! the deacon; a deacon test pins the two tables together.

use std::hash::{DefaultHasher, Hash, Hasher};

/// `(host, key var)` for every hosted provider. Exact host match only, so
/// `openrouter.ai.evil.example` never reads the OpenRouter key.
const HOSTS: &[(&str, &str)] = &[
    ("api.anthropic.com", "ANTHROPIC_API_KEY"),
    ("api.openai.com", "OPENAI_API_KEY"),
    ("openrouter.ai", "OPENROUTER_API_KEY"),
    ("api.groq.com", "GROQ_API_KEY"),
    ("api.deepseek.com", "DEEPSEEK_API_KEY"),
    ("api.together.xyz", "TOGETHER_API_KEY"),
    ("ollama.com", "OLLAMA_API_KEY"),
    ("api.mistral.ai", "MISTRAL_API_KEY"),
    ("api.x.ai", "XAI_API_KEY"),
    ("generativelanguage.googleapis.com", "GEMINI_API_KEY"),
    ("api.moonshot.ai", "MOONSHOT_API_KEY"),
    ("open.bigmodel.cn", "ZHIPU_API_KEY"),
    ("dashscope-intl.aliyuncs.com", "DASHSCOPE_API_KEY"),
    ("api.fireworks.ai", "FIREWORKS_API_KEY"),
    ("api.cerebras.ai", "CEREBRAS_API_KEY"),
    ("api.perplexity.ai", "PERPLEXITY_API_KEY"),
    ("api.minimax.io", "MINIMAX_API_KEY"),
    ("integrate.api.nvidia.com", "NVIDIA_API_KEY"),
    ("api.sambanova.ai", "SAMBANOVA_API_KEY"),
    ("api.hyperbolic.xyz", "HYPERBOLIC_API_KEY"),
    ("api.novita.ai", "NOVITA_API_KEY"),
    ("api.deepinfra.com", "DEEPINFRA_API_KEY"),
    ("api.siliconflow.cn", "SILICONFLOW_API_KEY"),
    ("api.studio.nebius.com", "NEBIUS_API_KEY"),
    ("llm.chutes.ai", "CHUTES_API_KEY"),
    ("api.venice.ai", "VENICE_API_KEY"),
    ("api.cohere.ai", "COHERE_API_KEY"),
    ("models.github.ai", "GITHUB_TOKEN"),
    ("opencode.ai", "OPENCODE_API_KEY"),
    (
        "token-plan.ap-southeast-1.maas.aliyuncs.com",
        "ALIBABA_TOKEN_PLAN_API_KEY",
    ),
    ("token-plan-sgp.xiaomimimo.com", "XIAOMI_API_KEY"),
    ("api.stepfun.ai", "STEPFUN_API_KEY"),
    ("api.higgsfield.ai", "HIGGSFIELD_API_KEY"),
];

/// The key var issued for `base_url`'s host, if it is a known hosted provider.
/// `None` for localhost, a LAN box or any host Regent does not know: those
/// carry their own key or none.
#[must_use]
pub fn key_var_for_host(base_url: &str) -> Option<&'static str> {
    let host = host_of(base_url)?;
    HOSTS.iter().find(|(h, _)| *h == host).map(|(_, var)| *var)
}

/// The `url` crate is what reqwest connects with (`reqwest::Url`), so this
/// sees the same host the request does: a backslash ends it, userinfo and
/// port are dropped, and the host comes back lowercase.
fn host_of(base_url: &str) -> Option<String> {
    let url = url::Url::parse(base_url.trim()).ok()?;
    Some(url.host_str()?.trim_end_matches('.').to_owned())
}

/// What a host wants to hear beside the key, as headers. OpenCode's plan takes
/// other agents that say their own name and which conversation a request is
/// from (<https://opencode.ai/docs/console/go/>). `chat` goes as a number made
/// from it: in a chat app its name may hold a phone number.
#[must_use]
pub fn introduction(base_url: &str, chat: &str) -> Vec<(&'static str, String)> {
    if host_of(base_url).as_deref() != Some("opencode.ai") {
        return Vec::new();
    }
    let mut id = DefaultHasher::new();
    chat.hash(&mut id);
    let name = concat!("regent/", env!("CARGO_PKG_VERSION"));
    vec![
        ("user-agent", name.to_owned()),
        ("x-opencode-session", format!("regent-{:016x}", id.finish())),
    ]
}

#[cfg(test)]
#[path = "key_hosts_tests.rs"]
mod tests;

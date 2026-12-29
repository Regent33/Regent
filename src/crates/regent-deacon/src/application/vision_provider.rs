//! A configured provider's endpoint and key, for a picture. Split from
//! `vision_route.rs` (file-size rule).

use crate::application::key_slot;
use crate::application::provider_factory::openai_style_base;
use crate::domain::config::{DeaconConfig, ProviderKind};
use crate::infra::chatgpt::account;
use regent_providers::ChatGptChat;
use regent_tools::infra::vision_plan::{Answer, Look, PLAN};

/// A picture for a model on the owner's ChatGPT plan.
pub(super) fn ask_on_plan(look: Look) -> Answer {
    Box::pin(async move {
        let account = account();
        let api = account.api().to_owned();
        let chat = ChatGptChat::new(&api, &look.model, account);
        let answer = chat.look(&look.question, &look.data_url, look.think).await;
        answer.map_err(|e| e.to_string())
    })
}

/// OpenAI-style endpoint and key (`None`: keyless). On the main model's
/// provider the key is the one pinned there, as for every chat turn
/// (`ProviderRegistry::pick`): with the first key's account empty, pictures
/// were refused (HTTP 402) while the chat went on (2026-12-23).
pub(super) fn provider_route(
    cfg: &DeaconConfig,
    provider: &str,
) -> Result<(String, Option<String>), String> {
    let spec = cfg
        .providers
        .get(provider)
        .ok_or_else(|| format!("vision provider '{provider}' is not configured"))?;
    if spec.kind == ProviderKind::ChatGpt {
        return Ok((PLAN.to_owned(), None));
    }
    let base = openai_style_base(spec.kind, spec.base_url.as_deref())
        .ok_or_else(|| format!("vision provider '{provider}' is not OpenAI-compatible"))?;
    let key_var = spec.api_key_env.trim();
    if key_var.is_empty() {
        return Ok((base, None));
    }
    let main = cfg.agents_defaults.primary.as_ref();
    let named = main.filter(|m| m.provider == provider);
    let slot = key_slot::in_use(key_var, named.and_then(|m| m.key_slot));
    let key_var = key_slot::var(key_var, slot);
    let key = std::env::var(&key_var)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| format!("vision provider '{provider}' is missing key {key_var}"))?;
    Ok((base, Some(key)))
}

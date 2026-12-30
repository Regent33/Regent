//! Fast mode: the same model through its provider's quicker queue, at a higher
//! price. OpenAI and OpenRouter call it `service_tier: "fast"`, Anthropic
//! `speed: "fast"` (their docs, 2026-12-26). Off unless the owner turns it on.

use crate::domain::entities::ChatRequest;
use crate::domain::errors::ProviderError;
use crate::effort::{OPENAI, OPENROUTER, host};
use serde::Serialize;
use serde_json::{Value, json};

/// Whether the current model has it (`model.get`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FastMode {
    Yes,
    /// OpenRouter tries the model's fast hosts first, if it has any.
    Tries,
    #[default]
    No,
}

/// The same for a model behind an OpenAI-style endpoint.
pub(crate) fn at(base: &str, model: &str) -> FastMode {
    #[cfg(test)]
    if base.ends_with("/has-fast-mode") {
        return FastMode::Yes;
    }
    match host(base) {
        host if OPENROUTER.contains(&host) => FastMode::Tries,
        // Every GPT-5 and GPT-6 model is on OpenAI's list except the Pro ones.
        OPENAI
            if ["gpt-5", "gpt-6"]
                .iter()
                .any(|name| model.starts_with(name))
                && !model.contains("-pro") =>
        {
            FastMode::Yes
        }
        _ => FastMode::No,
    }
}

/// Anthropic's own API answers `speed` with an error on every other model.
/// (Opus 5 has it only for accounts that were let in.)
pub(crate) fn anthropic(base: &str, model: &str) -> FastMode {
    let ours = host(base) == "https://api.anthropic.com";
    let has = ["claude-opus-5-5", "claude-fable-5-2", "claude-mythos-5-2"];
    match ours && has.contains(&model) {
        true => FastMode::Yes,
        false => FastMode::No,
    }
}

/// How a provider wants to be asked: the setting, and what goes into it.
pub(crate) type Wish = (&'static str, &'static str);
pub(crate) const TIER: Wish = ("service_tier", "fast");
pub(crate) const SPEED: Wish = ("speed", "fast");
/// A ChatGPT plan takes "fast" without a word and does nothing with it: 56
/// tokens a second with and without it, 83 with this (2026-12-28).
pub(crate) const PLAN: Wish = ("service_tier", "priority");

/// Puts the wish into the request's body.
pub(crate) fn apply(request: &ChatRequest, has: FastMode, wish: Wish, body: &mut Value) {
    if request.fast && has != FastMode::No {
        body[wish.0] = json!(wish.1);
    }
}

/// The request to send again at the normal speed, when the fast queue is full
/// or closed to this account. These answers come before the first word.
pub(crate) fn again<T>(
    request: &ChatRequest,
    has: FastMode,
    done: &Result<T, ProviderError>,
) -> Option<ChatRequest> {
    let refused = matches!(
        done,
        Err(ProviderError::RateLimited { .. }
            | ProviderError::Auth { status: 403 }
            | ProviderError::Api {
                status: 400 | 404 | 529,
                ..
            })
    );
    (request.fast && has != FastMode::No && refused).then(|| ChatRequest {
        fast: false,
        ..request.clone()
    })
}

#[cfg(test)]
#[path = "tests/fast.rs"]
mod tests;

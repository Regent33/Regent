//! Effort and Thinking for a model on a server you run. Ollama, llama.cpp, vLLM,
//! LM Studio and LiteLLM take OpenAI's `reasoning_effort`, and `none` for no
//! thinking at all (their docs, 2026-12-26; tried on Ollama 0.40: 1,650
//! characters of thought became none, 2.7 s became 0.4 s).

use crate::domain::entities::ChatRequest;
use crate::domain::errors::ProviderError;
use crate::{Effort, ProviderKind, WithoutThinking};
use serde_json::{Value, json};

/// The servers this is for. Ollama's own cloud speaks the same language.
pub(crate) fn is(kind: ProviderKind) -> bool {
    kind.is_local() || kind == ProviderKind::OllamaCloud
}

pub(crate) fn apply(effort: Effort, body: &mut Value) {
    body["reasoning_effort"] = match effort {
        Effort::Default => return,
        Effort::Off => json!("none"),
        // Ultra is Regent's; the model gets its highest.
        Effort::Ultra => json!("max"),
        level => json!(level),
    };
}

/// What `none` does. GPT-OSS can't stop and gets its lowest level, and LM
/// Studio doesn't say what it does with it.
pub(crate) fn without_thinking(kind: ProviderKind, model: &str) -> WithoutThinking {
    match kind {
        _ if model.contains("gpt-oss") => WithoutThinking::Least,
        ProviderKind::LmStudio | ProviderKind::LiteLlm => WithoutThinking::Unknown,
        _ => WithoutThinking::Stops,
    }
}

/// The request without the setting. A model that can't think is refused with
/// it ("does not support thinking"), and answers without.
pub(crate) fn again<T>(
    request: &ChatRequest,
    done: &Result<T, ProviderError>,
) -> Option<ChatRequest> {
    let refused = matches!(done, Err(ProviderError::Api { status: 400, .. }));
    (refused && request.effort != Effort::Default).then(|| ChatRequest {
        effort: Effort::Default,
        ..request.clone()
    })
}

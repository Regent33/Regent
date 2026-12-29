//! A model's sealed thinking. OpenAI keeps none of it, so between two tool
//! calls it has to be sent back as it came, to the model it came from.

use regent_kernel::ChatMessage;
use serde_json::Value;

const MARK: &str = "responses:";

/// For `ChatMessage::thinking_signature`.
pub(super) fn pack(model: &str, items: &[Value]) -> Option<String> {
    let sealed = serde_json::to_string(items).ok()?;
    (!items.is_empty()).then(|| format!("{MARK}{model}\n{sealed}"))
}

pub(super) fn unpack(message: &ChatMessage, model: &str) -> Vec<Value> {
    let kept = message.thinking_signature.as_deref().unwrap_or_default();
    let ours = kept
        .strip_prefix(MARK)
        .and_then(|kept| kept.split_once('\n'));
    match ours {
        Some((from, sealed)) if from == model => serde_json::from_str(sealed).unwrap_or_default(),
        _ => Vec::new(),
    }
}

/// Whether a signature is one of these, so no other service is sent it.
pub(crate) fn is_sealed(signature: &str) -> bool {
    signature.starts_with(MARK)
}

//! What an answer used, as the store counts it.

use or_core::TokenUsage;
use regent_store::Used;

/// `kind` is the session's source, or what Regent did by itself.
#[must_use]
pub fn used<'a>(model: &'a str, kind: &'a str, usage: &TokenUsage) -> Used<'a> {
    Used {
        model,
        kind,
        input: i64::from(usage.prompt_tokens),
        cached: i64::from(usage.cache_read_tokens.unwrap_or(0)),
        output: i64::from(usage.completion_tokens),
        cost_nanos: (usage.cost_nanos).and_then(|nanos| i64::try_from(nanos).ok()),
    }
}

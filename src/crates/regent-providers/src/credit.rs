//! "Payment required" (HTTP 402) is one of three things, and only one of them
//! is an empty account. OpenRouter sets aside the price of the longest answer
//! a request may get: with 65,536 tokens asked for, a key that could pay for
//! 65,278 was refused, and a few requests at once tied up the whole balance
//! (2026-12-26). So ask for less, and when refused, for what can be paid.

use crate::domain::entities::ChatRequest;
use crate::domain::errors::ProviderError;
use crate::effort::{Effort, OPENROUTER, host};
use crate::infra::{openai_compat::openrouter_discovery_base, window_discovery};
use serde_json::{Value, json};
use std::time::Duration;

/// Why a request was refused over money.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Credit {
    /// The balance is set aside for requests that are still running.
    Busy,
    /// This key has reached a limit of its own; the account may have plenty.
    KeyLimit,
    /// Their ChatGPT plan gives nothing more for now, or not to Regent: it has a
    /// limit for each app too, and the refusal doesn't say which it was.
    /// <https://developers.openai.com/siwc/token-sharing-open-source/errors-and-recovery>
    PlanLimit,
    /// The account is empty.
    Empty,
}

impl Credit {
    /// From the provider's own words.
    #[must_use]
    pub fn of(refusal: &str) -> Self {
        let text = refusal.to_lowercase();
        let has = |words: &[&str]| words.iter().any(|w| text.contains(w));
        if has(&["subscription_sharing_usage_limit"]) {
            Self::PlanLimit
        } else if has(&["in_flight", "in-flight"]) {
            Self::Busy
        } else if has(&["key_limit", "key limit"]) || has(&["key's"]) && has(&["limit"]) {
            Self::KeyLimit
        } else {
            Self::Empty
        }
    }
}

/// When to ask again after this refusal, if waiting helps: a plan's limit starts
/// over (it doesn't say when), and a lost connection or a busy host comes back.
#[must_use]
pub fn ask_again_in(refusal: &str) -> Option<Duration> {
    let text = refusal.to_lowercase();
    let passes = ["network error", "rate limited", "(http 5"];
    let minutes = match Credit::of(refusal) {
        Credit::PlanLimit => 30,
        _ if passes.iter().any(|words| text.contains(words)) => 2,
        _ => return None,
    };
    Some(Duration::from_secs(minutes * 60))
}

/// The longest answer asked for when nobody said: about 100 pages. A model
/// that thinks hard spends part of it on that, so then it keeps its own limit.
const LONGEST: u32 = 32_000;
/// Fewer than this and the answer would break off.
const SHORTEST: u32 = 500;
/// While other requests hold the balance.
const MODEST: u32 = 4_000;

/// Puts a limit into a request to a host that sets its price aside.
pub(crate) fn room(base: &str, request: &ChatRequest, body: &mut Value) {
    let hard = matches!(
        request.effort,
        Effort::High | Effort::XHigh | Effort::Max | Effort::Ultra
    );
    if request.max_tokens.is_none() && !hard && OPENROUTER.contains(&host(base)) {
        // Asked for more than a model can give, OpenRouter finds nobody to run it.
        let model = body["model"].as_str().unwrap_or_default();
        let most = window_discovery::longest_answer(&openrouter_discovery_base(base), model);
        body["max_tokens"] = json!(most.map_or(LONGEST, |most| most.min(LONGEST)));
    }
}

fn too_long(refusal: &str) -> bool {
    let text = refusal.to_lowercase();
    let has = |word: &str| text.contains(word);
    has("max_tokens") || has("maximum output") || has("maximum completion")
}

/// The request to send again, with an answer no longer than can be paid for.
pub(crate) fn again<T>(
    request: &ChatRequest,
    done: &Result<T, ProviderError>,
) -> Option<ChatRequest> {
    let body = match done {
        Err(ProviderError::Api { status: 402, body }) => body,
        // The limit was ours, and nobody there takes one that long.
        Err(ProviderError::Api {
            status: 400 | 404,
            body,
        }) if request.max_tokens.is_none() && too_long(body) => {
            return Some(ChatRequest {
                max_tokens: Some(MODEST),
                ..request.clone()
            });
        }
        _ => return None,
    };
    let room = match body.split_once("can only afford ") {
        Some((_, rest)) => {
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            // A little less: what is running beside it costs something too.
            digits.parse::<u32>().ok()?.checked_mul(9)? / 10
        }
        None if Credit::of(body) == Credit::Busy => MODEST,
        None => return None,
    };
    let smaller = request.max_tokens.is_none_or(|asked| room < asked);
    (room >= SHORTEST && smaller).then(|| ChatRequest {
        max_tokens: Some(room),
        ..request.clone()
    })
}

#[cfg(test)]
#[path = "tests/credit.rs"]
mod tests;

//! Why OpenAI turned a request down, for somebody who has a plan and no key.

use super::request::{CHAT, COMPARE, CUT, LATER};
use crate::domain::errors::ProviderError;
use crate::infra::http;
use reqwest::header::HeaderMap;
use serde_json::{Value, json};

/// What stands before a sentence that is shown as it is.
pub const PLAN: &str = "ChatGPT plan: ";

/// A sentence for the user. Asking another model isn't the answer to it, so
/// it is not a reason to move on to a stand-in.
#[must_use]
pub fn plan_says(sentence: &str) -> ProviderError {
    ProviderError::NotConfigured(format!("{PLAN}{sentence}"))
}

pub const SIGN_IN_AGAIN: &str =
    "You're signed out of ChatGPT. Sign in again in Settings, API keys.";
const NOT_ALLOWED: &str = "Your ChatGPT account can't be used in other apps. It needs a paid plan, and on a Business plan an admin has to allow it.";
/// Not about the plan: where they are, or a rule of OpenAI's.
const NOT_HERE: &str = "OpenAI didn't allow this request. It may not offer this where you are. Your plan itself can be fine.";

/// Fast mode's field.
pub(super) const FAST: &str = "service_tier";

/// Nothing more for Regent now, whatever the speed: the plan's limit or his own.
pub(super) fn used_up(body: &str) -> bool {
    body.contains(LIMIT)
}

const LIMIT: &str = "subscription_sharing_usage_limit";

/// What an answer says about limits, for the log. OpenAI's pages name nothing
/// that tells an app what is left of a plan (2026-12-29); this would show it.
pub(super) fn limits(headers: &HeaderMap) -> String {
    let told = headers.iter().filter(|(name, _)| {
        let name = name.as_str();
        name.contains("limit") || name.contains("used") || name.contains("usage")
    });
    told.map(|(name, value)| format!("{name}={}", value.to_str().unwrap_or("?")))
        .collect::<Vec<_>>()
        .join(" ")
}

/// A status other than 2xx.
pub(super) fn of_status(status: u16, retry_after_ms: Option<u64>, body: &str) -> ProviderError {
    match status {
        // Not "slow down": there is nothing more until it starts over.
        _ if used_up(body) => http::refused(402, None, body),
        401 => plan_says(SIGN_IN_AGAIN),
        403 if body.contains("not_eligible") => plan_says(NOT_ALLOWED),
        403 => plan_says(NOT_HERE),
        _ => http::refused(status, retry_after_ms, body),
    }
}

/// The same in the middle of an answer, where there is no status.
pub(super) fn of_event(error: &Value) -> ProviderError {
    let (code, message) = (&error["code"], &error["message"]);
    let status = match code.as_str().unwrap_or("server_error") {
        "rate_limit_exceeded" => 429,
        code if code.contains("not_eligible") => 403,
        code if code.contains("server") || code.contains("unavailable") => 503,
        _ => 400,
    };
    let body = json!({"error": {"code": code, "message": message}});
    of_status(status, None, &body.to_string())
}

/// The wish this model or plan doesn't know, when that is all that was wrong
/// with the request.
pub(super) fn unknown_setting(status: u16, body: &str) -> Option<&'static str> {
    let body: Value = serde_json::from_str(body).ok()?;
    let about = |setting: &str| status == 400 && body["error"].to_string().contains(setting);
    if let Some(setting) = [CUT, LATER, CHAT, COMPARE]
        .into_iter()
        .find(|setting| about(setting))
    {
        return Some(setting);
    }
    let param = body["error"]["param"].as_str()?;
    match param {
        "reasoning.summary" if status == 400 => Some("summary"),
        "reasoning.effort" if status == 400 => Some("effort"),
        FAST if status == 400 || status == 403 => Some(FAST),
        _ => None,
    }
}

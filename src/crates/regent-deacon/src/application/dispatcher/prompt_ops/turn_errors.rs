//! Raw provider/core turn errors mapped to what went wrong: a name the apps
//! translate, and one sentence for calls, the terminal and messaging.

use regent_providers::{Credit, ProviderKind};

/// Why a turn failed.
#[derive(Debug)]
pub(crate) struct TurnError {
    /// Its name. The App has a sentence for each, in the owner's language.
    pub why: &'static str,
    /// Whose key, which number or, for `other`, what the provider said.
    pub about: String,
    /// The sentence in English.
    pub words: String,
}

/// One clear, actionable sentence for a raw provider/core turn error. The
/// common, self-inflicted causes (no credit, bad key, rate limit) get a
/// specific fix; anything else passes through as a short, non-JSON summary so
/// the caller still hears why a turn produced nothing instead of dead air.
pub(crate) fn humanize_turn_error(raw: &str) -> String {
    explain(raw).words
}

pub(crate) fn explain(raw: &str) -> TurnError {
    let low = raw.to_lowercase();
    let has = |needle: &str| low.contains(needle);
    let error = |why, about: &str, words: String| TurnError {
        why,
        about: about.to_owned(),
        words,
    };
    let said = |why, words: &str| error(why, "", words.to_owned());
    // The picked model's provider has no key (the registry's own sentence).
    // Nothing was sent anywhere.
    if let Some((_, named)) = raw.split_once("provider '")
        && let Some((name, rest)) = named.split_once("' has no API key")
    {
        let whose =
            ProviderKind::parse(name).map_or_else(|| name.to_owned(), |k| k.label().to_owned());
        let var = rest.trim_start_matches(" (set $").split(')').next();
        let var = var.unwrap_or_default();
        return error(
            "no_key",
            &whose,
            format!(
                "Regent has no key for {whose} yet. Add one in Settings, API keys, or pick another model in Settings, Model. In a terminal: `regent setup`, or `regent keys set {var}`."
            ),
        );
    }
    // It has one, but it is locked and didn't open: "add it" would be wrong.
    if let Some((_, why)) = raw.split_once("can't use its API key: ") {
        let words = format!("Regent can't use the key for your chosen model. {why}");
        return error("locked_key", why, words);
    }
    // Written for them already: about their ChatGPT sign-in, not a key.
    if let Some((_, why)) = raw.split_once(regent_providers::PLAN) {
        return error("plan", why, why.to_owned());
    }
    if has("402")
        || has("more credits")
        || has("insufficient")
        || has("out of credit")
        || has("can only afford")
    {
        return match Credit::of(raw) {
            Credit::Busy => said(
                "credit_busy",
                "Your balance is tied up by requests that are still running. Wait a few seconds and ask again. More credit at your AI provider lets more run at once.",
            ),
            Credit::KeyLimit => said(
                "key_limit",
                "This API key has reached its own spending limit. Your account may still have credit: raise or remove the key's limit at your AI provider (for OpenRouter: openrouter.ai/settings/keys), or use another key in Settings, API keys.",
            ),
            Credit::PlanLimit => said(
                "plan_limit",
                "Regent can't use more of your ChatGPT plan right now. The plan itself can still have plenty: it also has a limit for each app. chatgpt.com/settings/usage shows both, and there you can raise Regent's. Until then, pick another model in Settings, Model.",
            ),
            Credit::Empty => said(
                "no_credit",
                "Your AI provider is out of credits. Add credit to your provider account (for OpenRouter, top up at openrouter.ai) and try again.",
            ),
        };
    }
    if has("401") || has("unauthorized") || has("invalid api key") || has("no auth credentials") {
        return said(
            "bad_key",
            "Your AI provider rejected the API key. Check it in Settings, API keys, and try again.",
        );
    }
    if has("429") || has("rate limit") || has("rate-limit") || has("too many requests") {
        return said(
            "too_many",
            "Your AI provider is rate-limiting right now. Wait a few seconds and try again.",
        );
    }
    // A 404 whose body names the account's data policy is NOT a wrong id, and
    // must be caught before the generic 404 rung below (the body carries both
    // "404" and the endpoint-count wording that rung matches). OpenRouter
    // serves ":free" tiers only to accounts that opt into training on their
    // prompts, and returns 404 — "0 endpoints ... matching your guardrail
    // restrictions and data policy" — to everyone else. Sending that user to
    // Settings, Model tells them to fix an id that is already correct, which
    // is how one of these cost a debugging session.
    if has("data policy") || has("free model training") || has("settings/privacy") {
        return said(
            "privacy",
            "Your OpenRouter privacy settings block this model: \":free\" models learn from your prompts and are off by default. Either allow that at openrouter.ai/settings/privacy, or drop the \":free\" in Settings, Model to use the paid one.",
        );
    }
    // NVIDIA's, for a model that is there but not for this key.
    if has("not found for account") {
        return said(
            "not_for_you",
            "Your AI provider says this model isn't available to your account. Turn it on there, or pick another one in Settings, Model.",
        );
    }
    // Any other 404 is actionable: either the model id doesn't exist at the
    // provider or the provider entry's base_url points at a wrong path (the
    // classic symptom is an HTML error page instead of JSON).
    if has("404") || has("no endpoints found") || has("not a valid model") {
        return said(
            "no_such_model",
            "Your AI provider doesn't know this model (error 404): its id or the provider's address (base_url) is wrong. Check both in Settings, Model.",
        );
    }
    // A request timeout: the per-request budget elapsed before the model
    // answered — usually a slow first token on a long prompt, sometimes a hung
    // endpoint. The provider layer emits stable "request timed out" text, so
    // this stays robust across reqwest versions.
    if has("timed out") || has("timeout") {
        return said(
            "too_slow",
            "The AI provider took too long and the request timed out. Try again, or pick a faster model in Settings, Model.",
        );
    }
    if has("server on this computer") {
        return said(
            "server_off",
            "The model server on this computer isn't running. Start it and try again, or check its address in Settings, API keys.",
        );
    }
    // Transport couldn't reach the provider at all (connection refused, DNS).
    if has("could not connect") || has("connection refused") || has("dns error") {
        return said(
            "offline",
            "I couldn't connect to your AI provider. Check your internet connection and the provider's address in Settings, Model, then try again.",
        );
    }
    // Broken on their side: nothing here to put right.
    if let Some((_, code)) = low.split_once("(http 5")
        && let Some(rest) = code.get(..2)
    {
        return error(
            "their_trouble",
            &format!("5{rest}"),
            format!(
                "Your AI provider has a problem of its own (error 5{rest}). Try again in a moment, or pick another model in Settings, Model."
            ),
        );
    }
    // Unknown: a trimmed, JSON-free summary so it's still legible when spoken.
    let brief: String = raw
        .trim_start_matches("core: ")
        .trim_start_matches("provider failure: ")
        .split(&['{', '\n'][..])
        .next()
        .unwrap_or(raw)
        .trim()
        .chars()
        .take(160)
        .collect();
    let words = format!("I couldn't reach the model. {brief}");
    error("other", &brief, words)
}

#[cfg(test)]
#[path = "tests/turn_errors.rs"]
mod tests;

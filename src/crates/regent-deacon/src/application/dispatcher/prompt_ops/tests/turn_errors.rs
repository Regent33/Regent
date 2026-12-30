use super::{explain, humanize_turn_error};

#[test]
fn credit_and_auth_errors_become_actionable_sentences() {
    let credit = humanize_turn_error(
        "core: provider failure: API error (HTTP 402): {\"error\":{\"message\":\"This request requires more credits, or fewer max_tokens. You requested up to 65536 tokens, but can only afford 31441\"}}",
    );
    assert!(credit.to_lowercase().contains("out of credits"), "{credit}");
    assert!(!credit.contains('{'), "no raw JSON when spoken: {credit}");
    // "Out of credits", with balance on the account (2026-12-26).
    let limit = humanize_turn_error(
        "API error (HTTP 402): {\"error\":{\"message\":\"… can only afford 11 … adjust the key's monthly limit\",\"metadata\":{\"limit_source\":\"openrouter_key_limit\"}}}",
    );
    assert!(limit.contains("its own spending limit"), "{limit}");
    let plan = humanize_turn_error(
        "API error (HTTP 402): {\"error\":{\"code\":\"subscription_sharing_usage_limit_exceeded\"}}",
    );
    assert!(plan.contains("your ChatGPT plan"), "{plan}");
    let out = format!(
        "core: provider failure: {}",
        regent_providers::plan_says("Sign in.")
    );
    assert_eq!(humanize_turn_error(&out), "Sign in.");
    let busy = humanize_turn_error(
        "API error (HTTP 402): {\"error\":{\"message\":\"would exceed your available credits given your current in-flight requests\"}}",
    );
    assert!(busy.contains("tied up"), "{busy}");

    assert!(
        humanize_turn_error("API error (HTTP 401): unauthorized")
            .to_lowercase()
            .contains("api key")
    );
    assert!(
        humanize_turn_error("HTTP 429: rate limit exceeded")
            .to_lowercase()
            .contains("rate-limiting")
    );
    // Unknown errors keep a short, JSON-free summary.
    let other = humanize_turn_error("core: some weird failure\n{\"detail\":1}");
    assert!(other.starts_with("I couldn't reach the model."), "{other}");
    assert!(!other.contains('{') && !other.contains("core:"), "{other}");
    // Their fault, not the user's: said so, without the provider's words.
    let theirs = humanize_turn_error(
        "core: provider failure: API error (HTTP 503): {\"error\":\"overloaded\"}",
    );
    assert!(
        theirs.contains("a problem of its own (error 503)"),
        "{theirs}"
    );
}

/// The picked model's provider has no key: say which key, and what to do,
/// instead of the generic "I couldn't reach the model" summary.
#[test]
fn a_missing_key_names_the_key_and_the_fix() {
    let msg = humanize_turn_error(
        "core: provider failure: provider 'nvidia' has no API key (set $NVIDIA_API_KEY)",
    );
    assert!(msg.contains("NVIDIA_API_KEY"), "{msg}");
    assert!(msg.contains("Settings"), "{msg}");
    assert!(!msg.starts_with("I couldn't reach the model."), "{msg}");
    assert!(!msg.contains("core:"), "no internal prefix: {msg}");
}

/// A saved key that is locked and won't open must not read as "add a key".
#[test]
fn a_key_that_does_not_open_says_why() {
    let msg = humanize_turn_error(
        "core: provider failure: provider 'groq' can't use its API key: GROQ_API_KEY is locked: this computer's key store is locked",
    );
    assert!(msg.contains("GROQ_API_KEY is locked"), "{msg}");
    assert!(msg.contains("key store is locked"), "{msg}");
    assert!(
        !msg.contains("has no key") && !msg.contains("core:"),
        "{msg}"
    );
}

#[test]
fn a_data_policy_404_is_not_reported_as_a_wrong_model_id() {
    // The real OpenRouter body for a ":free" tier on an account that has
    // not opted into training. It contains "404" and the endpoint wording,
    // so it would fall into the generic rung if ordering ever regressed.
    let raw = "core: provider failure: API error (HTTP 404): {\"error\":{\"message\":\"0 endpoints out of 1 requested are available matching your guardrail restrictions and data policy. We removed them for the following reasons (an endpoint may have matched multiple reasons):\nFree model training violation (account settings): 1 endpoint excluded; configurable at https://openrouter.ai/settings/privacy\"}}";
    let msg = humanize_turn_error(raw);
    assert!(msg.contains("privacy"), "{msg}");
    assert!(
        !msg.contains("base_url"),
        "a data-policy 404 must not be blamed on the model id: {msg}"
    );
    assert!(!msg.contains('{'), "no raw JSON when spoken: {msg}");
    let account = humanize_turn_error(
        "API error (HTTP 404): {\"detail\":\"Function 'x': Not found for account 'y'\"}",
    );
    assert!(account.contains("available to your account"), "{account}");
    // A genuinely wrong id still gets the id/base_url sentence.
    let wrong = humanize_turn_error("API error (HTTP 404): not a valid model id");
    assert!(wrong.contains("base_url"), "{wrong}");
}

#[test]
fn timeout_and_connection_errors_are_actionable_and_leak_no_raw_text() {
    // The stable text the provider layer now emits on a total-request
    // timeout (the Nemotron long-prefill case).
    let timeout = humanize_turn_error("core: provider failure: network error: request timed out");
    assert!(timeout.to_lowercase().contains("timed out"), "{timeout}");
    assert!(
        !timeout.contains("network error"),
        "raw provider text must not leak: {timeout}"
    );
    assert!(
        !timeout.starts_with("I couldn't reach the model."),
        "{timeout}"
    );

    let connect = humanize_turn_error(
        "core: provider failure: network error: could not connect to the provider",
    );
    assert!(connect.to_lowercase().contains("connect"), "{connect}");
    assert!(!connect.contains("network error"), "{connect}");
}

/// The apps write the sentence themselves, in the owner's language.
#[test]
fn every_failure_has_a_name_and_what_it_is_about() {
    for (raw, why, about) in [
        (
            "provider 'groq' has no API key (set $GROQ_API_KEY)",
            "no_key",
            "Groq",
        ),
        ("API error (HTTP 401): unauthorized", "bad_key", ""),
        ("API error (HTTP 402): {}", "no_credit", ""),
        (
            "API error (HTTP 404): not a valid model id",
            "no_such_model",
            "",
        ),
        ("network error: request timed out", "too_slow", ""),
        (
            "network error: could not connect to the provider",
            "offline",
            "",
        ),
        (
            "network error: could not connect to the server on this computer",
            "server_off",
            "",
        ),
        ("API error (HTTP 503): overloaded", "their_trouble", "503"),
        ("core: something else", "other", "something else"),
    ] {
        let said = explain(raw);
        assert_eq!((said.why, said.about.as_str()), (why, about), "{raw}");
    }
    let off =
        humanize_turn_error("network error: could not connect to the server on this computer");
    assert!(!off.contains("internet"), "{off}");
}

//! What a config that says nothing means, and what is refused.

use super::*;

#[test]
fn speech_is_disabled_by_default_with_bundled_whisper_and_kokoro() {
    let c = DeaconConfig::default();
    assert!(!c.speech.enabled);
    assert_eq!(c.speech.asr.model, "whisper");
    assert_eq!(c.speech.tts.model, "kokoro-en-v0_19");
    assert!(c.speech.asr.weights.is_empty()); // nothing downloads by default
    assert_eq!(c.speech.tts.format, "opus");
    assert_eq!(c.speech.vision.provider, "auto");
    assert!(c.speech.call.fast_model.is_empty());
}

#[test]
fn config_without_a_speech_section_fills_defaults() {
    // A config that predates speech still parses.
    let c: DeaconConfig = serde_json::from_str("{}").unwrap();
    assert!(!c.speech.enabled);
    assert_eq!(c.speech.models_dir, "tts-asr-local-models");
}

#[test]
fn constitution_is_on_by_default() {
    // The loader also forces it on when a file says false (its own tests).
    assert!(DeaconConfig::default().constitution.enabled);
    let c: DeaconConfig = serde_json::from_str("{}").unwrap();
    assert!(c.constitution.enabled);
}

#[test]
fn speech_round_trips() {
    let c = DeaconConfig::default();
    let json = serde_json::to_string(&c).unwrap();
    let back: DeaconConfig = serde_json::from_str(&json).unwrap();
    assert_eq!(back.speech.asr.model, c.speech.asr.model);
    assert_eq!(back.speech.call.fast_model, c.speech.call.fast_model);
}

#[test]
fn providers_default_empty_and_config_without_section_still_parses() {
    let c = DeaconConfig::default();
    assert!(c.providers.is_empty());
    assert!(c.agents_defaults.primary.is_none());
    let c: DeaconConfig = serde_json::from_str("{}").unwrap();
    assert!(c.providers.is_empty());
}

#[test]
fn providers_map_and_agents_defaults_round_trip() {
    let json = r#"{
        "providers": {
            "openrouter": { "kind": "openrouter", "api_key_env": "OPENROUTER_API_KEY",
                            "models": ["anthropic/claude-opus-4-8", "google/gemini-2.5-pro"] },
            "groq": { "kind": "groq", "api_key_env": "GROQ_API_KEY", "models": ["llama-3.3-70b"] }
        },
        "agents_defaults": {
            "primary": { "provider": "openrouter", "model": "anthropic/claude-opus-4-8" },
            "fallbacks": [ { "provider": "groq", "model": "llama-3.3-70b" } ]
        }
    }"#;
    let c: DeaconConfig = serde_json::from_str(json).unwrap();
    assert_eq!(c.providers.len(), 2);
    assert_eq!(c.providers["openrouter"].models.len(), 2);
    assert_eq!(c.providers["groq"].kind, ProviderKind::Groq);
    assert_eq!(
        c.agents_defaults.primary.as_ref().unwrap().provider,
        "openrouter"
    );
    assert_eq!(c.agents_defaults.fallbacks.len(), 1);
}

#[test]
fn unknown_key_in_provider_spec_is_rejected() {
    let json = r#"{ "providers": { "x": { "api_key_env": "K", "modelz": [] } } }"#;
    assert!(
        serde_json::from_str::<DeaconConfig>(json).is_err(),
        "deny_unknown_fields"
    );
}

/// `regent config set tools.deferred '["a","b"]'` coerced the brackets to a
/// STRING and this gate accepted it, so config.yaml ended up holding
/// `deferred: '["a","b"]'` — one nonsense entry instead of a list, and tool
/// deferral silently matched nothing. The CLI side is fixed (coerce now
/// parses JSON arrays); this pins the gate itself, which is the layer that
/// should have refused the write regardless of what the CLI sent.
#[test]
fn a_string_is_not_a_list_of_tool_names() {
    let yaml = "tools:\n  deferred: '[\"a\",\"b\"]'\n";
    assert!(
        serde_yaml::from_str::<DeaconConfig>(yaml).is_err(),
        "a scalar string must never deserialize into tools.deferred (Vec<String>)"
    );
}

#[test]
fn mom_groups_default_empty_and_round_trip() {
    assert!(DeaconConfig::default().mom.is_empty());
    let json = r#"{
        "mom": {
            "research": {
                "proposers": ["openrouter/anthropic/claude-opus-4-8", "groq/llama-3.3-70b"],
                "aggregator": "openrouter/google/gemini-2.5-pro",
                "max_proposers": 2
            }
        }
    }"#;
    let c: DeaconConfig = serde_json::from_str(json).unwrap();
    let g = &c.mom["research"];
    assert_eq!(g.proposers.len(), 2);
    assert_eq!(g.aggregator, "openrouter/google/gemini-2.5-pro");
    assert_eq!(g.max_proposers, 2);
}

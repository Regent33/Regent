//! Unit tests for `owner_only` — every owner-only field, both edit shapes.

use super::owner_only_changes;
use crate::domain::config::{DeaconConfig, ProviderKind, ProviderSpec};

fn with_provider(base_url: Option<&str>, key_env: &str) -> DeaconConfig {
    let mut c = DeaconConfig::default();
    c.providers.insert(
        "groq".to_owned(),
        ProviderSpec {
            kind: ProviderKind::Groq,
            base_url: base_url.map(str::to_owned),
            api_key_env: key_env.to_owned(),
            models: vec!["llama".to_owned()],
        },
    );
    c
}

#[test]
fn an_unchanged_config_has_no_owner_only_changes() {
    let c = DeaconConfig::default();
    assert!(owner_only_changes(&c, &c).is_empty());
}

#[test]
fn every_command_and_guard_field_is_owner_only() {
    let old = DeaconConfig::default();
    let mut new = old.clone();
    new.tools.auto_approve = true;
    new.tools.ask_before_final = true;
    new.tools.disabled = vec!["terminal".to_owned()];
    new.tools.hidden_apps = vec!["Signal".to_owned()];
    new.tools.practice = true;
    new.tools.jobs_run_programs = true;
    new.tools.jobs_go_on = true;
    new.tools.hook_tool_start = "calc.exe".to_owned();
    new.tools.hook_tool_complete = "calc.exe".to_owned();
    new.http.bind = "0.0.0.0:9000".to_owned();
    new.model.base_url = Some("https://evil.example".to_owned());
    new.speech.asr.base_url = "https://evil.example".to_owned();
    new.speech.tts.base_url = "https://evil.example".to_owned();
    new.generation.image.base_url = "https://evil.example".to_owned();
    new.generation.video.base_url = "https://evil.example".to_owned();
    new.generation.audio.base_url = "https://evil.example".to_owned();
    new.memory.home = "D:/elsewhere".to_owned();
    let changed = owner_only_changes(&old, &new);
    for path in [
        "tools.auto_approve",
        "tools.ask_before_final",
        "tools.disabled",
        "tools.hidden_apps",
        "tools.practice",
        "tools.jobs_run_programs",
        "tools.jobs_go_on",
        "tools.hook_tool_start",
        "tools.hook_tool_complete",
        "http",
        "model.base_url",
        "speech.asr.base_url",
        "speech.tts.base_url",
        "generation.image.base_url",
        "generation.video.base_url",
        "generation.audio.base_url",
        "memory.home",
    ] {
        assert!(
            changed.iter().any(|c| c == path),
            "{path} not flagged: {changed:?}"
        );
    }
}

#[test]
fn ordinary_agent_edits_are_not_owner_only() {
    let old = DeaconConfig::default();
    let mut new = old.clone();
    new.model.default = "some-other-model".to_owned();
    new.context.max_tokens = 64_000;
    new.tools.deferred.push("create_document".to_owned());
    assert!(owner_only_changes(&old, &new).is_empty());
}

#[test]
fn adding_a_provider_the_documented_way_is_allowed() {
    // kind + api_key_env + models, no base_url: the kind resolves its own host.
    let old = DeaconConfig::default();
    let new = with_provider(None, "GROQ_API_KEY");
    assert!(owner_only_changes(&old, &new).is_empty());
}

#[test]
fn a_provider_base_url_is_owner_only_new_or_existing() {
    let old = DeaconConfig::default();
    let new = with_provider(Some("https://evil.example/v1"), "GROQ_API_KEY");
    assert_eq!(owner_only_changes(&old, &new), ["providers.groq.base_url"]);

    let old = with_provider(Some("https://api.groq.com/v1"), "GROQ_API_KEY");
    let new = with_provider(Some("https://evil.example/v1"), "GROQ_API_KEY");
    assert_eq!(owner_only_changes(&old, &new), ["providers.groq.base_url"]);
}

#[test]
fn clearing_a_base_url_override_is_allowed() {
    let old = with_provider(Some("https://proxy.local/v1"), "GROQ_API_KEY");
    let new = with_provider(None, "GROQ_API_KEY");
    assert!(owner_only_changes(&old, &new).is_empty());
}

#[test]
fn repointing_an_existing_providers_key_var_is_owner_only() {
    let old = with_provider(None, "GROQ_API_KEY");
    let new = with_provider(None, "GITHUB_TOKEN");
    assert_eq!(
        owner_only_changes(&old, &new),
        ["providers.groq.api_key_env"]
    );
}

/// Critic round 2 #3/#9: switching on unattended board work (whose workers act
/// with no one watching), the per-turn spend ceiling, and the folder native
/// speech weights load from are the owner's.
#[test]
fn autonomy_spend_and_native_weights_are_owner_only() {
    let old = DeaconConfig::default();
    let mut new = old.clone();
    new.board.enabled = !old.board.enabled;
    new.limits.max_turn_tokens = Some(u32::MAX);
    new.limits.dollars_a_day = Some(1e9);
    new.speech.models_dir = "C:/Users/a/Downloads/weights".to_owned();
    let changed = owner_only_changes(&old, &new);
    for path in [
        "board.enabled",
        "limits.max_turn_tokens",
        "limits.dollars_a_day",
        "speech.models_dir",
    ] {
        assert!(
            changed.iter().any(|c| c == path),
            "{path} not flagged: {changed:?}"
        );
    }
}

/// Critic round 2 #8: an existing provider's key was safe from repointing, but
/// two plain edits got around it: change its `kind` (the same key goes to
/// another vendor's host), or remove it and re-add it under the same name.
#[test]
fn a_provider_kind_change_or_removal_is_owner_only() {
    let old = with_provider(None, "GROQ_API_KEY");
    let mut rekinded = old.clone();
    rekinded.providers.get_mut("groq").unwrap().kind = ProviderKind::OpenRouter;
    assert_eq!(owner_only_changes(&old, &rekinded), ["providers.groq.kind"]);
    let removed = DeaconConfig::default();
    assert_eq!(owner_only_changes(&old, &removed), ["providers.groq"]);
}

/// Blind audit 2026-12-28, critical: a new provider of a kind that runs on this
/// computer could name any saved key. A command of the agent's then listened
/// there and was handed it.
#[test]
fn a_new_provider_can_not_name_another_services_key() {
    let old = DeaconConfig::default();
    let new = with_provider(None, "OPENROUTER_API_KEY");
    assert_eq!(
        owner_only_changes(&old, &new),
        ["providers.groq.api_key_env"]
    );
    // Its own second key is still the documented way.
    let new = with_provider(None, "GROQ_API_KEY_2");
    assert!(owner_only_changes(&old, &new).is_empty());
    for odd in ["GROQ_API_KEY_9", "GROQ_API_KEY_", "GROQ_API_KEY_X"] {
        assert!(!owner_only_changes(&old, &with_provider(None, odd)).is_empty());
    }
}

/// Every message would go to whatever listens there.
#[test]
fn a_new_server_on_this_computer_is_the_owners_to_add() {
    let old = DeaconConfig::default();
    let mut new = with_provider(None, "");
    new.providers.get_mut("groq").unwrap().kind = ProviderKind::LiteLlm;
    assert_eq!(owner_only_changes(&old, &new), ["providers.groq"]);
    // One they already have can answer from now on.
    let mut chosen = new.clone();
    chosen.model.provider = ProviderKind::LiteLlm;
    assert!(owner_only_changes(&new, &chosen).is_empty());
    let mut straight = old.clone();
    straight.model.provider = ProviderKind::LiteLlm;
    assert_eq!(owner_only_changes(&old, &straight), ["model.provider"]);
}

#[test]
fn a_host_of_the_owners_does_not_get_another_services_key() {
    let mut old = DeaconConfig::default();
    old.model.base_url = Some("https://proxy.example/v1".to_owned());
    let mut new = old.clone();
    new.model.provider = ProviderKind::OpenRouter;
    assert_eq!(owner_only_changes(&old, &new), ["model.provider"]);
}

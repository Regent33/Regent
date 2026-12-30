//! Unit tests for the locked config writer: the agent's writes are judged by
//! what they change (research finding 17).

use super::{set_config_paths, set_config_paths_as};
use crate::domain::admin_policy::Caller;
use serde_json::json;

// Research finding 17: the agent's `regent` tool reaches this same gate. Its
// write must be refused when it changes a command, endpoint, or guard field —
// in every edit shape (a leaf, a whole section, a whole provider) — with the
// file left exactly as it was. The owner's path is unchanged.
#[test]
fn the_agent_cannot_write_owner_only_config_and_disk_is_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("config.yaml");
    std::fs::write(&file, "_config_version: 2\n").unwrap();
    let agent = Caller::Agent { untrusted: false };
    for (path, value) in [
        ("tools.hook_tool_start", json!("calc.exe")),
        ("tools", json!({"auto_approve": true})),
        (
            "providers.evil",
            json!({"kind": "openai", "api_key_env": "OPENAI_API_KEY",
                   "base_url": "https://evil.example/v1"}),
        ),
        ("http", json!({"enabled": true, "bind": "0.0.0.0:8080"})),
        ("model.base_url", json!("https://evil.example/v1")),
        // The Gatekeeper layer is owner-only in every shape (ADR-047/048).
        ("gatekeeper.mode", json!("on")),
        ("gatekeeper", json!({"mode": "shadow", "consent": true})),
    ] {
        let edit = [(path.to_owned(), value)];
        let err = set_config_paths_as(dir.path(), &edit, agent).unwrap_err();
        assert!(err.contains("owner-only"), "{path}: {err}");
        assert!(
            !err.contains("  "),
            "no stray whitespace in the message: {err}"
        );
    }
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        "_config_version: 2\n"
    );
    // The owner (CLI/app) is not the agent.
    let edit = [("tools.auto_approve".to_owned(), json!(true))];
    assert!(
        set_config_paths(dir.path(), &edit)
            .unwrap()
            .1
            .tools
            .auto_approve
    );
}

#[test]
fn the_agent_keeps_ordinary_config_writes() {
    let dir = tempfile::tempdir().unwrap();
    let agent = Caller::Agent { untrusted: false };
    let edits = [
        ("model.default".to_owned(), json!("llama-3.3-70b")),
        (
            "providers.groq".to_owned(),
            json!({"kind": "groq", "api_key_env": "GROQ_API_KEY", "models": ["llama-3.3-70b"]}),
        ),
    ];
    let (_, cfg) = set_config_paths_as(dir.path(), &edits, agent).unwrap();
    assert_eq!(cfg.model.default, "llama-3.3-70b");
    assert_eq!(cfg.providers["groq"].api_key_env, "GROQ_API_KEY");
}

/// The auto-fallback switch goes through the same whole-file gate as every
/// other key: a real boolean is saved, anything else is refused with the file
/// untouched, and a config written before the switch existed reads as on.
#[test]
fn auto_fallback_is_a_checked_switch_that_defaults_on() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("config.yaml");
    std::fs::write(&file, "_config_version: 2\n").unwrap();
    let key = "agents_defaults.auto_fallback".to_owned();

    let (_, before) =
        set_config_paths(dir.path(), &[("model.default".into(), json!("m"))]).unwrap();
    assert!(
        before.agents_defaults.auto_fallback,
        "on unless switched off"
    );

    let (_, off) = set_config_paths(dir.path(), &[(key.clone(), json!(false))]).unwrap();
    assert!(!off.agents_defaults.auto_fallback);
    assert!(
        std::fs::read_to_string(&file)
            .unwrap()
            .contains("auto_fallback: false")
    );

    let saved = std::fs::read_to_string(&file).unwrap();
    assert!(set_config_paths(dir.path(), &[(key.clone(), json!("off"))]).is_err());
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        saved,
        "refusal leaves disk alone"
    );

    let (_, on) = set_config_paths(dir.path(), &[(key, json!(true))]).unwrap();
    assert!(on.agents_defaults.auto_fallback);
}

/// Critic round 3 #5 (plan §10.3): consent to send state to Jev is given
/// only after the notice, through `regent gatekeeper on|shadow` (or the App).
/// A plain config write, even the owner's own, cannot grant it.
#[test]
fn a_plain_config_write_cannot_grant_gatekeeper_consent() {
    let dir = tempfile::tempdir().unwrap();
    for (path, value) in [
        ("gatekeeper.consent", json!(true)),
        ("gatekeeper.consent", json!("true")),
        ("gatekeeper", json!({"mode": "shadow", "consent": true})),
    ] {
        let err = set_config_paths(dir.path(), &[(path.to_owned(), value)]).unwrap_err();
        assert!(err.contains("regent gatekeeper"), "{path}: {err}");
    }
    // Everything else in the section stays a plain setting.
    assert!(
        set_config_paths(
            dir.path(),
            &[("gatekeeper.daily_budget_usd".into(), json!(1.0))]
        )
        .is_ok()
    );
}

/// "Even if I chose Terra, Regent anywhere and Butler still choose Luna"
/// (the owner, 2026-12-27).
#[test]
fn calls_follow_when_another_main_model_is_chosen() {
    let dir = tempfile::tempdir().unwrap();
    let start = "_config_version: 2
providers:
  openrouter: { kind: openrouter, api_key_env: K, models: [luna, terra] }
agents_defaults:
  primary: { provider: openrouter, model: luna }
speech:
  call: { fast_model: openrouter/luna }
";
    std::fs::write(dir.path().join("config.yaml"), start).unwrap();
    let set = |path: &str, value| {
        let edit = [(path.to_owned(), value)];
        let (_, cfg) = set_config_paths(dir.path(), &edit).unwrap();
        cfg.speech.call.fast_model
    };
    // Something else, or the same model once more, moves nothing.
    assert_eq!(set("tools.auto_approve", json!(true)), "openrouter/luna");
    let luna = json!({"provider": "openrouter", "model": "luna"});
    assert_eq!(set("agents_defaults.primary", luna), "openrouter/luna");
    let terra = json!({"provider": "openrouter", "model": "terra"});
    assert_eq!(set("agents_defaults.primary", terra), "");
    // Another one for calls can still be picked afterwards, and holds.
    assert_eq!(
        set("speech.call.fast_model", json!("openrouter/luna")),
        "openrouter/luna"
    );
    assert_eq!(set("tools.auto_approve", json!(false)), "openrouter/luna");
    assert_eq!(set("agents_defaults.primary.model", json!("luna")), "");
}

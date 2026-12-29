//! Unit tests for `gatekeeper.set`'s edit rules (the pure part).

use super::edited;
use crate::domain::config::GatekeeperConfig;
use regent_gatekeeper::{BackendId, Mode};
use serde_json::json;

#[test]
fn mode_consent_and_budget_edit_in_one_call() {
    let next = edited(
        &GatekeeperConfig::default(),
        &json!({"mode": "shadow", "consent": true, "daily_budget_usd": 1.25}),
    )
    .unwrap();
    assert_eq!(
        (next.mode, next.consent, next.daily_budget_usd),
        (Mode::Shadow, true, 1.25)
    );
    assert!(next.validate().is_ok());
}

#[test]
fn the_route_can_swap_drop_and_keep_the_standby() {
    let base = GatekeeperConfig::default();
    let swapped = edited(
        &base,
        &json!({"primary": "typesafe", "standby": "openrouter"}),
    )
    .unwrap();
    assert_eq!(swapped.backends[0].kind, BackendId::TypeSafe);
    let solo = edited(&base, &json!({"primary": "typesafe", "standby": "none"})).unwrap();
    assert_eq!(solo.backends.len(), 1);
    // No standby given: the current one stays.
    let kept = edited(&base, &json!({"primary": "openrouter"})).unwrap();
    assert_eq!(kept.backends[1].kind, BackendId::TypeSafe);
}

#[test]
fn a_backends_model_and_base_url_edit_in_place() {
    let base = GatekeeperConfig::default();
    let next = edited(
        &base,
        &json!({"model": {"backend": "typesafe", "value": " jev-1.13.1 "},
                "base_url": {"backend": "openrouter", "value": "https://proxy.example/v1"}}),
    )
    .unwrap();
    assert_eq!(next.backends[1].model, "jev-1.13.1");
    assert_eq!(next.backends[0].base_url, "https://proxy.example/v1");
    let reset = edited(
        &next,
        &json!({"base_url": {"backend": "openrouter", "value": "default"}}),
    )
    .unwrap();
    assert_eq!(reset.backends[0].base_url, "");
}

#[test]
fn bad_edits_are_refused_with_a_reason() {
    let base = GatekeeperConfig::default();
    for bad in [
        json!({"mode": "maybe"}),
        json!({"consent": "yes"}),
        json!({"primary": "jevcloud"}),
        json!({"primary": "typesafe", "standby": "typesafe"}),
        json!({"model": {"backend": "typesafe"}}),
        json!({"daily_budget_usd": "lots"}),
    ] {
        assert!(edited(&base, &bad).is_err(), "{bad} was accepted");
    }
    let solo = edited(&base, &json!({"primary": "openrouter", "standby": "none"})).unwrap();
    let err = edited(
        &solo,
        &json!({"model": {"backend": "typesafe", "value": "x"}}),
    )
    .unwrap_err();
    assert!(err.contains("not in the chain"), "{err}");
}

/// Critic round 1: a second deacon must not undo the first one's write. The
/// CLI's deacon turned shadow + consent on; the App's deacon (whose snapshot
/// still says off) then changes a model. The edit is made against the file,
/// so mode and consent survive.
#[test]
fn an_edit_is_made_against_the_file_not_a_stale_snapshot() {
    use super::gatekeeper_edit;
    use crate::domain::admin_policy::Caller;
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("config.yaml"), "_config_version: 3\n").unwrap();
    // "The CLI's deacon": turn it on.
    gatekeeper_edit(
        dir.path(),
        Caller::Owner,
        &json!({"mode": "shadow", "consent": true}),
    )
    .unwrap();
    // "The App's deacon": a model edit, from its own process.
    let cfg = gatekeeper_edit(
        dir.path(),
        Caller::Owner,
        &json!({"model": {"backend": "typesafe", "value": "jev-1.13.1"}}),
    )
    .unwrap();
    assert_eq!(
        (cfg.gatekeeper.mode, cfg.gatekeeper.consent),
        (Mode::Shadow, true)
    );
    assert_eq!(cfg.gatekeeper.backends[1].model, "jev-1.13.1");
    let disk = std::fs::read_to_string(dir.path().join("config.yaml")).unwrap();
    assert!(
        disk.contains("mode: shadow") && disk.contains("consent: true"),
        "{disk}"
    );
}

/// Critic round 1: making the standby the primary swaps the two, instead of
/// "primary typesafe, standby typesafe" being refused.
#[test]
fn promoting_the_standby_swaps_the_routes() {
    let next = edited(
        &GatekeeperConfig::default(),
        &json!({"primary": "typesafe"}),
    )
    .unwrap();
    let kinds: Vec<_> = next.backends.iter().map(|b| b.kind).collect();
    assert_eq!(kinds, [BackendId::TypeSafe, BackendId::OpenRouter]);
    assert!(next.validate().is_ok());
}

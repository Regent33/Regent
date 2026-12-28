//! Unit tests for the `gatekeeper:` config section.

use super::{GatekeeperConfig, is_https_or_loopback};
use crate::domain::config::{DeaconConfig, owner_only_changes};
use regent_gatekeeper::{BackendId, Mode};

#[test]
fn off_by_default_with_openrouter_first_and_pinned_models() {
    let c = DeaconConfig::default().gatekeeper;
    assert_eq!(c.mode, Mode::Off);
    assert!(!c.consent);
    assert_eq!(c.backends[0].kind, BackendId::OpenRouter);
    assert_eq!(c.backends[0].model, "typesafe/jev-1.13");
    assert_eq!(c.backends[0].api_key_env, "GATEKEEPER_OPENROUTER_API_KEY");
    assert_eq!(c.backends[1].kind, BackendId::TypeSafe);
    assert_eq!(c.backends[1].model, "jev-1.13.0");
    assert_eq!(c.daily_budget_usd, 0.50);
    assert!(c.validate().is_ok() && c.warnings().is_empty());
}

#[test]
fn a_config_without_the_section_loads_off() {
    let c: DeaconConfig = serde_yaml::from_str("_config_version: 2\n").unwrap();
    assert_eq!(c.gatekeeper, GatekeeperConfig::default());
}

/// Older deacons refuse unknown keys. An untouched section is not written, so
/// a config saved by this build still loads on one without the Gatekeeper layer.
#[test]
fn untouched_defaults_are_not_written_and_a_change_round_trips() {
    let yaml = serde_yaml::to_string(&DeaconConfig::default()).unwrap();
    assert!(!yaml.contains("gatekeeper"), "{yaml}");

    let mut c = DeaconConfig::default();
    c.gatekeeper.mode = Mode::Shadow;
    c.gatekeeper.consent = true;
    let yaml = serde_yaml::to_string(&c).unwrap();
    assert!(yaml.contains("gatekeeper:"));
    let back: DeaconConfig = serde_yaml::from_str(&yaml).unwrap();
    assert_eq!(back.gatekeeper, c.gatekeeper);
}

#[test]
fn unknown_keys_and_backend_kinds_are_rejected() {
    assert!(serde_yaml::from_str::<DeaconConfig>("gatekeeper:\n  mdoe: on\n").is_err());
    let bad_kind = "gatekeeper:\n  backends:\n    - {kind: jevcloud, model: m, api_key_env: K}\n";
    assert!(serde_yaml::from_str::<DeaconConfig>(bad_kind).is_err());
}

#[test]
fn any_mode_but_off_needs_consent() {
    let mut c = GatekeeperConfig {
        mode: Mode::Shadow,
        ..Default::default()
    };
    assert!(c.validate().unwrap_err().contains("consent"));
    c.mode = Mode::On;
    assert!(c.validate().is_err());
    c.consent = true;
    assert!(c.validate().is_ok());
}

#[test]
fn backends_urls_budget_and_limits_are_checked() {
    let ok = GatekeeperConfig::default();
    let with = |f: &dyn Fn(&mut GatekeeperConfig)| {
        let mut c = ok.clone();
        f(&mut c);
        c.validate()
    };
    assert!(
        with(&|c| c.backends[1].kind = BackendId::OpenRouter).is_err(),
        "same kind twice"
    );
    assert!(
        with(&|c| c.backends.push(c.backends[0].clone())).is_err(),
        "three backends"
    );
    assert!(with(&|c| c.backends[0].model = " ".into()).is_err());
    assert!(with(&|c| c.backends[0].api_key_env = "sk-or-v1-a-real-key".into()).is_err());
    assert!(with(&|c| c.backends[0].base_url = "http://evil.example/v1".into()).is_err());
    assert!(with(&|c| c.backends[0].base_url = "https://proxy.example/v1".into()).is_ok());
    assert!(with(&|c| c.daily_budget_usd = -1.0).is_err());
    assert!(with(&|c| c.daily_budget_usd = f64::NAN).is_err());
    assert!(with(&|c| c.rate_limit_per_min = 0).is_err());
    assert!(with(&|c| c.retention_days = 0).is_err());
    assert!(
        with(&|c| c.backends.clear()).is_ok(),
        "no backends = nothing to call"
    );
}

#[test]
fn only_https_or_loopback_may_carry_a_key() {
    for url in [
        "https://openrouter.ai/api/v1",
        "http://localhost:8080/v1",
        "http://127.0.0.1/v1",
        "http://[::1]:9000",
    ] {
        assert!(is_https_or_loopback(url), "{url}");
    }
    for url in [
        "http://evil.example/v1",
        "http://localhost@evil.example/v1",
        "http://localhost.evil.example/v1",
        "ftp://localhost/v1",
        "https://",
        "file:///etc/passwd",
        "http://127.0.0.1.evil.example",
    ] {
        assert!(!is_https_or_loopback(url), "{url}");
    }
}

#[test]
fn each_route_offers_its_pinned_default_first() {
    for kind in [BackendId::OpenRouter, BackendId::TypeSafe] {
        let options = super::model_options(kind);
        assert_eq!(options[0], super::default_backend(kind).model, "{kind:?}");
        // Every other option is an alias the config warns about.
        for alias in &options[1..] {
            let mut c = GatekeeperConfig::default();
            c.backends.retain(|b| b.kind == kind);
            c.backends[0].model = (*alias).to_owned();
            assert_eq!(c.warnings().len(), 1, "{alias} should warn");
        }
    }
}

#[test]
fn alias_models_are_warned_about_not_refused() {
    let mut c = GatekeeperConfig::default();
    c.backends[0].model = "~typesafe/jev-latest".into();
    assert!(c.validate().is_ok());
    assert_eq!(c.warnings().len(), 1);
}

#[test]
fn every_gatekeeper_change_is_owner_only() {
    let old = DeaconConfig::default();
    let mut new = old.clone();
    new.gatekeeper.consent = true;
    assert_eq!(owner_only_changes(&old, &new), ["gatekeeper"]);
}

#[test]
fn a_route_change_keeps_each_backends_settings_and_fills_new_ones() {
    let mut c = GatekeeperConfig::default();
    c.backends[1].base_url = "https://proxy.example/v1".into();
    let swapped = c
        .with_route(BackendId::TypeSafe, Some(BackendId::OpenRouter))
        .unwrap();
    assert_eq!(swapped.backends[0].kind, BackendId::TypeSafe);
    assert_eq!(
        swapped.backends[0].base_url, "https://proxy.example/v1",
        "kept"
    );
    assert_eq!(swapped.backends[1].kind, BackendId::OpenRouter);

    let solo = c.with_route(BackendId::OpenRouter, None).unwrap();
    assert_eq!(solo.backends.len(), 1);
    let back = solo
        .with_route(BackendId::OpenRouter, Some(BackendId::TypeSafe))
        .unwrap();
    assert_eq!(
        back.backends[1],
        super::default_backend(BackendId::TypeSafe),
        "fresh defaults"
    );

    assert!(
        c.with_route(BackendId::TypeSafe, Some(BackendId::TypeSafe))
            .is_err()
    );
}

// Turn setup's own switch: whatever the section says, and never written while
// untouched. Calls are a separate yes.
#[test]
fn turn_setup_follows_the_section_and_stays_out_of_the_file() {
    let mut c = GatekeeperConfig::default();
    assert_eq!(c.decisions.turn_setup.deadline_ms, 450);
    assert!(!c.decisions.turn_setup.calls, "calls are opt-in");
    let yaml = serde_yaml::to_string(&c).unwrap();
    assert!(!yaml.contains("decisions"), "{yaml}");
    // The section's mode is the ceiling.
    assert_eq!(c.decisions.turn_setup_mode(Mode::Off), Mode::Off);
    assert_eq!(c.decisions.turn_setup_mode(Mode::Shadow), Mode::Shadow);
    assert_eq!(c.decisions.turn_setup_mode(Mode::On), Mode::On);
    c.decisions.turn_setup.calls = true;
    let yaml = serde_yaml::to_string(&c).unwrap();
    let back: GatekeeperConfig = serde_yaml::from_str(&yaml).unwrap();
    assert!(back.decisions.turn_setup.calls);
}

#[test]
fn odd_deadlines_and_unknown_decisions_are_refused() {
    let mut c = GatekeeperConfig::default();
    c.decisions.turn_setup.deadline_ms = 9_000;
    assert!(c.validate().unwrap_err().contains("deadline_ms"));
    c.decisions.turn_setup.deadline_ms = 450;
    assert!(c.validate().is_ok());
    let unknown = "decisions:\n  caution:\n    mode: on\n";
    assert!(
        serde_yaml::from_str::<GatekeeperConfig>(unknown).is_err(),
        "no switch for a check that does not exist"
    );
}

// Part B: the first decision allowed to act. Shadow until the owner says
// `on`, still under the section's ceiling.
#[test]
fn superpowers_switch_defaults_to_shadow_and_allows_on_under_the_ceiling() {
    let mut c = GatekeeperConfig::default();
    assert_eq!(c.decisions.superpowers.mode, Mode::Shadow);
    assert_eq!(c.decisions.superpowers_mode(Mode::On), Mode::Shadow);
    c.decisions.superpowers.mode = Mode::On;
    assert!(c.validate().is_ok(), "on is allowed for superpowers");
    assert_eq!(c.decisions.superpowers_mode(Mode::On), Mode::On);
    assert_eq!(c.decisions.superpowers_mode(Mode::Shadow), Mode::Shadow);
    assert_eq!(c.decisions.superpowers_mode(Mode::Off), Mode::Off);
    let yaml = serde_yaml::to_string(&c).unwrap();
    assert!(yaml.contains("superpowers"), "{yaml}");
    let back: GatekeeperConfig = serde_yaml::from_str(&yaml).unwrap();
    assert_eq!(back.decisions.superpowers.mode, Mode::On);
}

#[test]
fn superpowers_on_is_parsed_and_an_unknown_field_fails() {
    let on = "decisions:\n  superpowers:\n    mode: on\n";
    let c: GatekeeperConfig = serde_yaml::from_str(on).unwrap();
    assert_eq!(c.decisions.superpowers.mode, Mode::On);
    let bad = "decisions:\n  superpowers:\n    mdoe: on\n";
    assert!(serde_yaml::from_str::<GatekeeperConfig>(bad).is_err());
}

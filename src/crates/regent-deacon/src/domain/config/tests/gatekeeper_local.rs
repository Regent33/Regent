//! Unit tests for a Gatekeeper route on this computer.

use super::{GatekeeperConfig, default_backend};
use crate::domain::config::DeaconConfig;
use regent_gatekeeper::{BackendId, Mode};

/// A model on this computer: nothing leaves, so there is nothing to agree to.
/// One online route beside it, and the notice is needed again.
#[test]
fn a_route_on_this_computer_needs_no_consent_until_an_online_one_joins() {
    let mut c = GatekeeperConfig::default()
        .with_route(BackendId::Local, None)
        .unwrap();
    c.mode = Mode::On;
    assert!(c.stays_here() && c.may_ask() && !c.consent);
    assert_eq!(c.validate(), Ok(()), "a model may still be missing");
    let both = c
        .with_route(BackendId::Local, Some(BackendId::OpenRouter))
        .unwrap();
    assert!(!both.stays_here());
    assert!(both.validate().unwrap_err().contains("consent"));
}

#[test]
fn a_local_route_names_only_this_computer() {
    let with = |url: &str| {
        let mut route = default_backend(BackendId::Local);
        route.base_url = url.to_owned();
        let c = GatekeeperConfig {
            backends: vec![route],
            ..GatekeeperConfig::default()
        };
        c.validate()
    };
    for here in [
        "",
        "http://localhost:1234/v1",
        "http://127.0.0.1:8080",
        "http://[::1]:11434/v1",
    ] {
        assert_eq!(with(here), Ok(()), "{here}");
    }
    for elsewhere in [
        "https://api.example.com/v1",
        "http://192.168.1.20:11434/v1",
        "http://localhost.evil.example/v1",
        "http://localhost@evil.example/v1",
        "localhost:11434",
    ] {
        assert!(with(elsewhere).is_err(), "{elsewhere}");
    }
}

#[test]
fn a_local_route_is_written_without_a_key_and_read_back() {
    let mut c = DeaconConfig::default();
    c.gatekeeper = c.gatekeeper.with_route(BackendId::Local, None).unwrap();
    c.gatekeeper.backends[0].model = "qwen3:1.7b".into();
    let yaml = serde_yaml::to_string(&c).unwrap();
    assert!(
        yaml.contains("kind: local") && !yaml.contains("api_key_env"),
        "{yaml}"
    );
    let back: DeaconConfig = serde_yaml::from_str(&yaml).unwrap();
    assert_eq!(back.gatekeeper, c.gatekeeper);
}

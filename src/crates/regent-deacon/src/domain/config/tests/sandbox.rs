//! The `sandbox:` section (Part H): on by default, owner-only, and a typo in
//! it is refused rather than silently dropping a rule.

use crate::domain::config::{DeaconConfig, owner_only_changes};

#[test]
fn the_sandbox_is_on_by_default_and_not_written_until_changed() {
    let c = DeaconConfig::default();
    assert!(c.sandbox.enabled && c.sandbox.vm);
    assert!(c.sandbox.allow_domains.is_empty());
    // Older builds refuse unknown keys: an untouched section stays unwritten.
    let yaml = serde_yaml::to_string(&c).unwrap();
    assert!(!yaml.contains("sandbox"), "{yaml}");
}

#[test]
fn the_sandbox_section_round_trips() {
    let yaml = "sandbox:\n  enabled: false\n  allow_domains: [crates.io, .npmjs.org]\n";
    let c: DeaconConfig = serde_yaml::from_str(yaml).unwrap();
    assert!(!c.sandbox.enabled);
    assert_eq!(c.sandbox.allow_domains, ["crates.io", ".npmjs.org"]);
    let back: DeaconConfig = serde_yaml::from_str(&serde_yaml::to_string(&c).unwrap()).unwrap();
    assert_eq!(back.sandbox, c.sandbox);
}

/// `deny_reads` for `deny_read` must not quietly drop the owner's rule.
#[test]
fn a_typo_in_the_sandbox_section_is_refused() {
    let yaml = "sandbox:\n  deny_reads: ['~/private']\n";
    assert!(serde_yaml::from_str::<DeaconConfig>(yaml).is_err());
}

/// The agent may not switch off its own sandbox or widen its own network.
#[test]
fn every_sandbox_change_is_owner_only() {
    let old = DeaconConfig::default();
    let mut off = old.clone();
    off.sandbox.enabled = false;
    assert_eq!(owner_only_changes(&old, &off), ["sandbox"]);
    let mut wider = old.clone();
    wider.sandbox.allow_domains.push("evil.example".to_owned());
    assert_eq!(owner_only_changes(&old, &wider), ["sandbox"]);
}

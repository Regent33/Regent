//! Unit tests for the deacon's Gatekeeper runtime.

use super::GatekeeperRuntime;
use crate::domain::config::GatekeeperConfig;
use async_trait::async_trait;
use regent_gatekeeper::{BackendId, HttpError, HttpReply, JsonHttp, Mode};
use regent_store::{GatekeeperDecisionRow, Store};
use serde_json::Value;
use std::sync::Arc;
use std::time::Duration;

/// Never called in these tests: nothing is on and nothing is probed.
struct NoHttp;

#[async_trait]
impl JsonHttp for NoHttp {
    async fn post_json(
        &self,
        _: &str,
        _: &str,
        _: &Value,
        _: Duration,
    ) -> Result<HttpReply, HttpError> {
        panic!("no request may leave in these tests");
    }
}

fn runtime(cfg: &GatekeeperConfig, store: Arc<Store>) -> GatekeeperRuntime {
    GatekeeperRuntime::new(cfg, store, Arc::new(NoHttp))
}

#[test]
fn defaults_build_an_off_layer_with_both_routes() {
    let rt = runtime(
        &GatekeeperConfig::default(),
        Arc::new(Store::open_in_memory().unwrap()),
    );
    let s = rt.gatekeeper().status();
    assert_eq!(s.mode, Mode::Off);
    let ids: Vec<_> = s.backends.iter().map(|b| b.id).collect();
    assert_eq!(ids, [BackendId::OpenRouter, BackendId::TypeSafe]);
    assert_eq!(s.daily_budget_usd, 0.50);
}

#[test]
fn todays_spend_is_read_back_so_a_restart_keeps_the_cap() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    let row = GatekeeperDecisionRow {
        kind: "test".into(),
        mode: "shadow".into(),
        question_set_version: "t@1".into(),
        state_sha256: "00".into(),
        cost_usd: 0.40,
        ..Default::default()
    };
    store.record_gatekeeper_decision(&row).unwrap();
    let rt = runtime(&GatekeeperConfig::default(), store);
    assert!((rt.gatekeeper().status().spent_today_usd - 0.40).abs() < 1e-9);
}

/// A hand edit can bypass `config.set`'s validation; the layer then runs off
/// with no routes rather than trusting it.
#[test]
fn an_invalid_section_runs_off_with_no_routes() {
    let cfg = GatekeeperConfig {
        mode: Mode::On,
        consent: false,
        ..Default::default()
    };
    let rt = runtime(&cfg, Arc::new(Store::open_in_memory().unwrap()));
    let s = rt.gatekeeper().status();
    assert_eq!(s.mode, Mode::Off);
    assert!(s.backends.is_empty());
}

#[test]
fn a_config_change_applies_live() {
    let rt = runtime(
        &GatekeeperConfig::default(),
        Arc::new(Store::open_in_memory().unwrap()),
    );
    let on = GatekeeperConfig {
        mode: Mode::Shadow,
        consent: true,
        daily_budget_usd: 1.0,
        ..Default::default()
    };
    let on = on.with_route(BackendId::TypeSafe, None).unwrap();
    rt.apply(&on);
    let s = rt.gatekeeper().status();
    assert_eq!(
        (s.mode, s.consent, s.daily_budget_usd),
        (Mode::Shadow, true, 1.0)
    );
    assert_eq!(s.backends.len(), 1);
    assert_eq!(s.backends[0].id, BackendId::TypeSafe);
}

/// The budget reads the shared ledger before each call, so spend recorded by
/// another process after this one booted still counts.
#[test]
fn spend_recorded_after_boot_by_another_process_is_seen() {
    use regent_gatekeeper::LedgerSink;
    let store = Arc::new(Store::open_in_memory().unwrap());
    let ledger = crate::infra::gatekeeper_ledger::StoreLedger::new(Arc::clone(&store), 30);
    assert_eq!(ledger.spent_today(), Some(0.0));
    let row = GatekeeperDecisionRow {
        kind: "test".into(),
        mode: "shadow".into(),
        question_set_version: "t@1".into(),
        state_sha256: "00".into(),
        cost_usd: 0.25,
        ..Default::default()
    };
    store.record_gatekeeper_decision(&row).unwrap();
    assert!((ledger.spent_today().unwrap() - 0.25).abs() < 1e-9);
}

/// Critic round 1: retention runs while the deacon is up (once per local
/// day, as decisions are written) and right away when it changes - not only
/// at boot. A 0-day retention makes every existing row old enough to purge.
#[test]
fn retention_purges_while_running_once_a_day() {
    use crate::infra::gatekeeper_ledger::StoreLedger;
    let store = Arc::new(Store::open_in_memory().unwrap());
    let row = || GatekeeperDecisionRow {
        kind: "test".into(),
        mode: "shadow".into(),
        question_set_version: "t@1".into(),
        state_sha256: "00".into(),
        ..Default::default()
    };
    let ledger = StoreLedger::new(Arc::clone(&store), 30);
    store.record_gatekeeper_decision(&row()).unwrap();
    ledger.purge_if_due();
    assert_eq!(
        store.gatekeeper_decisions(10).unwrap().len(),
        1,
        "inside 30 days"
    );

    std::thread::sleep(std::time::Duration::from_millis(5));
    ledger.set_retention(0); // a change purges at once
    assert_eq!(store.gatekeeper_decisions(10).unwrap().len(), 0);

    store.record_gatekeeper_decision(&row()).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(5));
    ledger.purge_if_due(); // already purged today
    assert_eq!(
        store.gatekeeper_decisions(10).unwrap().len(),
        1,
        "once a day"
    );
}

/// Bumps a file's mtime past the last one seen, so the test never depends on
/// the filesystem's timestamp resolution.
fn rewrite(file: &std::path::Path, yaml: &str, step: u64) {
    std::fs::write(file, yaml).unwrap();
    let later = std::time::SystemTime::now() + Duration::from_secs(step);
    std::fs::File::options()
        .write(true)
        .open(file)
        .unwrap()
        .set_modified(later)
        .unwrap();
}

/// Critic round 2 #7: the App's deacon and the CLI's are separate processes.
/// `regent gatekeeper off` in the CLI rewrites config.yaml; the App's running
/// layer must follow it, not keep sending until a restart.
#[test]
fn a_mode_written_by_another_process_reaches_this_one() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("config.yaml");
    let on = "gatekeeper:\n  mode: shadow\n  consent: true\n";
    rewrite(&file, on, 1);
    let cfg: crate::domain::config::DeaconConfig = serde_yaml::from_str(on).unwrap();
    let rt = runtime(&cfg.gatekeeper, Arc::new(Store::open_in_memory().unwrap()))
        .with_config_file(file.clone());
    assert_eq!(rt.gatekeeper().status().mode, Mode::Shadow);

    // The other process turned it off; a default section is not written.
    rewrite(&file, "model:\n  default: x\n", 2);
    assert_eq!(rt.gatekeeper().status().mode, Mode::Off);
    assert_eq!(rt.config().mode, Mode::Off);

    // A file that no longer parses leaves the layer off: nothing leaves the
    // machine while the owner's intent is unclear.
    rewrite(&file, on, 3);
    assert_eq!(rt.gatekeeper().status().mode, Mode::Shadow);
    rewrite(&file, "gatekeeper: [not, a, section\n", 4);
    assert_eq!(rt.gatekeeper().status().mode, Mode::Off);
}

/// Critic round 3 #9: an invalid section builds no routes, and a later valid
/// one with the same routes did not rebuild them, so every test said "not a
/// configured route" until a restart.
#[test]
fn routes_come_back_when_an_invalid_section_is_fixed() {
    let broken = GatekeeperConfig {
        daily_budget_usd: 200.0, // over the cap: fails validation
        ..GatekeeperConfig::default()
    };
    let rt = runtime(&broken, Arc::new(Store::open_in_memory().unwrap()));
    assert!(rt.gatekeeper().status().backends.is_empty());
    rt.apply(&GatekeeperConfig::default());
    assert_eq!(rt.gatekeeper().status().backends.len(), 2);
}

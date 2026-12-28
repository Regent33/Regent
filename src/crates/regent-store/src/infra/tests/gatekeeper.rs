//! Gatekeeper-layer ledger: round trip, today's numbers, retention, upgrade.

use crate::domain::gatekeeper_entities::GatekeeperDecisionRow;
use crate::infra::db::{Store, now_epoch};

fn answered(latency_ms: i64, cost_usd: f64) -> GatekeeperDecisionRow {
    GatekeeperDecisionRow {
        kind: "test".into(),
        mode: "shadow".into(),
        backend: Some("openrouter".into()),
        model_requested: Some("typesafe/jev-1.13".into()),
        model_answered: Some("jev-1.13.0".into()),
        question_set_version: "test@1".into(),
        state_sha256: "ab".repeat(32),
        state_bytes: 42,
        state_fields: r#"["user_message"]"#.into(),
        answers_json: Some(r#"{"x":{"type":"noul","noul":0.9}}"#.into()),
        latency_ms,
        input_tokens: 400,
        cost_usd,
        ..Default::default()
    }
}

fn fallback(reason: &str) -> GatekeeperDecisionRow {
    GatekeeperDecisionRow {
        kind: "test".into(),
        mode: "shadow".into(),
        question_set_version: "test@1".into(),
        state_sha256: "cd".repeat(32),
        fallback_reason: Some(reason.into()),
        error: Some("Auth".into()),
        ..Default::default()
    }
}

#[test]
fn a_decision_round_trips_newest_first() {
    let store = Store::open_in_memory().unwrap();
    store
        .record_gatekeeper_decision(&answered(200, 0.00002))
        .unwrap();
    let id = store
        .record_gatekeeper_decision(&fallback("error"))
        .unwrap();
    let rows = store.gatekeeper_decisions(10).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].id, id, "newest first");
    assert_eq!(rows[0].fallback_reason.as_deref(), Some("error"));
    let first = &rows[1];
    assert_eq!(first.model_answered.as_deref(), Some("jev-1.13.0"));
    assert_eq!(first.state_fields, r#"["user_message"]"#);
    assert_eq!(first.state_json, None);
    assert!(first.ts > 0.0);
}

#[test]
fn todays_numbers_count_spend_fallbacks_and_percentiles() {
    let store = Store::open_in_memory().unwrap();
    let since = now_epoch() - 1.0;
    for ms in [100, 200, 300, 400] {
        store
            .record_gatekeeper_decision(&answered(ms, 0.00001))
            .unwrap();
    }
    store
        .record_gatekeeper_decision(&fallback("timeout"))
        .unwrap();
    let s = store.gatekeeper_stats_since(since).unwrap();
    assert_eq!(s.decisions, 5);
    assert_eq!(s.fallbacks, 1);
    assert!((s.spent_usd - 0.00004).abs() < 1e-12);
    assert_eq!(s.p50_ms, Some(200));
    assert_eq!(s.p95_ms, Some(400));
    // The budget's per-decision read is the spend alone (critic round 2 #14:
    // it used to load and sort every latency of the day).
    assert!((store.gatekeeper_spent_since(since).unwrap() - 0.00004).abs() < 1e-12);
    assert_eq!(
        store.gatekeeper_spent_since(now_epoch() + 60.0).unwrap(),
        0.0
    );
    let tomorrow = store.gatekeeper_stats_since(now_epoch() + 60.0).unwrap();
    assert_eq!(tomorrow.decisions, 0);
    assert_eq!(tomorrow.p50_ms, None);
}

#[test]
fn retention_purges_old_rows_only() {
    let store = Store::open_in_memory().unwrap();
    store
        .record_gatekeeper_decision(&answered(100, 0.0))
        .unwrap();
    assert_eq!(
        store
            .purge_gatekeeper_decisions(now_epoch() - 3600.0)
            .unwrap(),
        0
    );
    assert_eq!(
        store.purge_gatekeeper_decisions(now_epoch() + 1.0).unwrap(),
        1
    );
    assert!(store.gatekeeper_decisions(10).unwrap().is_empty());
}

/// A v11 database gains the table on open and is stamped v12 — additive, no
/// data touched.
#[test]
fn a_v11_database_upgrades_to_v12() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.db");
    drop(Store::open(&path).unwrap());
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch(
            "DROP TABLE gatekeeper_decisions; UPDATE schema_version SET version = 11;",
        )
        .unwrap();
    }
    let store = Store::open(&path).unwrap();
    store
        .record_gatekeeper_decision(&answered(100, 0.0))
        .unwrap();
    let conn = rusqlite::Connection::open(&path).unwrap();
    let v: i64 = conn
        .query_row("SELECT version FROM schema_version", [], |r| r.get(0))
        .unwrap();
    assert_eq!(v, crate::infra::schema::SCHEMA_VERSION);
    assert_eq!(v, 12);
}

// Phase 2, step 2.5: the ledger read back by kind, session and time.
#[test]
fn decisions_are_read_back_by_kind_and_session() {
    let store = Store::open_in_memory().unwrap();
    for (kind, sid) in [("test", "a"), ("turn_setup", "a"), ("turn_setup", "b")] {
        let row = GatekeeperDecisionRow {
            kind: kind.into(),
            session_id: Some(sid.into()),
            mode: "shadow".into(),
            question_set_version: "v".into(),
            ..Default::default()
        };
        store.record_gatekeeper_decision(&row).unwrap();
    }
    let all = store
        .gatekeeper_decisions_where(None, None, 0.0, 10)
        .unwrap();
    assert_eq!(all.len(), 3);
    let setups = store
        .gatekeeper_decisions_where(Some("turn_setup"), None, 0.0, 10)
        .unwrap();
    assert_eq!(setups.len(), 2);
    let mine = store
        .gatekeeper_decisions_where(Some("turn_setup"), Some("a"), 0.0, 10)
        .unwrap();
    assert_eq!(mine.len(), 1);
    assert!(
        store
            .gatekeeper_decisions_where(None, None, f64::MAX, 10)
            .unwrap()
            .is_empty()
    );
}

// Phase 2, step 2.4: a finished turn labels its own turn-setup row, once.
#[test]
fn a_turns_decision_is_found_labelled_once_and_kept() {
    let store = Store::open_in_memory().unwrap();
    let row = |sid: &str| GatekeeperDecisionRow {
        session_id: Some(sid.to_owned()),
        kind: "turn_setup".into(),
        mode: "shadow".into(),
        question_set_version: "turn_setup@1".into(),
        ..Default::default()
    };
    store.record_gatekeeper_decision(&row("other")).unwrap();
    let id = store.record_gatekeeper_decision(&row("s1")).unwrap();
    let found = store.unlabelled_gatekeeper_decision(id).unwrap().unwrap();
    assert_eq!(found.id, id);
    assert!(
        store
            .label_gatekeeper_decision(id, r#"{"verdict":"correct"}"#, "auto:turn")
            .unwrap()
    );
    assert!(store.unlabelled_gatekeeper_decision(id).unwrap().is_none());
    let back = &store.gatekeeper_decisions(5).unwrap()[0];
    assert_eq!(back.label_source.as_deref(), Some("auto:turn"));
}

// Two days of "HTTP 402", 176 of 340 checks, and nobody was told (2026-12-26).
#[test]
fn an_empty_account_shows_until_an_answer_comes_again() {
    let store = Store::open_in_memory().unwrap();
    let since = now_epoch() - 1.0;
    let empty = || store.gatekeeper_stats_since(since).unwrap().no_credit;
    let record = |row| store.record_gatekeeper_decision(&row).unwrap();
    assert!(!empty());
    record(GatekeeperDecisionRow {
        error: Some(r#"Server("HTTP 402")"#.into()),
        ..fallback("error")
    });
    record(GatekeeperDecisionRow {
        error: None,
        ..fallback("breaker")
    });
    assert!(empty());
    record(answered(100, 0.00001));
    assert!(!empty());
}

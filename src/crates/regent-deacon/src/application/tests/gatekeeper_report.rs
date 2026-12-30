//! Unit tests for `gatekeeper_report` (file-size rule; #[path]).
use super::*;

fn row(
    action: Option<&str>,
    fallback: Option<&str>,
    latency: i64,
    label: Option<&str>,
) -> GatekeeperDecisionRow {
    GatekeeperDecisionRow {
        kind: "turn_setup".into(),
        mode: "shadow".into(),
        action: action.map(str::to_owned),
        fallback_reason: fallback.map(str::to_owned),
        latency_ms: latency,
        cost_usd: 0.0001,
        label: label.map(str::to_owned),
        ..Default::default()
    }
}

const RIGHT: &str =
    r#"{"verdict":"correct","match":{"needs_tools":true,"groups":true,"lookup":true}}"#;
const WRONG_GROUP: &str =
    r#"{"verdict":"wrong","match":{"needs_tools":true,"groups":false,"lookup":true}}"#;

#[test]
fn the_report_counts_answers_actions_accuracy_and_timeouts() {
    let rows = [
        row(
            Some("preload:documents,prefetch:current_time"),
            None,
            240,
            Some(RIGHT),
        ),
        row(Some("none"), None, 410, Some(WRONG_GROUP)),
        row(None, Some("timeout"), 0, None),
        row(None, Some("timeout"), 0, None),
    ];
    let r = report(&rows);
    assert_eq!(r["decisions"], 4);
    assert_eq!(r["answered"], 2);
    assert_eq!(r["fallbacks"]["timeout"], 2, "too slow from here shows up");
    assert_eq!(r["latency_ms"]["p50"], 240);
    assert_eq!(r["latency_ms"]["p95"], 410);
    assert_eq!(r["would_do"]["preload:documents"], 1);
    assert_eq!(r["would_do"]["prefetch:current_time"], 1);
    assert_eq!(r["would_do"]["none"], 1);
    assert_eq!(r["labelled"], 2);
    assert_eq!(r["accuracy"]["needs_tools"], 1.0);
    assert_eq!(r["accuracy"]["groups"], 0.5);
    assert_eq!(r["accuracy"]["all"], 0.5);
    assert_eq!(r["enough_to_judge"], false);
}

#[test]
fn an_empty_window_reports_nothing_rather_than_dividing_by_zero() {
    let r = report(&[]);
    assert_eq!(r["decisions"], 0);
    assert!(r["accuracy"]["all"].is_null());
    assert!(r["latency_ms"]["p50"].is_null());
}

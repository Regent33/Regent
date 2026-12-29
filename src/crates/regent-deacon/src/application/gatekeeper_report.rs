//! `gatekeeper.report`: Phase 2's evidence for one decision over a window
//! (plan §5.1, §15.1 step 2.5). How often Jev answered inside the deadline
//! from here, what Regent would have done, how often each prediction matched
//! what the turn then did, and what it cost. Pure, over ledger rows.

use regent_store::GatekeeperDecisionRow;
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// The plan's go-live bar: no action is judged on fewer labelled turns.
pub const LABELLED_NEEDED: usize = 100;

fn percentile(sorted: &[i64], p: f64) -> Option<i64> {
    let n = sorted.len();
    (n > 0).then(|| sorted[((p * n as f64).ceil() as usize).clamp(1, n) - 1])
}

#[must_use]
pub fn report(rows: &[GatekeeperDecisionRow]) -> Value {
    let mut fallbacks: BTreeMap<&str, usize> = BTreeMap::new();
    let mut would: BTreeMap<&str, usize> = BTreeMap::new();
    let mut latencies = Vec::new();
    for row in rows {
        match row.fallback_reason.as_deref() {
            Some(reason) => *fallbacks.entry(reason).or_default() += 1,
            None if row.latency_ms > 0 => latencies.push(row.latency_ms),
            None => {}
        }
        for action in row.action.as_deref().unwrap_or_default().split(',') {
            if !action.is_empty() {
                *would.entry(action).or_default() += 1;
            }
        }
    }
    latencies.sort_unstable();
    let labels: Vec<Value> = rows
        .iter()
        .filter_map(|r| r.label.as_deref())
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    let rate = |hits: usize| {
        (!labels.is_empty()).then(|| (hits as f64 / labels.len() as f64 * 100.0).round() / 100.0)
    };
    let matched = |key: &str| rate(labels.iter().filter(|l| l["match"][key] == true).count());
    let correct = rate(labels.iter().filter(|l| l["verdict"] == "correct").count());
    json!({
        "decisions": rows.len(),
        "answered": rows.len() - fallbacks.values().sum::<usize>(),
        "fallbacks": fallbacks,
        "latency_ms": {"p50": percentile(&latencies, 0.50), "p95": percentile(&latencies, 0.95)},
        "would_do": would,
        "labelled": labels.len(),
        "accuracy": {
            "needs_tools": matched("needs_tools"), "groups": matched("groups"),
            "lookup": matched("lookup"), "all": correct,
        },
        "spent_usd": rows.iter().map(|r| r.cost_usd).sum::<f64>(),
        "enough_to_judge": labels.len() >= LABELLED_NEEDED,
    })
}

#[cfg(test)]
#[path = "tests/gatekeeper_report.rs"]
mod tests;

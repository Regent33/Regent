//! One ledger row and one log line per decision: the model asked for, the model
//! that answered, every probability and confidence, the latency and the cost.
//! Never the state text: field names and a hash only, unless the owner turned
//! `keep_state_locally` on (and then only into the local ledger, never a log).

use super::gatekeeper::Failure;
use crate::domain::contracts::{DecisionRecord, LedgerSink};
use crate::domain::entities::answer::{Decision, DecisionKind};
use crate::domain::entities::question::QuestionSet;
use crate::domain::entities::safe_state::SafeState;
use crate::domain::entities::settings::Settings;
use std::sync::Arc;
use tokio::sync::mpsc::UnboundedSender;

pub(super) fn record_for(
    kind: DecisionKind,
    settings: &Settings,
    state: &SafeState,
    questions: &QuestionSet,
    result: &Result<Decision, Failure>,
) -> DecisionRecord {
    let mut record = DecisionRecord {
        kind: kind.as_str(),
        session_id: None,
        action: None,
        thresholds: None,
        mode: settings.mode.as_str(),
        backend: None,
        model_requested: None,
        model_answered: None,
        question_set_version: questions.version,
        state_sha256: state.sha256().to_owned(),
        state_bytes: state.bytes(),
        state_fields: state.fields().to_vec(),
        state_json: settings.keep_state_locally.then(|| state.json().clone()),
        answers: None,
        fallback_reason: None,
        error: None,
        latency_ms: 0,
        input_tokens: 0,
        cost_usd: 0.0,
    };
    match result {
        Ok(d) => {
            record.backend = Some(d.backend);
            record.model_requested = Some(d.model_requested.clone());
            record.model_answered = Some(d.model_answered.clone());
            record.answers = Some(d.answers.clone());
            record.latency_ms = d.latency_ms;
            record.input_tokens = d.input_tokens;
            record.cost_usd = d.cost_usd;
        }
        Err(failure) => {
            record.fallback_reason = Some(failure.reason);
            record.error = failure.detail.clone();
        }
    }
    record
}

/// Logs the decision and writes its ledger row off the caller's path: a busy
/// `state.db` can hold a write for seconds (`Store::with_write` retries), and
/// bookkeeping must not hold the turn (critic round 2 #6). Best effort, as the
/// `LedgerSink` contract says. `logged` is told the row's number.
pub(super) fn persist(
    ledger: &Arc<dyn LedgerSink>,
    record: DecisionRecord,
    logged: Option<UnboundedSender<i64>>,
) {
    log_decision(&record);
    let ledger = Arc::clone(ledger);
    tokio::task::spawn_blocking(move || {
        if let (Some(row), Some(logged)) = (ledger.record(&record), logged) {
            logged.send(row).ok();
        }
    });
}

fn log_decision(r: &DecisionRecord) {
    match r.fallback_reason {
        None => tracing::info!(
            kind = r.kind,
            mode = r.mode,
            backend = r.backend.map(|b| b.as_str()),
            model_requested = r.model_requested.as_deref(),
            model_answered = r.model_answered.as_deref(),
            version = r.question_set_version,
            latency_ms = r.latency_ms,
            input_tokens = r.input_tokens,
            cost_usd = r.cost_usd,
            answers = %serde_json::to_string(&r.answers).unwrap_or_default(),
            "gatekeeper decision"
        ),
        Some(reason) => tracing::warn!(
            kind = r.kind,
            mode = r.mode,
            version = r.question_set_version,
            reason = reason.as_str(),
            error = r.error.as_deref(),
            "gatekeeper fell back"
        ),
    }
}

/// The answering model when it does not match the pinned version — e.g. asked
/// `typesafe/jev-1.13`, answered `jev-1.14.0`. Thresholds are fitted per
/// version, so this is a recalibration flag. Aliases (`jev-latest`) move by
/// design and are warned about at config time instead.
pub(super) fn version_drift(d: &Decision) -> Option<String> {
    let requested = d.model_requested.to_ascii_lowercase();
    let answered = d.model_answered.to_ascii_lowercase();
    let pin = requested
        .rsplit("jev-")
        .next()
        .filter(|_| requested.contains("jev-"))?;
    if answered.is_empty() || pin.contains("latest") || pin.contains("preview") {
        return None;
    }
    // Segment by segment: `1.13` covers `1.13.0` and `1.13.2`, not `1.130.0`.
    let answered_version = answered
        .rsplit("jev-")
        .next()
        .filter(|_| answered.contains("jev-"));
    let pinned: Vec<&str> = pin.split('.').collect();
    if answered_version.is_some_and(|v| v.split('.').take(pinned.len()).eq(pinned.iter().copied()))
    {
        return None;
    }
    tracing::warn!(
        requested = %d.model_requested,
        answered = %d.model_answered,
        "Jev answered with a different model version than pinned; thresholds need recalibration"
    );
    Some(d.model_answered.clone())
}

#[cfg(test)]
mod tests {
    use super::version_drift;
    use crate::domain::entities::answer::BackendId::OpenRouter;
    use crate::tests::support::decision;

    fn drift(requested: &str, answered: &str) -> Option<String> {
        let mut d = decision(OpenRouter);
        d.model_requested = requested.into();
        d.model_answered = answered.into();
        version_drift(&d)
    }

    /// Critic round 2 #13: a substring test took `jev-1.130.0` for the
    /// pinned `jev-1.13`. Versions compare segment by segment.
    #[test]
    fn a_pin_matches_its_own_versions_only() {
        assert_eq!(drift("typesafe/jev-1.13", "jev-1.13.0"), None);
        assert_eq!(drift("jev-1.13.0", "jev-1.13.0"), None);
        assert_eq!(drift("typesafe/jev-1.13", "typesafe/jev-1.13.2"), None);
        assert!(drift("typesafe/jev-1.13", "jev-1.130.0").is_some());
        assert!(drift("typesafe/jev-1.13", "jev-1.14.0").is_some());
        assert!(drift("jev-1.13.0", "jev-1.13.1").is_some());
    }
}

//! The Gatekeeper layer's ports over the deacon's own resources: decisions go
//! to the `gatekeeper_decisions` table in `state.db`, and "today" is the
//! owner's local calendar day, so the daily budget resets at their midnight.

use chrono::{Datelike, Local, TimeZone};
use regent_gatekeeper::{Clock, DecisionRecord, LedgerSink};
use regent_store::{GatekeeperDecisionRow, Store};
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, AtomicU32, Ordering};

/// Decisions into `state.db`, with retention applied at most once a day as
/// they are written (a long-lived App deacon would otherwise keep rows past
/// `retention_days` until a restart).
pub struct StoreLedger {
    store: Arc<Store>,
    retention_days: AtomicU32,
    purged_on: AtomicI64,
}

impl StoreLedger {
    #[must_use]
    pub fn new(store: Arc<Store>, retention_days: u32) -> Self {
        Self {
            store,
            retention_days: AtomicU32::new(retention_days),
            purged_on: AtomicI64::new(i64::MIN),
        }
    }

    /// A new retention applies from the next purge, which runs right away.
    /// The store the ledger writes to, for reading decisions back.
    #[must_use]
    pub fn store(&self) -> Arc<Store> {
        Arc::clone(&self.store)
    }

    pub fn set_retention(&self, days: u32) {
        self.retention_days.store(days, Ordering::Relaxed);
        self.purged_on.store(i64::MIN, Ordering::Relaxed);
        self.purge_if_due();
    }

    /// Deletes rows older than the retention, once per local day.
    pub fn purge_if_due(&self) {
        let today = LocalClock.today();
        if self.purged_on.swap(today, Ordering::Relaxed) == today {
            return;
        }
        let days = f64::from(self.retention_days.load(Ordering::Relaxed));
        let cutoff = regent_store::now_epoch() - days * 86_400.0;
        match self.store.purge_gatekeeper_decisions(cutoff) {
            Ok(0) => {}
            Ok(n) => tracing::info!(purged = n, "gatekeeper ledger retention"),
            Err(error) => tracing::warn!(%error, "gatekeeper ledger purge failed"),
        }
    }
}

impl LedgerSink for StoreLedger {
    fn record(&self, r: &DecisionRecord) -> Option<i64> {
        self.purge_if_due();
        let row = GatekeeperDecisionRow {
            kind: r.kind.to_owned(),
            session_id: r.session_id.clone(),
            action: r.action.clone(),
            threshold_json: r.thresholds.as_ref().map(ToString::to_string),
            mode: r.mode.to_owned(),
            backend: r.backend.map(|b| b.as_str().to_owned()),
            model_requested: r.model_requested.clone(),
            model_answered: r.model_answered.clone(),
            question_set_version: r.question_set_version.to_owned(),
            state_sha256: r.state_sha256.clone(),
            state_bytes: i64::try_from(r.state_bytes).unwrap_or(i64::MAX),
            state_fields: serde_json::to_string(&r.state_fields).unwrap_or_default(),
            state_json: r.state_json.as_ref().map(ToString::to_string),
            answers_json: r
                .answers
                .as_ref()
                .and_then(|a| serde_json::to_string(a).ok()),
            fallback_reason: r.fallback_reason.map(|f| f.as_str().to_owned()),
            error: r.error.clone(),
            latency_ms: i64::from(r.latency_ms),
            input_tokens: i64::from(r.input_tokens),
            cost_usd: r.cost_usd,
            ..Default::default()
        };
        // Best effort: a full disk must not change what the decision was.
        self.store
            .record_gatekeeper_decision(&row)
            .inspect_err(|error| tracing::warn!(%error, "gatekeeper ledger write failed"))
            .ok()
    }

    /// What every process on this home spent today: the App's deacon and
    /// the CLI's write to the same `state.db`.
    fn spent_today(&self) -> Option<f64> {
        self.store
            .gatekeeper_spent_since(local_midnight_epoch())
            .ok()
    }
}

pub struct LocalClock;

impl Clock for LocalClock {
    fn today(&self) -> i64 {
        i64::from(Local::now().date_naive().num_days_from_ce())
    }
}

/// The owner's last local midnight, as epoch seconds — where "today" starts
/// for the budget seed and the status numbers.
#[must_use]
pub fn local_midnight_epoch() -> f64 {
    let midnight = Local::now().date_naive().and_hms_opt(0, 0, 0);
    midnight
        .and_then(|m| Local.from_local_datetime(&m).earliest())
        .map_or(0.0, |dt| dt.timestamp() as f64)
}

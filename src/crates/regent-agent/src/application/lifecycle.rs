//! Turn lifecycle bookkeeping: the reproducibility ledger. Shortening a chat is
//! in `compaction.rs`.

use crate::application::agent::Agent;
use regent_kernel::RegentError;
use std::sync::Arc;

impl Agent {
    /// Writes one row to the turns ledger. Recording failure is logged, not
    /// raised — it must never mask the turn's real result.
    pub(crate) async fn record_turn_outcome(
        &self,
        result: &Result<String, RegentError>,
        started_at: f64,
    ) {
        let (outcome, error) = match result {
            // Gap L2: a budget-exhausted turn returns Ok (the wrap-up summary)
            // but the ledger must still say what really happened.
            Ok(_) if self.last_turn_budget_exhausted => ("budget_exhausted", None),
            Ok(_) => ("ok", None),
            Err(RegentError::Interrupted) => ("interrupted", None),
            Err(RegentError::BudgetExhausted(_)) => ("budget_exhausted", None),
            Err(other) => ("error", Some(other.to_string())),
        };
        let store = Arc::clone(&self.store);
        let session_id = self.session_id.clone();
        let model = self.provider.model().to_owned();
        let api_calls = self.turn_api_calls;

        // The ledger has carried start/end since it shipped, but nothing ever
        // read it back, so "the app is slow" was undiagnosable from the logs.
        // On the owner's store, three days of turns put the median at 0.5s for
        // one model and 27.6s for another — a 55x spread that model choice
        // decides and no surface showed. One line at turn end makes the
        // dominant term visible where the complaint is made.
        let elapsed = (regent_store::now_epoch() - started_at).max(0.0);
        // The error goes in the LINE, not just the ledger. It was recorded in
        // `turns.error` from the start but omitted here, so a turn that died on
        // "provider failure: network error: request timed out" logged as a bare
        // `outcome="error"` and the reason could only be found by querying the
        // database — for a failure whose whole symptom is a chat that stops.
        // The breakdown rides this line rather than a `debug!` of its own: the
        // deacon's default filter is `info`, so a debug line would be absent
        // from regent.log exactly where the complaint gets made, and the fields
        // that give it context (session, model, api_calls, outcome) are here.
        let timings = self.timings;
        tracing::info!(
            session = %session_id,
            %model,
            api_calls,
            outcome,
            error = error.as_deref().unwrap_or(""),
            elapsed_ms = (elapsed * 1000.0) as u64,
            model_ms = timings.model_ms,
            tools_ms = timings.tools_ms,
            store_ms = timings.store_ms,
            compact_ms = timings.compact_ms,
            levers_ms = timings.levers_ms,
            "turn complete"
        );
        let recorded = tokio::task::spawn_blocking(move || {
            store.record_turn(
                &session_id,
                &model,
                api_calls,
                outcome,
                error.as_deref(),
                started_at,
            )
        })
        .await;
        match recorded {
            Ok(Ok(())) => {}
            Ok(Err(store_error)) => tracing::warn!(%store_error, "failed to record turn outcome"),
            Err(join_error) => tracing::warn!(%join_error, "turn record task failed"),
        }
    }
}

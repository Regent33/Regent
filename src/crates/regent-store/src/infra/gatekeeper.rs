//! Gatekeeper-layer ledger persistence (v12): append, read back, today's
//! numbers, and the retention purge. No policy here.

use crate::domain::errors::StoreError;
use crate::domain::gatekeeper_entities::{GatekeeperDecisionRow, GatekeeperStats};
use crate::infra::db::{Store, now_epoch};
use rusqlite::{OptionalExtension, params};

const COLUMNS: &str = "id, ts, session_id, kind, mode, backend, model_requested, \
     model_answered, question_set_version, state_sha256, state_bytes, state_fields, \
     state_json, answers_json, fallback_reason, error, latency_ms, input_tokens, cost_usd, \
     action, threshold_json, label, label_source";

fn row_to_decision(r: &rusqlite::Row<'_>) -> Result<GatekeeperDecisionRow, rusqlite::Error> {
    Ok(GatekeeperDecisionRow {
        id: r.get(0)?,
        ts: r.get(1)?,
        session_id: r.get(2)?,
        kind: r.get(3)?,
        mode: r.get(4)?,
        backend: r.get(5)?,
        model_requested: r.get(6)?,
        model_answered: r.get(7)?,
        question_set_version: r.get(8)?,
        state_sha256: r.get(9)?,
        state_bytes: r.get(10)?,
        state_fields: r.get(11)?,
        state_json: r.get(12)?,
        answers_json: r.get(13)?,
        fallback_reason: r.get(14)?,
        error: r.get(15)?,
        latency_ms: r.get(16)?,
        input_tokens: r.get(17)?,
        cost_usd: r.get(18)?,
        action: r.get(19)?,
        threshold_json: r.get(20)?,
        label: r.get(21)?,
        label_source: r.get(22)?,
    })
}

impl Store {
    /// Appends one decision, stamped now. Returns its id.
    pub fn record_gatekeeper_decision(&self, d: &GatekeeperDecisionRow) -> Result<i64, StoreError> {
        self.with_write(|tx| {
            tx.execute(
                "INSERT INTO gatekeeper_decisions (ts, session_id, kind, mode, backend,
                     model_requested, model_answered, question_set_version, state_sha256,
                     state_bytes, state_fields, state_json, answers_json, fallback_reason,
                     error, latency_ms, input_tokens, cost_usd, action, threshold_json)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15,
                         ?16, ?17, ?18, ?19, ?20)",
                params![
                    now_epoch(),
                    d.session_id,
                    d.kind,
                    d.mode,
                    d.backend,
                    d.model_requested,
                    d.model_answered,
                    d.question_set_version,
                    d.state_sha256,
                    d.state_bytes,
                    d.state_fields,
                    d.state_json,
                    d.answers_json,
                    d.fallback_reason,
                    d.error,
                    d.latency_ms,
                    d.input_tokens,
                    d.cost_usd,
                    d.action,
                    d.threshold_json,
                ],
            )?;
            Ok(tx.last_insert_rowid())
        })
    }

    /// The newest `limit` decisions, newest first.
    pub fn gatekeeper_decisions(
        &self,
        limit: u32,
    ) -> Result<Vec<GatekeeperDecisionRow>, StoreError> {
        self.with_read(|conn| {
            let sql =
                format!("SELECT {COLUMNS} FROM gatekeeper_decisions ORDER BY id DESC LIMIT ?1");
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(params![limit], row_to_decision)?;
            rows.collect()
        })
    }

    /// Decisions newest first, narrowed by kind and session when given, and
    /// to those since `since` (epoch seconds).
    pub fn gatekeeper_decisions_where(
        &self,
        kind: Option<&str>,
        session_id: Option<&str>,
        since: f64,
        limit: u32,
    ) -> Result<Vec<GatekeeperDecisionRow>, StoreError> {
        self.with_read(|conn| {
            let sql = format!(
                "SELECT {COLUMNS} FROM gatekeeper_decisions WHERE (?1 IS NULL OR kind = ?1) \
                 AND (?2 IS NULL OR session_id = ?2) AND ts >= ?3 ORDER BY id DESC LIMIT ?4"
            );
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(params![kind, session_id, since, limit], row_to_decision)?;
            rows.collect()
        })
    }

    /// This decision, unless it has a label already: the owner's own word
    /// is never replaced by an automatic one.
    pub fn unlabelled_gatekeeper_decision(
        &self,
        id: i64,
    ) -> Result<Option<GatekeeperDecisionRow>, StoreError> {
        self.with_read(|conn| {
            let sql = format!(
                "SELECT {COLUMNS} FROM gatekeeper_decisions WHERE id = ?1 AND label IS NULL"
            );
            conn.query_row(&sql, params![id], row_to_decision)
                .optional()
        })
    }

    /// Records what actually happened for a decision, and who said so.
    pub fn label_gatekeeper_decision(
        &self,
        id: i64,
        label: &str,
        source: &str,
    ) -> Result<bool, StoreError> {
        self.with_write(|tx| {
            let sql = "UPDATE gatekeeper_decisions SET label = ?2, label_source = ?3 WHERE id = ?1";
            Ok(tx.execute(sql, params![id, label, source])? == 1)
        })
    }

    /// Spend since `since` (epoch seconds): the budget's read before every
    /// decision, so one indexed SUM and nothing else.
    pub fn gatekeeper_spent_since(&self, since: f64) -> Result<f64, StoreError> {
        self.with_read(|conn| {
            conn.query_row(
                "SELECT COALESCE(SUM(cost_usd), 0.0) FROM gatekeeper_decisions WHERE ts >= ?1",
                params![since],
                |r| r.get(0),
            )
        })
    }

    /// Decisions, fallbacks, spend and latency percentiles since `since`
    /// (epoch seconds) — "today" for the status surfaces and the budget seed.
    pub fn gatekeeper_stats_since(&self, since: f64) -> Result<GatekeeperStats, StoreError> {
        self.with_read(|conn| {
            let (decisions, fallbacks, spent_usd) = conn.query_row(
                "SELECT COUNT(*), COALESCE(SUM(fallback_reason IS NOT NULL), 0),
                        COALESCE(SUM(cost_usd), 0.0)
                 FROM gatekeeper_decisions WHERE ts >= ?1",
                params![since],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )?;
            let mut stmt = conn.prepare(
                "SELECT latency_ms FROM gatekeeper_decisions
                 WHERE ts >= ?1 AND fallback_reason IS NULL AND latency_ms > 0
                 ORDER BY latency_ms",
            )?;
            let latencies: Vec<i64> = stmt
                .query_map(params![since], |r| r.get(0))?
                .collect::<Result<_, _>>()?;
            // Nearest-rank percentile over the sorted day.
            let pick = |p: f64| {
                let n = latencies.len();
                (n > 0).then(|| latencies[((p * n as f64).ceil() as usize).clamp(1, n) - 1])
            };
            // Those that never left this computer say nothing about it.
            let last = conn
                .query_row(
                    "SELECT COALESCE(error LIKE '%HTTP 402%', 0) FROM gatekeeper_decisions
                     WHERE ts >= ?1 AND (error IS NOT NULL OR fallback_reason IS NULL)
                     ORDER BY id DESC LIMIT 1",
                    params![since],
                    |r| r.get(0),
                )
                .optional()?;
            Ok(GatekeeperStats {
                decisions,
                fallbacks,
                spent_usd,
                p50_ms: pick(0.50),
                p95_ms: pick(0.95),
                no_credit: last.unwrap_or(false),
            })
        })
    }

    /// Deletes decisions older than `before` (epoch seconds). Returns how many.
    pub fn purge_gatekeeper_decisions(&self, before: f64) -> Result<usize, StoreError> {
        self.with_write(|tx| {
            tx.execute(
                "DELETE FROM gatekeeper_decisions WHERE ts < ?1",
                params![before],
            )
        })
    }
}

#[cfg(test)]
#[path = "tests/gatekeeper.rs"]
mod tests;

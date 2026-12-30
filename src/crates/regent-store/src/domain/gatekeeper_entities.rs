//! Gatekeeper-layer ledger rows (v12). Plain strings and numbers: the store
//! does not depend on `regent-gatekeeper`; the deacon maps its records onto
//! these.

/// One decision as written. `ts` and `id` are assigned by the store.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GatekeeperDecisionRow {
    pub id: i64,
    pub ts: f64,
    pub session_id: Option<String>,
    pub kind: String,
    pub mode: String,
    pub backend: Option<String>,
    pub model_requested: Option<String>,
    pub model_answered: Option<String>,
    pub question_set_version: String,
    pub state_sha256: String,
    pub state_bytes: i64,
    /// JSON array of field names — what left the machine, without the words.
    pub state_fields: String,
    /// The redacted state, only when `keep_state_locally` is on.
    pub state_json: Option<String>,
    /// Every answer with its probabilities and confidence, as JSON.
    pub answers_json: Option<String>,
    pub fallback_reason: Option<String>,
    /// What Regent did, or in shadow would do, with the answers.
    pub action: Option<String>,
    /// The thresholds `action` was read at, as JSON.
    pub threshold_json: Option<String>,
    /// What actually happened, as JSON, once known (the eval set).
    pub label: Option<String>,
    /// Who labelled it: `auto:turn` or `user`.
    pub label_source: Option<String>,
    pub error: Option<String>,
    pub latency_ms: i64,
    pub input_tokens: i64,
    pub cost_usd: f64,
}

/// Today's numbers for `gatekeeper.status`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GatekeeperStats {
    pub decisions: i64,
    pub fallbacks: i64,
    pub spent_usd: f64,
    /// Latency percentiles over answered calls; `None` with no answers yet.
    pub p50_ms: Option<i64>,
    pub p95_ms: Option<i64>,
    /// The last one that got through was turned away: the account is empty.
    pub no_credit: bool,
}

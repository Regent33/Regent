//! Ports: what the Gatekeeper layer needs from outside, implemented by the
//! deacon (reqwest HTTP, the SQLite ledger, the local calendar) and by fakes in
//! tests. Nothing here does I/O on its own.

use crate::domain::entities::answer::{Answer, BackendId, Decision, FallbackReason};
use crate::domain::entities::question::QuestionSet;
use crate::domain::entities::safe_state::SafeState;
use async_trait::async_trait;
use serde_json::Value;
use std::collections::BTreeMap;
use std::time::Duration;

/// A raw HTTP reply. The body is capped by the implementation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpReply {
    pub status: u16,
    pub retry_after_secs: Option<u64>,
    pub body: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HttpError {
    /// DNS failure or connection refused: the host is not there. Cheap to learn,
    /// so the chain may still try the standby.
    Unreachable(String),
    Timeout,
    /// Anything else in transport, including refusing to send a key over a
    /// non-HTTPS, non-loopback URL.
    Transport(String),
}

/// POST a JSON body with a bearer key (none when empty), giving up after `timeout`.
#[async_trait]
pub trait JsonHttp: Send + Sync {
    async fn post_json(
        &self,
        url: &str,
        bearer: &str,
        body: &Value,
        timeout: Duration,
    ) -> Result<HttpReply, HttpError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackendError {
    /// No key set for this backend: skipped, not a failure.
    NoKey,
    Unreachable(String),
    Timeout,
    /// 401/403: the key was refused.
    Auth,
    /// 400/422: the request was refused as malformed.
    Rejected(String),
    /// 429/529: slow down, for this long when the server said.
    Busy {
        retry_after_secs: Option<u64>,
    },
    /// Any other status, or a transport error.
    Server(String),
    /// 200 with a body that failed validation.
    BadResponse(String),
}

impl BackendError {
    /// The reason a decision falls back when this is the last error.
    #[must_use]
    pub fn fallback(&self) -> FallbackReason {
        match self {
            Self::NoKey => FallbackReason::NoKey,
            Self::Timeout => FallbackReason::Timeout,
            Self::Busy { .. } => FallbackReason::Busy,
            _ => FallbackReason::Error,
        }
    }
}

/// One place the questions can be asked.
#[async_trait]
pub trait DecisionBackend: Send + Sync {
    fn id(&self) -> BackendId;
    /// The pinned model id this backend asks for.
    fn model(&self) -> &str;
    /// Whether a key is available right now (read live: keys saved while the
    /// deacon runs take effect on the next call).
    fn has_key(&self) -> bool;
    async fn evaluate(
        &self,
        state: &SafeState,
        questions: &QuestionSet,
        timeout: Duration,
    ) -> Result<Decision, BackendError>;
}

/// One row of the local decision ledger. Field names and a hash of the state
/// always; the state itself only when the owner turned `keep_state_locally` on.
#[derive(Debug, Clone, PartialEq)]
pub struct DecisionRecord {
    pub kind: &'static str,
    /// The session the decision was for, when it was for one.
    pub session_id: Option<String>,
    /// What Regent did (or, in shadow, would do) with the answers.
    pub action: Option<String>,
    /// The thresholds that action was read at.
    pub thresholds: Option<Value>,
    pub mode: &'static str,
    pub backend: Option<BackendId>,
    pub model_requested: Option<String>,
    pub model_answered: Option<String>,
    pub question_set_version: &'static str,
    pub state_sha256: String,
    pub state_bytes: usize,
    pub state_fields: Vec<&'static str>,
    pub state_json: Option<Value>,
    pub answers: Option<BTreeMap<String, Answer>>,
    pub fallback_reason: Option<FallbackReason>,
    pub error: Option<String>,
    pub latency_ms: u32,
    pub input_tokens: u32,
    pub cost_usd: f64,
}

pub trait LedgerSink: Send + Sync {
    /// Best effort: a ledger failure is logged by the implementation and never
    /// changes the decision. Returns the row's number, for a later label.
    fn record(&self, record: &DecisionRecord) -> Option<i64>;

    /// Today's spend as the shared ledger has it, across every process that
    /// writes to it (the App's deacon and the CLI's are separate processes).
    /// `None` when the ledger can't say; the in-memory count then stands.
    fn spent_today(&self) -> Option<f64> {
        None
    }
}

/// The owner's calendar day, for the daily budget. Local time, so "$0.50 a
/// day" resets at the owner's midnight rather than UTC's.
pub trait Clock: Send + Sync {
    fn today(&self) -> i64;
}

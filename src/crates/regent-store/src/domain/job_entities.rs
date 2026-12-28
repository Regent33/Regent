//! Job-ledger row types (W1). Split from `entities.rs` for the file-size rule;
//! re-exported from `domain::entities` so callers see one entity namespace.

/// A durable job — any unit of work that outlives the turn that started it.
///
/// The four completion facts are deliberately separate `yes`/`no`/`unknown`
/// strings rather than one boolean: a job whose process ended is not the same
/// claim as a job that produced something, and neither is the same as a job
/// that achieved what was asked. Collapsing them is what let jobs that
/// delivered nothing report success.
#[derive(Debug, Clone, PartialEq)]
pub struct JobRow {
    pub id: String,
    /// `background` | `cron` | `coding` | `delegated`.
    pub kind: String,
    pub label: String,
    pub task: String,
    /// Only one live job may hold a given key (enforced by a partial unique
    /// index over `queued`/`running`).
    pub idempotency_key: String,
    /// `queued` | `running` | `succeeded` | `failed` | `cancelled` |
    /// `interrupted` | `inconclusive`.
    pub state: String,
    /// The transcript this job ran in — the evidence for any claim about it.
    pub session_id: Option<String>,
    pub attempts: i64,
    pub max_attempts: i64,
    pub deadline_at: Option<f64>,
    pub cancel_requested: bool,
    pub process_completed: String,
    pub artifact_produced: String,
    pub result_validated: String,
    pub outcome_achieved: String,
    pub result: Option<String>,
    pub error: Option<String>,
    /// When its outcome was relayed to the user. `None` = not yet reported.
    pub delivered_at: Option<f64>,
    pub created_at: f64,
    pub updated_at: f64,
    /// The chat that started the job: where its card belongs.
    pub parent_session_id: Option<String>,
    /// The folder the job works in (its parent's), `None` = the deacon's cwd.
    pub workspace: Option<String>,
    /// Tool calls the job has made so far.
    pub step: i64,
    /// Its latest tool call, e.g. `write_file src/play.tsx`.
    pub last_activity: Option<String>,
    pub last_activity_at: Option<f64>,
    /// Someone asked it to pause; it does after the step it is on.
    pub pause_requested: bool,
    /// Since when it holds still. Its time limit doesn't run meanwhile.
    pub paused_at: Option<f64>,
}

/// Something said to a running worker.
#[derive(Debug, Clone, PartialEq)]
pub struct JobMessage {
    pub text: String,
    /// The owner typed it; otherwise a chat's model passed it on.
    pub by_owner: bool,
    /// Where passed-on words may have come from: "a web page" (ADR-051).
    pub source: Option<String>,
}

/// One try at a job. Separate from [`JobRow`] so a retry never overwrites the
/// record of what happened the time before.
#[derive(Debug, Clone, PartialEq)]
pub struct JobAttemptRow {
    pub job_id: String,
    pub attempt: i64,
    pub session_id: Option<String>,
    pub started_at: f64,
    pub ended_at: Option<f64>,
    pub outcome: Option<String>,
    pub error: Option<String>,
}

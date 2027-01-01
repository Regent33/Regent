//! One card being worked on, written to the job ledger like any other work that
//! outlives the turn that started it: what it is doing now, what came of it,
//! that it is alive, and whether somebody wants it stopped. That is what the
//! App, the terminal and another Regent process read about it (ADR-054).

use super::background_task_run::{assess, with_unread};
use super::provider_registry::ProviderRegistry;
use super::session_manager::{Checked, SessionManager, describe};
use crate::domain::config::DeaconConfig;
use async_trait::async_trait;
use regent_agent::{ProviderResolver, TaskRunner};
use regent_jobs::{JobLedger, JobLimits, OpenAttempt, StopReason};
use regent_kernel::RegentError;
use regent_store::{KanbanTaskRow, Store};
use regent_tools::DispatchHook;
use serde_json::Value;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Duration;

/// The most one card may take, as long as a background job.
const LIMIT_SECS: u64 = 45 * 60;
/// How soon Stop is noticed.
const LOOK_EVERY: Duration = Duration::from_secs(2);
/// Every so many looks the ledger hears that the work is alive.
const ALIVE_EVERY: u32 = 7;

/// A card's run in the ledger.
#[derive(Clone)]
pub(super) struct Run {
    pub(super) jobs: Arc<JobLedger>,
    pub(super) id: String,
    pub(super) attempt: i64,
}

impl Run {
    /// Opens a run for a claimed card and ties the two together.
    pub(super) fn open(
        jobs: Arc<JobLedger>,
        store: &Store,
        card: &KanbanTaskRow,
    ) -> Result<Self, String> {
        let limits = JobLimits {
            max_attempts: 1,
            timeout_secs: Some(LIMIT_SECS),
        };
        let words = card.feedback.as_deref().unwrap_or(&card.description);
        let label = match card.assignee.as_deref() {
            Some(agent) => format!("{agent}: {}", card.title),
            None => card.title.clone(),
        };
        // Keyed on the card and what was said last: sent back, it is new work.
        let task = format!("{}\n{words}", card.id);
        let (id, created) = jobs
            .claim("board", &label, &task, limits)
            .map_err(|e| e.to_string())?;
        if !created {
            return Err(format!("{id} is working on this card already"));
        }
        let attempt = jobs
            .start(&id, None)
            .ok_or("the run could not be started")?;
        store
            .set_card_job(&card.id, &id)
            .map_err(|e| e.to_string())?;
        Ok(Self { jobs, id, attempt })
    }
}

/// Counts the agent's tool calls and says what the last one was.
pub(super) struct Steps {
    run: Run,
    card: String,
    sessions: Arc<SessionManager>,
    step: AtomicI64,
}

impl Steps {
    pub(super) fn of(run: &Run, card: &str, sessions: &Arc<SessionManager>) -> Arc<Self> {
        Arc::new(Self {
            run: run.clone(),
            card: card.to_owned(),
            sessions: Arc::clone(sessions),
            step: AtomicI64::new(0),
        })
    }
}

impl DispatchHook for Steps {
    fn before_dispatch(&self, tool: &str, args: &Value) {
        let step = self.step.fetch_add(1, Ordering::Relaxed) + 1;
        let Run { jobs, id, .. } = &self.run;
        jobs.progress(id, step, &describe(tool, args));
        self.sessions.card_moves(&self.card);
    }
    fn after_dispatch(&self, _tool: &str, _result: &str) {}
}

/// Runs a card through `inner` and records how it went.
pub(super) struct Recorded<R> {
    pub(super) inner: R,
    pub(super) run: Run,
}

#[async_trait]
impl<R: TaskRunner> TaskRunner for Recorded<R> {
    async fn run(&self, card: &KanbanTaskRow) -> Result<String, RegentError> {
        let Run { jobs, id, attempt } = &self.run;
        let mut open = OpenAttempt::new(Arc::clone(jobs), id.clone(), *attempt);
        let work = self.inner.run(card);
        tokio::pin!(work);
        let limit = tokio::time::sleep(Duration::from_secs(LIMIT_SECS));
        tokio::pin!(limit);
        let mut look = tokio::time::interval(LOOK_EVERY);
        let mut looks = 0_u32;
        let (reason, why) = loop {
            tokio::select! {
                done = &mut work => {
                    // Said too late for it to read: the result says so.
                    let done = done.map(|report| with_unread(report, &jobs.take_messages(id)));
                    open.settled(|| match &done {
                        Ok(report) => {
                            // The owner or the card's reviewer looks at it next.
                            let came = assess(0, Checked::default());
                            jobs.finish(id, *attempt, came, Some(report))
                        }
                        Err(error) => jobs.fail(id, *attempt, &error.to_string()),
                    });
                    return done;
                }
                () = &mut limit => break (StopReason::TimedOut, "stopped after 45 minutes"),
                _ = look.tick() => {
                    if jobs.cancel_requested(id) {
                        break (StopReason::Cancelled, "stopped before it was finished");
                    }
                    looks += 1;
                    if looks.is_multiple_of(ALIVE_EVERY) {
                        jobs.heartbeat(id, *attempt);
                    }
                }
            }
        };
        open.settled(|| jobs.stop(id, *attempt, reason, why));
        Err(RegentError::Input(why.to_owned()))
    }
}

/// Per-agent provider resolver (ADR-026): a named agent's stored `model`
/// string → its provider (+ config-default fallbacks). No providers configured
/// or unresolvable ⇒ `None` ⇒ the worker runs on the main model: a task is never
/// blocked on model config.
pub(super) fn resolver(cfg: &DeaconConfig) -> ProviderResolver {
    let registry = ProviderRegistry::from_config(&cfg.providers);
    let defaults = cfg.agents_defaults.clone();
    Arc::new(move |model_str: &str| {
        if registry.is_empty() {
            return None;
        }
        let primary = registry.resolve_model_str(model_str, defaults.primary.as_ref())?;
        match registry.chain_for(&primary, &defaults.fallbacks, None) {
            Ok(p) => Some(p),
            Err(error) => {
                tracing::warn!(%error, model = model_str, "per-agent provider unresolved; using default");
                None
            }
        }
    })
}

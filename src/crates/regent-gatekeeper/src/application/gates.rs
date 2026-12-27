//! The gate pipeline behind `Gatekeeper::run`: question-set check, budget,
//! cache, rate limit, then the chain raced against the deadline and the
//! turn's cancellation. A child module of `gatekeeper` so it can reach the
//! instance's private state without widening it.

use super::{Failure, Gatekeeper, kill_switch_on};
use crate::application::chain::{Chain, ChainError};
use crate::application::record::{persist, record_for, version_drift};
use crate::application::reliability::cache::DecisionCache;
use crate::domain::entities::answer::{Decision, DecisionKind, FallbackReason, Outcome};
use crate::domain::entities::context::{DecisionContext, Reading};
use crate::domain::entities::question::QuestionSet;
use crate::domain::entities::safe_state::SafeState;
use crate::domain::entities::settings::Mode;
use std::sync::Arc;
use tokio::time::{Duration, Instant};
use tokio_util::sync::CancellationToken;

/// How long past the deadline the outer timer waits for the backend's own
/// timeout to report (see `gated`).
const SAFETY_NET: Duration = Duration::from_millis(50);

/// The least time worth sending a call with: below it the answer cannot
/// arrive before the deadline.
const MIN_CALL_TIME: Duration = Duration::from_millis(100);

/// One call's inputs: the state, its questions, the deadline, the turn's cancel.
pub(super) type Call<'a> = (
    &'a SafeState,
    &'a QuestionSet,
    Duration,
    &'a CancellationToken,
);

impl Gatekeeper {
    /// [`Gatekeeper::decide`] for a session, with `ctx.interpret` reading the
    /// answers into an action (or a contradiction, which falls back). Both
    /// land in the ledger row next to the answers.
    pub async fn decide_with(
        &self,
        kind: DecisionKind,
        state: SafeState,
        questions: &QuestionSet,
        deadline: Duration,
        cancel: &CancellationToken,
        ctx: &DecisionContext<'_>,
    ) -> Outcome {
        let settings = self.settings.read().unwrap().clone();
        let gate = if kill_switch_on() || settings.mode == Mode::Off {
            Some(FallbackReason::Off)
        } else if !settings.consent {
            Some(FallbackReason::Consent)
        } else {
            None
        };
        if let Some(reason) = gate {
            return Outcome::Fallback(reason);
        }
        let chain = Arc::clone(&self.chain.read().unwrap());
        let call = (&state, questions, deadline, cancel);
        match self.run(kind, &chain, call, ctx).await {
            Ok(decision) => Outcome::Decided(decision),
            Err(failure) => Outcome::Fallback(failure.reason),
        }
    }

    /// Runs the gates, then books the outcome: spend, drift, ledger row.
    pub(super) async fn run(
        &self,
        kind: DecisionKind,
        chain: &Chain,
        (state, questions, deadline, cancel): Call<'_>,
        ctx: &DecisionContext<'_>,
    ) -> Result<Decision, Failure> {
        let settings = self.settings.read().unwrap().clone();
        let started = Instant::now();
        let result = self
            .gated(kind, chain, state, questions, deadline, cancel)
            .await;
        let late = result
            .as_ref()
            .ok()
            .zip(ctx.act_within)
            .is_some_and(|(d, within)| u128::from(d.latency_ms) > within.as_millis());
        if let Ok(decision) = &result {
            self.budget
                .lock()
                .unwrap()
                .spend(self.clock.today(), decision.cost_usd);
            if let Some(model) = version_drift(decision) {
                *self.drift.lock().unwrap() = Some(model);
            }
        }
        let reading = result
            .as_ref()
            .ok()
            .zip(ctx.interpret)
            .map(|(d, interpret)| interpret(&d.answers));
        let mut record = record_for(kind, &settings, state, questions, &result);
        record.session_id.clone_from(&ctx.session_id);
        // A fallback still took time: a timeout used to read "0 ms".
        if result.is_err() {
            record.latency_ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
        }
        if late {
            record.fallback_reason = Some(FallbackReason::Late);
        }
        match &reading {
            Some(Reading::Act { action, thresholds }) => {
                record.action = Some(action.clone());
                record.thresholds = Some(thresholds.clone());
            }
            // The answers stay in the row: contradictions are eval data.
            Some(Reading::Contradiction) | None => {}
        }
        let contradicted = reading == Some(Reading::Contradiction);
        if contradicted {
            record.fallback_reason = Some(FallbackReason::Contradiction);
        }
        persist(&self.ledger, record, ctx.logged.clone());
        if contradicted || late {
            let reason = if contradicted {
                FallbackReason::Contradiction
            } else {
                FallbackReason::Late
            };
            return Err(Failure {
                reason,
                detail: None,
            });
        }
        result
    }

    pub(super) async fn gated(
        &self,
        kind: DecisionKind,
        chain: &Chain,
        state: &SafeState,
        questions: &QuestionSet,
        deadline: Duration,
        cancel: &CancellationToken,
    ) -> Result<Decision, Failure> {
        let fail = |reason, detail: Option<String>| Failure { reason, detail };
        // The deadline covers the whole call, the shared ledger's read
        // included: `state.db` is SQLite another deacon writes to, and a busy
        // file can hold a read for seconds (critic round 2 #6).
        let at = Instant::now() + deadline;
        questions
            .validate()
            .map_err(|e| fail(FallbackReason::Error, Some(e)))?;
        let ledger = std::sync::Arc::clone(&self.ledger);
        let read = tokio::time::timeout_at(
            at,
            tokio::task::spawn_blocking(move || ledger.spent_today()),
        );
        let spent_elsewhere = tokio::select! {
            read = read => read.ok().and_then(Result::ok).flatten(),
            () = cancel.cancelled() => return Err(fail(FallbackReason::Cancelled, None)),
        };
        // Too little time left for an answer to arrive: not worth paying for,
        // and its timeout would count against a healthy route's breaker
        // (critic round 3 #10).
        if at.saturating_duration_since(Instant::now()) < MIN_CALL_TIME {
            return Err(fail(FallbackReason::Timeout, None));
        }
        // A block, not drop(): the guard must not be alive across an await.
        let fits = {
            let mut budget = self.budget.lock().unwrap();
            if let Some(spent) = spent_elsewhere {
                budget.observe(self.clock.today(), spent);
            }
            budget.allows(self.clock.today())
        };
        if !fits {
            return Err(fail(FallbackReason::Budget, None));
        }
        let key = DecisionCache::key(questions.version, state.sha256());
        let ttl = kind.cache_ttl();
        if let Some(hit) = self.cache.lock().unwrap().get(&key, ttl, Instant::now()) {
            return Ok(Decision {
                latency_ms: 0,
                cost_usd: 0.0,
                ..hit
            });
        }
        if !self.limiter.lock().unwrap().try_take(Instant::now()) {
            return Err(fail(FallbackReason::RateLimit, None));
        }
        // The backend times itself out at `at` and the chain records that
        // against its breaker. The outer timer is only a safety net, a little
        // later: racing it to the same instant let it drop the call first,
        // which counted as "abandoned" and never tripped the breaker (a hung
        // primary was then retried at full cost on every turn).
        let decision = tokio::select! {
            result = chain.evaluate(state, questions, at) => result.map_err(|e| match e {
                ChainError::Unavailable => fail(FallbackReason::Breaker, None),
                ChainError::NoKey => fail(FallbackReason::NoKey, None),
                ChainError::Failed(error) => fail(error.fallback(), Some(format!("{error:?}"))),
            })?,
            () = tokio::time::sleep_until(at + SAFETY_NET) => return Err(fail(FallbackReason::Timeout, None)),
            () = cancel.cancelled() => return Err(fail(FallbackReason::Cancelled, None)),
        };
        self.cache
            .lock()
            .unwrap()
            .put(key, decision.clone(), ttl, Instant::now());
        Ok(decision)
    }
}

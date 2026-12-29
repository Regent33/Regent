//! `Gatekeeper` — the one entry point. Every path ends in a `Decision` or a
//! `FallbackReason`, and a fallback always means "do what Regent does today".
//!
//! Order of gates in [`Gatekeeper::decide`]: kill switch → mode → consent →
//! question-set check → budget → cache → rate limit → the chain, raced against
//! the deadline and the turn's cancellation. Nothing is sent before every gate
//! in front of the chain has passed.

use super::chain::{BackendStatus, Chain};
use super::reliability::budget::{Budget, RateLimiter};
use super::reliability::cache::DecisionCache;
use crate::domain::contracts::{Clock, DecisionBackend, LedgerSink};
use crate::domain::entities::answer::{BackendId, Decision, DecisionKind, FallbackReason, Outcome};
use crate::domain::entities::context::DecisionContext;
use crate::domain::entities::question::QuestionSet;
use crate::domain::entities::safe_state::SafeState;
use crate::domain::entities::settings::{Mode, Settings};
use serde::Serialize;
use std::sync::{Arc, Mutex, RwLock};
use tokio::time::Duration;
use tokio_util::sync::CancellationToken;

/// `REGENT_GATEKEEPER=off` forces every decision to fall back, whatever the
/// config says. Read on every call, so it works on a running deacon. (Here,
/// not in `domain`: it reads the process environment.)
#[must_use]
pub fn kill_switch_on() -> bool {
    std::env::var("REGENT_GATEKEEPER").is_ok_and(|v| v.trim().eq_ignore_ascii_case("off"))
}

/// What went wrong, for the owner's test/bench surfaces.
#[derive(Debug, Clone, PartialEq)]
pub struct Failure {
    pub reason: FallbackReason,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GatekeeperStatus {
    pub mode: Mode,
    pub consent: bool,
    pub kill_switch: bool,
    pub backends: Vec<BackendStatus>,
    pub spent_today_usd: f64,
    pub daily_budget_usd: f64,
    /// The last answering model that did not match its pin — recalibrate.
    pub model_drift: Option<String>,
}

pub struct Gatekeeper {
    settings: RwLock<Settings>,
    chain: RwLock<Arc<Chain>>,
    budget: Mutex<Budget>,
    limiter: Mutex<RateLimiter>,
    cache: Mutex<DecisionCache>,
    drift: Mutex<Option<String>>,
    ledger: Arc<dyn LedgerSink>,
    clock: Arc<dyn Clock>,
}

impl Gatekeeper {
    /// `spent_today` seeds the budget from the ledger so a restart can't reset it.
    #[must_use]
    pub fn new(
        settings: Settings,
        backends: Vec<Arc<dyn DecisionBackend>>,
        ledger: Arc<dyn LedgerSink>,
        clock: Arc<dyn Clock>,
        spent_today: f64,
    ) -> Self {
        Self {
            budget: Mutex::new(Budget::new(
                settings.daily_budget_usd,
                clock.today(),
                spent_today,
            )),
            limiter: Mutex::new(RateLimiter::new(settings.rate_limit_per_min)),
            chain: RwLock::new(Arc::new(Chain::new(backends))),
            settings: RwLock::new(settings),
            cache: Mutex::default(),
            drift: Mutex::default(),
            ledger,
            clock,
        }
    }

    /// Settings-only change (mode, consent, budget, limits): the routes and
    /// their breakers stay. Rebuilding them on every unrelated config write
    /// re-armed a breaker that had just opened on a dead route.
    pub fn update_settings(&self, settings: Settings) {
        self.budget
            .lock()
            .unwrap()
            .set_cap(settings.daily_budget_usd);
        self.limiter
            .lock()
            .unwrap()
            .set_limit(settings.rate_limit_per_min);
        *self.settings.write().unwrap() = settings;
    }

    /// Live config change: new settings and backends, fresh breakers; today's
    /// spend is kept.
    pub fn reconfigure(&self, settings: Settings, backends: Vec<Arc<dyn DecisionBackend>>) {
        self.budget
            .lock()
            .unwrap()
            .set_cap(settings.daily_budget_usd);
        self.limiter
            .lock()
            .unwrap()
            .set_limit(settings.rate_limit_per_min);
        *self.chain.write().unwrap() = Arc::new(Chain::new(backends));
        *self.settings.write().unwrap() = settings;
    }

    #[must_use]
    pub fn mode(&self) -> Mode {
        self.settings.read().unwrap().mode
    }

    #[must_use]
    pub fn status(&self) -> GatekeeperStatus {
        let settings = self.settings.read().unwrap().clone();
        let budget = self.budget.lock().unwrap();
        GatekeeperStatus {
            mode: settings.mode,
            consent: settings.consent,
            kill_switch: kill_switch_on(),
            backends: self.chain.read().unwrap().status(),
            spent_today_usd: budget.spent_on(self.clock.today()),
            daily_budget_usd: budget.cap(),
            model_drift: self.drift.lock().unwrap().clone(),
        }
    }

    /// A runtime decision (turn setup, triage, …): gated on mode and consent.
    /// [`Gatekeeper::decide_with`] also names the session and reads the
    /// answers into an action for the ledger.
    pub async fn decide(
        &self,
        kind: DecisionKind,
        state: SafeState,
        questions: &QuestionSet,
        deadline: Duration,
        cancel: &CancellationToken,
    ) -> Outcome {
        let ctx = DecisionContext::default();
        self.decide_with(kind, state, questions, deadline, cancel, &ctx)
            .await
    }

    /// The owner's connection test: a canned state, no user data, so it skips
    /// mode and consent — but never the kill switch, budget or rate limit.
    /// `only` pins one backend (no failover) for per-backend test and bench.
    pub async fn probe(
        &self,
        only: Option<BackendId>,
        state: SafeState,
        questions: &QuestionSet,
        deadline: Duration,
        cancel: &CancellationToken,
    ) -> Result<Decision, Failure> {
        if kill_switch_on() {
            return Err(Failure {
                reason: FallbackReason::Off,
                detail: None,
            });
        }
        let chain = Arc::clone(&self.chain.read().unwrap());
        let chain = only.map_or(chain.clone(), |id| Arc::new(chain.only(id)));
        if let (Some(id), true) = (only, chain.is_empty()) {
            // Not "no key": the fix is to add the route, not a key.
            return Err(Failure {
                reason: FallbackReason::Error,
                detail: Some(format!("{} is not a configured route", id.as_str())),
            });
        }
        let ctx = DecisionContext::default();
        let call = (&state, questions, deadline, cancel);
        self.run(DecisionKind::Test, &chain, call, &ctx).await
    }
}

#[path = "gates.rs"]
mod gates;

#[cfg(test)]
#[path = "tests/gatekeeper.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/gatekeeper_failures.rs"]
mod failure_tests;

#[cfg(test)]
#[path = "tests/gatekeeper_settings.rs"]
mod settings_tests;

#[cfg(test)]
#[path = "tests/ledger_latency.rs"]
mod ledger_latency;

#[cfg(test)]
#[path = "tests/shadow_late.rs"]
mod shadow_late;

#[cfg(test)]
#[path = "tests/hostile_state.rs"]
mod hostile_state_tests;

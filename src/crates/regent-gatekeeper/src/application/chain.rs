//! The backend chain: the primary unless its breaker is open (or it has no
//! key), then the standby. No second attempt inside one call — deadlines are
//! too short — except when a backend fails FAST (DNS error, connection
//! refused) with at least 60% of the deadline left.

use super::reliability::breaker::{Breaker, BreakerState};
use crate::domain::contracts::{BackendError, DecisionBackend};
use crate::domain::entities::answer::{BackendId, Decision};
use crate::domain::entities::question::QuestionSet;
use crate::domain::entities::safe_state::SafeState;
use serde::Serialize;
use std::sync::{Arc, Mutex};
use tokio::time::Instant;

pub struct Link {
    backend: Arc<dyn DecisionBackend>,
    breaker: Mutex<Breaker>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ChainError {
    /// No backend could be asked: every one with a key has its breaker open.
    Unavailable,
    /// No backend has a key (or none is configured).
    NoKey,
    Failed(BackendError),
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BackendStatus {
    pub id: BackendId,
    pub model: String,
    pub has_key: bool,
    pub breaker: BreakerState,
}

#[derive(Clone, Default)]
pub struct Chain {
    links: Vec<Arc<Link>>,
}

/// Releases a half-open trial slot if the call is dropped mid-flight (the
/// turn was stopped, or the outer deadline fired). Without it the slot stays
/// taken and the breaker never lets another request through.
struct Trial<'a>(&'a Mutex<Breaker>, bool);

impl Drop for Trial<'_> {
    fn drop(&mut self) {
        if !self.1 {
            self.0.lock().unwrap().abandoned();
        }
    }
}

impl Chain {
    #[must_use]
    pub fn new(backends: Vec<Arc<dyn DecisionBackend>>) -> Self {
        let links = backends
            .into_iter()
            .map(|backend| {
                Arc::new(Link {
                    backend,
                    breaker: Mutex::default(),
                })
            })
            .collect();
        Self { links }
    }

    /// Just one backend, sharing its breaker with this chain (for the owner's
    /// per-backend test and bench).
    #[must_use]
    pub fn only(&self, id: BackendId) -> Self {
        let links = self
            .links
            .iter()
            .filter(|l| l.backend.id() == id)
            .cloned()
            .collect();
        Self { links }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.links.is_empty()
    }

    #[must_use]
    pub fn status(&self) -> Vec<BackendStatus> {
        let now = Instant::now();
        self.links
            .iter()
            .map(|l| BackendStatus {
                id: l.backend.id(),
                model: l.backend.model().to_owned(),
                has_key: l.backend.has_key(),
                breaker: l.breaker.lock().unwrap().state(now),
            })
            .collect()
    }

    pub async fn evaluate(
        &self,
        state: &SafeState,
        questions: &QuestionSet,
        deadline: Instant,
    ) -> Result<Decision, ChainError> {
        let total = deadline.saturating_duration_since(Instant::now());
        let mut last = None;
        for link in &self.links {
            if !link.backend.has_key() || !link.breaker.lock().unwrap().allow(Instant::now()) {
                continue;
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            let mut trial = Trial(&link.breaker, false);
            let result = link.backend.evaluate(state, questions, remaining).await;
            trial.1 = true;
            let now = Instant::now();
            let mut breaker = link.breaker.lock().unwrap();
            let error = match result {
                Ok(decision) => {
                    breaker.success();
                    return Ok(decision);
                }
                Err(error) => error,
            };
            match &error {
                BackendError::Unreachable(_) => breaker.unreachable(now),
                BackendError::Busy { retry_after_secs } => breaker.busy(now, *retry_after_secs),
                BackendError::NoKey => breaker.abandoned(),
                _ => breaker.failure(now),
            }
            let fast = matches!(error, BackendError::Unreachable(_))
                && deadline.saturating_duration_since(now) >= total.mul_f64(0.6);
            last = Some(error);
            if !fast {
                break;
            }
        }
        if let Some(error) = last {
            return Err(ChainError::Failed(error));
        }
        // Told apart for the owner: "set a key" and "wait a minute" are
        // different fixes.
        if self.links.iter().any(|l| l.backend.has_key()) {
            Err(ChainError::Unavailable)
        } else {
            Err(ChainError::NoKey)
        }
    }
}

#[cfg(test)]
#[path = "tests/chain.rs"]
mod tests;

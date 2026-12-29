//! Per-backend circuit breaker: 5 failures in 60 s open it for 60 s, then one
//! trial request is let through (half-open). A connect/DNS failure opens it at
//! once — offline is not worth probing five times. A 429/529 opens it for the
//! server's `Retry-After` when it gave one.

use serde::Serialize;
use std::collections::VecDeque;
use tokio::time::{Duration, Instant};

const WINDOW: Duration = Duration::from_secs(60);
const THRESHOLD: usize = 5;
const COOL_DOWN: Duration = Duration::from_secs(60);
/// A `Retry-After` is honored, but never for longer than this.
const MAX_BUSY: Duration = Duration::from_secs(300);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BreakerState {
    Closed,
    Open,
    HalfOpen,
}

#[derive(Debug, Default)]
pub struct Breaker {
    failures: VecDeque<Instant>,
    open_until: Option<Instant>,
    trial_in_flight: bool,
}

impl Breaker {
    #[must_use]
    pub fn state(&self, now: Instant) -> BreakerState {
        match self.open_until {
            Some(until) if now < until => BreakerState::Open,
            Some(_) => BreakerState::HalfOpen,
            None => BreakerState::Closed,
        }
    }

    /// Whether a request may go out now. In half-open, exactly one may.
    pub fn allow(&mut self, now: Instant) -> bool {
        match self.state(now) {
            BreakerState::Closed => true,
            BreakerState::Open => false,
            BreakerState::HalfOpen if self.trial_in_flight => false,
            BreakerState::HalfOpen => {
                self.trial_in_flight = true;
                true
            }
        }
    }

    pub fn success(&mut self) {
        *self = Self::default();
    }

    pub fn failure(&mut self, now: Instant) {
        if self.trial_in_flight {
            self.open_for(now, COOL_DOWN);
            return;
        }
        self.failures.push_back(now);
        while self.failures.front().is_some_and(|t| now - *t > WINDOW) {
            self.failures.pop_front();
        }
        if self.failures.len() >= THRESHOLD {
            self.open_for(now, COOL_DOWN);
        }
    }

    /// Offline: open now, no five-strike warm-up.
    pub fn unreachable(&mut self, now: Instant) {
        self.open_for(now, COOL_DOWN);
    }

    /// 429/529: back off for the server's hint, or the cool-down.
    pub fn busy(&mut self, now: Instant, retry_after_secs: Option<u64>) {
        let wait = retry_after_secs.map_or(COOL_DOWN, |s| Duration::from_secs(s).min(MAX_BUSY));
        self.open_for(now, wait);
    }

    /// A call that ended without an answer either way (the turn was stopped):
    /// release a half-open trial so the next call can make it.
    pub fn abandoned(&mut self) {
        self.trial_in_flight = false;
    }

    fn open_for(&mut self, now: Instant, wait: Duration) {
        self.failures.clear();
        self.open_until = Some(now + wait);
        self.trial_in_flight = false;
    }
}

#[cfg(test)]
#[path = "tests/breaker.rs"]
mod tests;

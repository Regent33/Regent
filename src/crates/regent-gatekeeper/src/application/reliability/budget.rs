//! Money and rate: a daily spend cap (default $0.50, owner-set) and a client
//! side requests-per-minute limit (default 300, a quarter of TypeSafe's
//! published 1,200, because those limits "can change without notice").

use std::collections::VecDeque;
use tokio::time::{Duration, Instant};

#[derive(Debug)]
pub struct Budget {
    cap_usd: f64,
    day: i64,
    spent_usd: f64,
    warned: bool,
}

impl Budget {
    /// `spent_today` seeds the day from the ledger, so a restart does not
    /// reset the cap.
    #[must_use]
    pub fn new(cap_usd: f64, today: i64, spent_today: f64) -> Self {
        Self {
            cap_usd,
            day: today,
            spent_usd: spent_today,
            warned: false,
        }
    }

    pub fn set_cap(&mut self, cap_usd: f64) {
        self.cap_usd = cap_usd;
        self.warned = false;
    }

    /// Whether another call fits today. Logs once per day when it does not.
    pub fn allows(&mut self, today: i64) -> bool {
        self.roll(today);
        let fits = self.spent_usd < self.cap_usd;
        if !fits && !self.warned {
            self.warned = true;
            tracing::warn!(
                cap_usd = self.cap_usd,
                spent_usd = self.spent_usd,
                "Gatekeeper layer daily budget reached; falling back until tomorrow"
            );
        }
        fits
    }

    /// Takes in what other processes spent today (from the shared ledger).
    /// Never lowers the count: a ledger write that failed must not refund it.
    pub fn observe(&mut self, today: i64, ledger_spent: f64) {
        self.roll(today);
        if ledger_spent.is_finite() {
            self.spent_usd = self.spent_usd.max(ledger_spent);
        }
    }

    pub fn spend(&mut self, today: i64, usd: f64) {
        self.roll(today);
        self.spent_usd += usd.max(0.0);
    }

    #[must_use]
    pub fn spent(&self) -> f64 {
        self.spent_usd
    }

    /// What `today` has spent so far, without rolling the day.
    #[must_use]
    pub fn spent_on(&self, today: i64) -> f64 {
        if today == self.day {
            self.spent_usd
        } else {
            0.0
        }
    }

    #[must_use]
    pub fn cap(&self) -> f64 {
        self.cap_usd
    }

    fn roll(&mut self, today: i64) {
        if today != self.day {
            self.day = today;
            self.spent_usd = 0.0;
            self.warned = false;
        }
    }
}

/// Sliding one-minute window.
#[derive(Debug)]
pub struct RateLimiter {
    per_minute: usize,
    sent: VecDeque<Instant>,
}

impl RateLimiter {
    #[must_use]
    pub fn new(per_minute: u32) -> Self {
        Self {
            per_minute: per_minute as usize,
            sent: VecDeque::new(),
        }
    }

    pub fn set_limit(&mut self, per_minute: u32) {
        self.per_minute = per_minute as usize;
    }

    /// Takes a slot if one is free.
    pub fn try_take(&mut self, now: Instant) -> bool {
        while self
            .sent
            .front()
            .is_some_and(|t| now - *t >= Duration::from_secs(60))
        {
            self.sent.pop_front();
        }
        if self.sent.len() >= self.per_minute {
            return false;
        }
        self.sent.push_back(now);
        true
    }
}

#[cfg(test)]
#[path = "tests/budget.rs"]
mod tests;

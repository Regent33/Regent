//! Fingerprint cache: the same question set over the same state gets the same
//! answer for a while ("thanks!" twice in ten minutes is one call). Keyed by
//! question-set version + the state's SHA-256, so a reworded question never
//! reuses an old answer. A zero TTL means never cache.

use crate::domain::entities::answer::Decision;
use std::collections::HashMap;
use tokio::time::{Duration, Instant};

/// Bounded so a stream of unique states can't grow it forever.
const MAX_ENTRIES: usize = 256;

#[derive(Debug, Default)]
pub struct DecisionCache {
    entries: HashMap<String, (Instant, Decision)>,
}

impl DecisionCache {
    #[must_use]
    pub fn key(version: &str, state_sha256: &str) -> String {
        format!("{version}:{state_sha256}")
    }

    pub fn get(&mut self, key: &str, ttl: Duration, now: Instant) -> Option<Decision> {
        if ttl.is_zero() {
            return None;
        }
        match self.entries.get(key) {
            Some((at, decision)) if now - *at < ttl => Some(decision.clone()),
            Some(_) => {
                self.entries.remove(key);
                None
            }
            None => None,
        }
    }

    pub fn put(&mut self, key: String, decision: Decision, ttl: Duration, now: Instant) {
        if ttl.is_zero() {
            return;
        }
        if self.entries.len() >= MAX_ENTRIES {
            // ponytail: evicts the oldest by scan; fine at 256 entries.
            if let Some(oldest) = self
                .entries
                .iter()
                .min_by_key(|(_, (at, _))| *at)
                .map(|(k, _)| k.clone())
            {
                self.entries.remove(&oldest);
            }
        }
        self.entries.insert(key, (now, decision));
    }
}

#[cfg(test)]
#[path = "tests/cache.rs"]
mod tests;

//! Per-user inbound rate limiter (W2.4 Layer A). A token bucket keyed by
//! `platform:user_id`, shared across the ingress planes (gateway runner +
//! deacon webhook/Discord) the same way `AuthPolicy` is. In-memory and
//! per-process — a restart resets buckets, and two processes don't share state
//! (acceptable for v1; the cap is a flood brake, not an accounting ledger).

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Instant;

/// A per-user token bucket. `check(key)` consumes one token and returns whether
/// the request is allowed. A limiter built with `per_minute(0)` is **disabled**
/// (always allows).
pub struct RateLimiter {
    /// Max burst (also the steady per-minute allowance).
    capacity: f64,
    /// Tokens refilled per second (`capacity / 60`).
    refill_per_sec: f64,
    buckets: Mutex<HashMap<String, Bucket>>,
}

struct Bucket {
    tokens: f64,
    last: Instant,
}

/// Messages a minute from one person when `REGENT_MESSAGES_PER_MIN` is unset:
/// more than anyone types, far less than a flood of paid model calls.
const DEFAULT_PER_MIN: u32 = 30;

/// Buckets kept before the full ones (nobody using them) are dropped, so
/// strangers with ever new ids can't grow the map without end.
const MAX_BUCKETS: usize = 10_000;

impl RateLimiter {
    /// Allow `per_min` messages per user per minute, permitting a full-minute
    /// burst. `0` disables the limiter (always allows).
    #[must_use]
    pub fn per_minute(per_min: u32) -> Self {
        Self {
            capacity: f64::from(per_min),
            refill_per_sec: f64::from(per_min) / 60.0,
            buckets: Mutex::new(HashMap::new()),
        }
    }

    /// The same for `n` an hour.
    #[must_use]
    pub fn per_hour(n: u32) -> Self {
        Self {
            refill_per_sec: f64::from(n) / 3600.0,
            ..Self::per_minute(n)
        }
    }

    /// Reads `REGENT_MESSAGES_PER_MIN` (per user); unset or invalid means
    /// [`DEFAULT_PER_MIN`], `0` disables the limit. The ingress planes build the limiter from this so the gateway and the
    /// deacon webhook share one knob, mirroring the auth env config.
    #[must_use]
    pub fn from_env() -> Self {
        let per_min = std::env::var("REGENT_MESSAGES_PER_MIN")
            .ok()
            .and_then(|v| v.trim().parse::<u32>().ok())
            .unwrap_or(DEFAULT_PER_MIN);
        Self::per_minute(per_min)
    }

    /// Consume one token for `key`. Returns `true` when allowed, `false` when the
    /// user has exhausted their bucket (rate-limited). A disabled limiter (`0`)
    /// always returns `true`.
    pub fn check(&self, key: &str) -> bool {
        if self.capacity <= 0.0 {
            return true; // disabled
        }
        let now = Instant::now();
        let mut buckets = self.buckets.lock().expect("rate mutex poisoned");
        if buckets.len() >= MAX_BUCKETS {
            buckets.retain(|_, b| {
                let gained = now.duration_since(b.last).as_secs_f64() * self.refill_per_sec;
                b.tokens + gained < self.capacity
            });
        }
        let bucket = buckets.entry(key.to_owned()).or_insert(Bucket {
            tokens: self.capacity,
            last: now,
        });
        let elapsed = now.duration_since(bucket.last).as_secs_f64();
        bucket.last = now;
        bucket.tokens = (bucket.tokens + elapsed * self.refill_per_sec).min(self.capacity);
        if bucket.tokens >= 1.0 {
            bucket.tokens -= 1.0;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_up_to_capacity_then_denies() {
        let rl = RateLimiter::per_minute(3); // bucket starts full at 3
        assert!(rl.check("slack:u1"));
        assert!(rl.check("slack:u1"));
        assert!(rl.check("slack:u1"));
        assert!(!rl.check("slack:u1"), "4th within the window is denied");
        // A different user has an independent bucket.
        assert!(rl.check("slack:u2"));
    }

    #[test]
    fn people_who_left_are_forgotten() {
        let rl = RateLimiter::per_minute(60_000); // a full bucket again in a moment
        for n in 0..MAX_BUCKETS {
            rl.check(&format!("telegram:{n}"));
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
        rl.check("telegram:new");
        assert_eq!(rl.buckets.lock().unwrap().len(), 1);
    }

    #[test]
    fn zero_is_disabled_and_never_limits() {
        let rl = RateLimiter::per_minute(0);
        for _ in 0..1000 {
            assert!(rl.check("anyone"));
        }
    }
}

//! Unit tests for `budget`.

use super::{Budget, RateLimiter};
use tokio::time::{Duration, Instant, advance};

#[test]
fn the_cap_stops_calls_until_the_day_rolls_over() {
    let mut b = Budget::new(0.50, 100, 0.49);
    assert!(b.allows(100));
    b.spend(100, 0.02);
    assert!(!b.allows(100));
    assert!(b.allows(101), "a new day starts at zero");
    assert_eq!(b.spent(), 0.0);
}

#[test]
fn spend_seeded_from_the_ledger_survives_a_restart() {
    let mut b = Budget::new(0.50, 7, 0.50);
    assert!(!b.allows(7));
}

#[tokio::test(start_paused = true)]
async fn the_rate_limit_is_a_sliding_minute() {
    let mut r = RateLimiter::new(2);
    assert!(r.try_take(Instant::now()));
    assert!(r.try_take(Instant::now()));
    assert!(!r.try_take(Instant::now()));
    advance(Duration::from_secs(60)).await;
    assert!(r.try_take(Instant::now()));
}

#[test]
fn the_ledger_can_raise_the_count_but_never_lower_it() {
    let mut b = Budget::new(0.50, 3, 0.20);
    b.observe(3, 0.10);
    assert_eq!(b.spent(), 0.20, "a ledger that lags never refunds");
    b.observe(3, 0.45);
    assert_eq!(b.spent(), 0.45);
    b.observe(3, f64::NAN);
    assert_eq!(b.spent(), 0.45);
}

/// Critic round 2 #11: the day only rolled on a spend or a check, so a
/// long-lived deacon with no calls since midnight reported yesterday's
/// spend as today's, and doctor said the budget was used up.
#[test]
fn a_new_day_reads_as_nothing_spent_before_any_call() {
    let mut b = Budget::new(0.50, 1, 0.0);
    b.spend(1, 0.50);
    assert_eq!(b.spent_on(1), 0.50);
    assert_eq!(b.spent_on(2), 0.0, "yesterday's spend is not today's");
}

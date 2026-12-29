//! Breaker open / half-open / close on a paused clock.

use super::{Breaker, BreakerState};
use tokio::time::{Duration, Instant, advance};

#[tokio::test(start_paused = true)]
async fn five_failures_in_a_minute_open_it_and_a_trial_closes_it() {
    let mut b = Breaker::default();
    for _ in 0..4 {
        assert!(b.allow(Instant::now()));
        b.failure(Instant::now());
    }
    assert_eq!(b.state(Instant::now()), BreakerState::Closed);
    b.failure(Instant::now());
    assert_eq!(b.state(Instant::now()), BreakerState::Open);
    assert!(!b.allow(Instant::now()));

    advance(Duration::from_secs(61)).await;
    assert_eq!(b.state(Instant::now()), BreakerState::HalfOpen);
    assert!(b.allow(Instant::now()), "one trial goes through");
    assert!(!b.allow(Instant::now()), "and only one");
    b.success();
    assert_eq!(b.state(Instant::now()), BreakerState::Closed);
}

#[tokio::test(start_paused = true)]
async fn a_failed_trial_reopens_for_another_cool_down() {
    let mut b = Breaker::default();
    b.unreachable(Instant::now());
    advance(Duration::from_secs(61)).await;
    assert!(b.allow(Instant::now()));
    b.failure(Instant::now());
    assert_eq!(b.state(Instant::now()), BreakerState::Open);
}

#[tokio::test(start_paused = true)]
async fn failures_older_than_the_window_do_not_count() {
    let mut b = Breaker::default();
    for _ in 0..4 {
        b.failure(Instant::now());
    }
    advance(Duration::from_secs(61)).await;
    b.failure(Instant::now());
    assert_eq!(b.state(Instant::now()), BreakerState::Closed);
}

#[tokio::test(start_paused = true)]
async fn offline_opens_at_once_and_busy_honors_retry_after() {
    let mut b = Breaker::default();
    b.unreachable(Instant::now());
    assert_eq!(b.state(Instant::now()), BreakerState::Open);

    let mut b = Breaker::default();
    b.busy(Instant::now(), Some(5));
    advance(Duration::from_secs(4)).await;
    assert_eq!(b.state(Instant::now()), BreakerState::Open);
    advance(Duration::from_secs(2)).await;
    assert_eq!(b.state(Instant::now()), BreakerState::HalfOpen);

    // A hostile Retry-After can't park the backend for a day.
    let mut b = Breaker::default();
    b.busy(Instant::now(), Some(86_400));
    advance(Duration::from_secs(301)).await;
    assert_eq!(b.state(Instant::now()), BreakerState::HalfOpen);
}

#[tokio::test(start_paused = true)]
async fn an_abandoned_trial_frees_the_slot() {
    let mut b = Breaker::default();
    b.unreachable(Instant::now());
    advance(Duration::from_secs(61)).await;
    assert!(b.allow(Instant::now()));
    b.abandoned();
    assert!(b.allow(Instant::now()));
}

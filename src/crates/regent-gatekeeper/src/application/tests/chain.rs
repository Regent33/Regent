//! Unit tests for the backend chain.

use super::{Chain, ChainError};
use crate::application::reliability::breaker::BreakerState;
use crate::domain::contracts::{BackendError, DecisionBackend};
use crate::domain::entities::answer::BackendId::{OpenRouter, TypeSafe};
use crate::tests::support::{FakeBackend, decision, questions, state};
use std::sync::Arc;
use tokio::time::{Duration, Instant};

const MS: fn(u64) -> Duration = Duration::from_millis;

fn chain(primary: &Arc<FakeBackend>, standby: &Arc<FakeBackend>) -> Chain {
    Chain::new(vec![
        primary.clone() as Arc<dyn DecisionBackend>,
        standby.clone() as Arc<dyn DecisionBackend>,
    ])
}

fn deadline() -> Instant {
    Instant::now() + MS(450)
}

#[tokio::test(start_paused = true)]
async fn the_primary_answers_when_healthy() {
    let p = Arc::new(FakeBackend::new(
        OpenRouter,
        vec![(MS(100), Ok(decision(OpenRouter)))],
    ));
    let s = Arc::new(FakeBackend::new(TypeSafe, vec![]));
    let d = chain(&p, &s)
        .evaluate(&state(), &questions(), deadline())
        .await
        .unwrap();
    assert_eq!(d.backend, OpenRouter);
    assert_eq!(s.calls(), 0);
}

#[tokio::test(start_paused = true)]
async fn a_fast_connect_failure_tries_the_standby_once() {
    let p = Arc::new(FakeBackend::new(
        OpenRouter,
        vec![(MS(5), Err(BackendError::Unreachable("dns".into())))],
    ));
    let s = Arc::new(FakeBackend::new(
        TypeSafe,
        vec![(MS(100), Ok(decision(TypeSafe)))],
    ));
    let c = chain(&p, &s);
    let d = c
        .evaluate(&state(), &questions(), deadline())
        .await
        .unwrap();
    assert_eq!(d.backend, TypeSafe);
    assert_eq!(
        c.status()[0].breaker,
        BreakerState::Open,
        "offline opens at once"
    );
}

#[tokio::test(start_paused = true)]
async fn a_slow_failure_does_not_retry() {
    // Unreachable, but only after 300 of 450 ms — under 60% left.
    let p = Arc::new(FakeBackend::new(
        OpenRouter,
        vec![(MS(300), Err(BackendError::Unreachable("reset".into())))],
    ));
    let s = Arc::new(FakeBackend::new(TypeSafe, vec![]));
    let err = chain(&p, &s)
        .evaluate(&state(), &questions(), deadline())
        .await
        .unwrap_err();
    assert_eq!(
        err,
        ChainError::Failed(BackendError::Unreachable("reset".into()))
    );
    assert_eq!(s.calls(), 0);
}

#[tokio::test(start_paused = true)]
async fn timeouts_and_bad_keys_do_not_fail_over() {
    let p = Arc::new(FakeBackend::new(
        OpenRouter,
        vec![(MS(900), Ok(decision(OpenRouter)))],
    ));
    let s = Arc::new(FakeBackend::new(TypeSafe, vec![]));
    let err = chain(&p, &s)
        .evaluate(&state(), &questions(), deadline())
        .await
        .unwrap_err();
    assert_eq!(err, ChainError::Failed(BackendError::Timeout));

    let p = Arc::new(FakeBackend::new(
        OpenRouter,
        vec![(MS(5), Err(BackendError::Auth))],
    ));
    let err = chain(&p, &s)
        .evaluate(&state(), &questions(), deadline())
        .await
        .unwrap_err();
    assert_eq!(err, ChainError::Failed(BackendError::Auth));
    assert_eq!(s.calls(), 0);
}

#[tokio::test(start_paused = true)]
async fn a_keyless_primary_is_skipped_and_no_keys_is_unavailable() {
    let mut p = FakeBackend::new(OpenRouter, vec![]);
    p.key = false;
    let p = Arc::new(p);
    let s = Arc::new(FakeBackend::new(
        TypeSafe,
        vec![(MS(50), Ok(decision(TypeSafe)))],
    ));
    let c = chain(&p, &s);
    assert_eq!(
        c.evaluate(&state(), &questions(), deadline())
            .await
            .unwrap()
            .backend,
        TypeSafe
    );

    let mut s = FakeBackend::new(TypeSafe, vec![]);
    s.key = false;
    let c = chain(&p, &Arc::new(s));
    assert_eq!(
        c.evaluate(&state(), &questions(), deadline()).await,
        Err(ChainError::NoKey)
    );
}

#[tokio::test(start_paused = true)]
async fn a_429_parks_the_primary_so_the_next_call_uses_the_standby() {
    let busy = Err(BackendError::Busy {
        retry_after_secs: Some(30),
    });
    let p = Arc::new(FakeBackend::new(OpenRouter, vec![(MS(5), busy)]));
    let s = Arc::new(FakeBackend::new(
        TypeSafe,
        vec![(MS(50), Ok(decision(TypeSafe)))],
    ));
    let c = chain(&p, &s);
    let err = c
        .evaluate(&state(), &questions(), deadline())
        .await
        .unwrap_err();
    assert!(matches!(err, ChainError::Failed(BackendError::Busy { .. })));
    let d = c
        .evaluate(&state(), &questions(), deadline())
        .await
        .unwrap();
    assert_eq!(d.backend, TypeSafe);
    assert_eq!(p.calls(), 1, "the parked primary was not asked again");
}

#[tokio::test(start_paused = true)]
async fn a_dropped_half_open_trial_frees_the_breaker() {
    let p = Arc::new(FakeBackend::new(
        OpenRouter,
        vec![
            (MS(5), Err(BackendError::Unreachable("down".into()))),
            (MS(400), Ok(decision(OpenRouter))),
            (MS(10), Ok(decision(OpenRouter))),
        ],
    ));
    let c = Chain::new(vec![p.clone() as Arc<dyn DecisionBackend>]);
    let _ = c.evaluate(&state(), &questions(), deadline()).await;
    tokio::time::advance(Duration::from_secs(61)).await;
    // The half-open trial starts, then the turn is stopped mid-call.
    let (s, q) = (state(), questions());
    let _ = tokio::time::timeout(MS(50), c.evaluate(&s, &q, deadline())).await;
    let d = c.evaluate(&state(), &questions(), deadline()).await;
    assert!(
        d.is_ok(),
        "the stopped trial must not wedge the breaker: {d:?}"
    );
}

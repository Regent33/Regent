//! `Gatekeeper` failure paths: Jev down, slow, rate-limited, refusing the key,
//! stopped mid-call, over budget. Each falls back — never "allow".

use super::tests::{DEADLINE, decide, live, quick, rig};
use crate::domain::contracts::BackendError;
use crate::domain::entities::answer::BackendId::{OpenRouter, TypeSafe};
use crate::domain::entities::answer::{DecisionKind, FallbackReason, Outcome};
use crate::domain::entities::settings::Settings;
use crate::tests::support::{FakeBackend, questions, state};
use tokio::time::Duration;
use tokio_util::sync::CancellationToken;

#[tokio::test(start_paused = true)]
async fn jev_down_everywhere_falls_back_then_stops_trying() {
    let down = || {
        (
            Duration::from_millis(5),
            Err(BackendError::Unreachable("connection refused".into())),
        )
    };
    let r = rig(
        live(),
        FakeBackend::new(OpenRouter, vec![down()]),
        FakeBackend::new(TypeSafe, vec![down()]),
    );
    assert_eq!(decide(&r).await, Outcome::Fallback(FallbackReason::Error));
    // Both breakers are open now: the next turn does not even try.
    assert_eq!(decide(&r).await, Outcome::Fallback(FallbackReason::Breaker));
    assert_eq!(r.primary.calls() + r.standby.calls(), 2);
}

#[tokio::test(start_paused = true)]
async fn a_slow_backend_times_out_at_the_deadline() {
    let r = rig(
        live(),
        FakeBackend::new(OpenRouter, vec![quick(5_000)]),
        FakeBackend::new(TypeSafe, vec![]),
    );
    let started = tokio::time::Instant::now();
    assert_eq!(decide(&r).await, Outcome::Fallback(FallbackReason::Timeout));
    assert!(started.elapsed() <= DEADLINE + Duration::from_millis(1));
}

#[tokio::test(start_paused = true)]
async fn rate_limited_and_invalid_key_fall_back_with_their_reason() {
    let busy = (
        Duration::from_millis(5),
        Err(BackendError::Busy {
            retry_after_secs: Some(2),
        }),
    );
    let r = rig(
        live(),
        FakeBackend::new(OpenRouter, vec![busy]),
        FakeBackend::new(TypeSafe, vec![]),
    );
    assert_eq!(decide(&r).await, Outcome::Fallback(FallbackReason::Busy));

    let auth = (Duration::from_millis(5), Err(BackendError::Auth));
    let r = rig(
        live(),
        FakeBackend::new(OpenRouter, vec![auth]),
        FakeBackend::new(TypeSafe, vec![]),
    );
    assert_eq!(decide(&r).await, Outcome::Fallback(FallbackReason::Error));
    assert_eq!(r.ledger.rows(1).await[0].error.as_deref(), Some("Auth"));
}

#[tokio::test(start_paused = true)]
async fn a_stopped_turn_cancels_the_call() {
    let r = rig(
        live(),
        FakeBackend::new(OpenRouter, vec![quick(400)]),
        FakeBackend::new(TypeSafe, vec![]),
    );
    let cancel = CancellationToken::new();
    let stop = cancel.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(20)).await;
        stop.cancel();
    });
    let started = tokio::time::Instant::now();
    let out =
        r.gk.decide(DecisionKind::Test, state(), &questions(), DEADLINE, &cancel)
            .await;
    assert_eq!(out, Outcome::Fallback(FallbackReason::Cancelled));
    assert!(
        started.elapsed() < Duration::from_millis(50),
        "cancel lands within 50 ms"
    );
}

#[tokio::test(start_paused = true)]
async fn the_daily_budget_and_rate_limit_cut_off_before_sending() {
    let settings = Settings {
        daily_budget_usd: 0.000_05,
        ..live()
    };
    let r = rig(
        settings,
        FakeBackend::new(OpenRouter, vec![quick(5), quick(5)]),
        FakeBackend::new(TypeSafe, vec![]),
    );
    assert!(matches!(decide(&r).await, Outcome::Decided(_)));
    assert!(
        matches!(decide(&r).await, Outcome::Decided(_)),
        "still under the cap"
    );
    assert_eq!(decide(&r).await, Outcome::Fallback(FallbackReason::Budget));
    assert_eq!(r.primary.calls(), 2);

    let settings = Settings {
        rate_limit_per_min: 1,
        ..live()
    };
    let r = rig(
        settings,
        FakeBackend::new(OpenRouter, vec![quick(5)]),
        FakeBackend::new(TypeSafe, vec![]),
    );
    decide(&r).await;
    assert_eq!(
        decide(&r).await,
        Outcome::Fallback(FallbackReason::RateLimit)
    );
}

#[tokio::test(start_paused = true)]
async fn an_invalid_question_set_is_an_error_not_a_request() {
    let r = rig(
        live(),
        FakeBackend::new(OpenRouter, vec![]),
        FakeBackend::new(TypeSafe, vec![]),
    );
    let mut bad = questions();
    bad.questions.clear();
    let out =
        r.gk.decide(
            DecisionKind::Test,
            state(),
            &bad,
            DEADLINE,
            &CancellationToken::new(),
        )
        .await;
    assert_eq!(out, Outcome::Fallback(FallbackReason::Error));
    assert_eq!(r.primary.calls(), 0);
}

/// A route that keeps timing out must trip its breaker, so later turns stop
/// paying the full deadline for it and the standby answers instead. The
/// backend's own timer fires a moment after the gatekeeper's deadline, as a
/// real HTTP client's does.
#[tokio::test(start_paused = true)]
async fn repeated_timeouts_open_the_breaker_and_the_standby_takes_over() {
    use crate::tests::support::decision;
    let slow = || (Duration::from_secs(5), Ok(decision(OpenRouter)));
    let mut primary = FakeBackend::new(OpenRouter, (0..6).map(|_| slow()).collect());
    primary.lag = Duration::from_millis(1);
    let standby = FakeBackend::new(
        TypeSafe,
        vec![(Duration::from_millis(50), Ok(decision(TypeSafe)))],
    );
    let r = rig(live(), primary, standby);
    for _ in 0..5 {
        assert_eq!(decide(&r).await, Outcome::Fallback(FallbackReason::Timeout));
    }
    let Outcome::Decided(d) = decide(&r).await else {
        panic!("the standby should answer once the primary's breaker is open");
    };
    assert_eq!(d.backend, TypeSafe);
    assert_eq!(r.primary.calls(), 5, "the open breaker is not asked again");
}

/// Critic round 1: the daily cap holds across processes. Another deacon (the
/// App's, say) already spent today's budget; this one learns it from the
/// shared ledger before sending anything.
#[tokio::test(start_paused = true)]
async fn spend_by_another_process_counts_against_the_cap() {
    use crate::domain::contracts::{DecisionRecord, LedgerSink};
    use crate::tests::support::Calendar;
    struct SpentElsewhere;
    impl LedgerSink for SpentElsewhere {
        fn record(&self, _: &DecisionRecord) -> Option<i64> {
            None
        }
        fn spent_today(&self) -> Option<f64> {
            Some(0.50)
        }
    }
    let primary = std::sync::Arc::new(FakeBackend::new(OpenRouter, vec![quick(5)]));
    let gk = super::Gatekeeper::new(
        live(),
        vec![primary.clone() as _],
        std::sync::Arc::new(SpentElsewhere),
        std::sync::Arc::new(Calendar::default()),
        0.0,
    );
    let out = gk
        .decide(
            DecisionKind::Test,
            state(),
            &questions(),
            DEADLINE,
            &CancellationToken::new(),
        )
        .await;
    assert_eq!(out, Outcome::Fallback(FallbackReason::Budget));
    assert_eq!(primary.calls(), 0, "nothing sent over the shared cap");
}

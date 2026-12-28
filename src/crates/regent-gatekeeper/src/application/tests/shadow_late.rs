//! Shadow waits past the acting deadline to learn Jev's real speed and
//! answers. Live 2026-10-19: every turn timed out at 450 ms (Jev took 0.9 to
//! 1.3 s), the ledger kept nothing but "timeout, 0 ms", and nothing could be
//! checked.

use super::tests::{live, rig};
use crate::domain::contracts::BackendError;
use crate::domain::entities::answer::BackendId::{OpenRouter, TypeSafe};
use crate::domain::entities::answer::{Decision, DecisionKind, FallbackReason, Outcome};
use crate::domain::entities::context::DecisionContext;
use crate::tests::support::{FakeBackend, decision, questions, state};
use tokio::time::Duration;
use tokio_util::sync::CancellationToken;

fn answered_in(ms: u64) -> (Duration, Result<Decision, BackendError>) {
    let d = Decision {
        latency_ms: u32::try_from(ms).unwrap(),
        ..decision(OpenRouter)
    };
    (Duration::from_millis(ms), Ok(d))
}

#[tokio::test(start_paused = true)]
async fn a_late_answer_is_kept_and_booked_as_late() {
    let r = rig(
        live(),
        FakeBackend::new(OpenRouter, vec![answered_in(900)]),
        FakeBackend::new(TypeSafe, vec![]),
    );
    let ctx = DecisionContext {
        act_within: Some(Duration::from_millis(450)),
        ..DecisionContext::default()
    };
    let wait = Duration::from_millis(2500);
    let out =
        r.gk.decide_with(
            DecisionKind::Test,
            state(),
            &questions(),
            wait,
            &CancellationToken::new(),
            &ctx,
        )
        .await;
    assert_eq!(
        out,
        Outcome::Fallback(FallbackReason::Late),
        "too slow to act on"
    );
    let rows = r.ledger.rows(1).await;
    assert_eq!(rows[0].fallback_reason, Some(FallbackReason::Late));
    assert_eq!(rows[0].latency_ms, 900, "its real speed");
    assert!(rows[0].answers.is_some(), "its answers, to check later");
}

#[tokio::test(start_paused = true)]
async fn an_answer_inside_the_deadline_is_a_decision() {
    let r = rig(
        live(),
        FakeBackend::new(OpenRouter, vec![answered_in(300)]),
        FakeBackend::new(TypeSafe, vec![]),
    );
    let ctx = DecisionContext {
        act_within: Some(Duration::from_millis(450)),
        ..DecisionContext::default()
    };
    let wait = Duration::from_millis(2500);
    let out =
        r.gk.decide_with(
            DecisionKind::Test,
            state(),
            &questions(),
            wait,
            &CancellationToken::new(),
            &ctx,
        )
        .await;
    assert!(matches!(out, Outcome::Decided(_)), "{out:?}");
}

#[tokio::test(start_paused = true)]
async fn a_timeout_records_how_long_it_waited() {
    let r = rig(
        live(),
        FakeBackend::new(OpenRouter, vec![answered_in(5_000)]),
        FakeBackend::new(TypeSafe, vec![]),
    );
    let deadline = Duration::from_millis(450);
    let out =
        r.gk.decide_with(
            DecisionKind::Test,
            state(),
            &questions(),
            deadline,
            &CancellationToken::new(),
            &DecisionContext::default(),
        )
        .await;
    assert_eq!(out, Outcome::Fallback(FallbackReason::Timeout));
    let rows = r.ledger.rows(1).await;
    assert!(
        rows[0].latency_ms >= 450,
        "not 0 ms: {}",
        rows[0].latency_ms
    );
}

//! `Gatekeeper` under changing settings: reconfiguring, probing a route that
//! isn't configured, and a settings change beside an open breaker. Split from
//! `tests/gatekeeper.rs` (file-size rule); shares its rig.

use super::tests::{DEADLINE, decide, live, quick, rig};
use crate::domain::contracts::BackendError;
use crate::domain::entities::answer::BackendId::{OpenRouter, TypeSafe};
use crate::domain::entities::answer::{FallbackReason, Outcome};
use crate::domain::entities::settings::{Mode, Settings};
use crate::tests::support::{FakeBackend, questions, state};
use tokio::time::Duration;
use tokio_util::sync::CancellationToken;

#[tokio::test(start_paused = true)]
async fn reconfiguring_keeps_todays_spend() {
    let r = rig(
        live(),
        FakeBackend::new(OpenRouter, vec![quick(5)]),
        FakeBackend::new(TypeSafe, vec![]),
    );
    decide(&r).await;
    let spent = r.gk.status().spent_today_usd;
    r.gk.reconfigure(
        Settings {
            mode: Mode::On,
            ..live()
        },
        vec![],
    );
    assert_eq!(r.gk.status().spent_today_usd, spent);
    assert_eq!(r.gk.mode(), Mode::On);
    assert_eq!(
        decide(&r).await,
        Outcome::Fallback(FallbackReason::NoKey),
        "no backends"
    );
}

/// Critic round 1: testing a route that isn't configured says so, instead of
/// telling the owner to save a key.
#[tokio::test(start_paused = true)]
async fn probing_an_unconfigured_route_says_so() {
    let r = rig(
        live(),
        FakeBackend::new(OpenRouter, vec![]),
        FakeBackend::new(TypeSafe, vec![]),
    );
    r.gk.reconfigure(live(), vec![r.primary.clone() as _]);
    let err =
        r.gk.probe(
            Some(TypeSafe),
            state(),
            &questions(),
            DEADLINE,
            &CancellationToken::new(),
        )
        .await
        .unwrap_err();
    assert_eq!(err.reason, FallbackReason::Error);
    assert_eq!(
        err.detail.as_deref(),
        Some("typesafe is not a configured route")
    );
    assert_eq!(r.primary.calls(), 0);
}

/// Critic round 1: an unrelated settings change keeps the routes and their
/// breakers, so a dead route stays paused.
#[tokio::test(start_paused = true)]
async fn a_settings_change_keeps_an_open_breaker() {
    use crate::application::reliability::breaker::BreakerState;
    let down = (
        Duration::from_millis(5),
        Err(BackendError::Unreachable("refused".into())),
    );
    let r = rig(
        live(),
        FakeBackend::new(OpenRouter, vec![down]),
        FakeBackend::new(TypeSafe, vec![]),
    );
    // Pinned to the primary: an unreachable route opens its breaker at once.
    let _ =
        r.gk.probe(
            Some(OpenRouter),
            state(),
            &questions(),
            DEADLINE,
            &CancellationToken::new(),
        )
        .await;
    assert_eq!(r.gk.status().backends[0].breaker, BreakerState::Open);
    r.gk.update_settings(Settings {
        daily_budget_usd: 2.0,
        ..live()
    });
    assert_eq!(
        r.gk.status().backends[0].breaker,
        BreakerState::Open,
        "still paused"
    );
    assert_eq!(r.gk.status().daily_budget_usd, 2.0);
}

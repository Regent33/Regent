//! Unit tests for `Gatekeeper`: every gate, every failure, the ledger row.

use super::Gatekeeper;
use crate::domain::contracts::{BackendError, DecisionBackend};
use crate::domain::entities::answer::BackendId::{OpenRouter, TypeSafe};
use crate::domain::entities::answer::{DecisionKind, FallbackReason, Outcome};
use crate::domain::entities::settings::{Mode, Settings};
use crate::tests::support::{Calendar, FakeBackend, Ledger, decision, questions, state};
use std::sync::Arc;
use tokio::time::Duration;
use tokio_util::sync::CancellationToken;

pub(super) const DEADLINE: Duration = Duration::from_millis(450);

pub(super) fn live() -> Settings {
    Settings {
        mode: Mode::Shadow,
        consent: true,
        ..Settings::default()
    }
}

pub(super) struct Rig {
    pub(super) gk: Gatekeeper,
    pub(super) primary: Arc<FakeBackend>,
    pub(super) standby: Arc<FakeBackend>,
    pub(super) ledger: Arc<Ledger>,
}

pub(super) fn rig(settings: Settings, primary: FakeBackend, standby: FakeBackend) -> Rig {
    let (primary, standby) = (Arc::new(primary), Arc::new(standby));
    let ledger = Arc::new(Ledger::default());
    let backends = vec![
        primary.clone() as Arc<dyn DecisionBackend>,
        standby.clone() as _,
    ];
    let gk = Gatekeeper::new(
        settings,
        backends,
        ledger.clone(),
        Arc::new(Calendar::default()),
        0.0,
    );
    Rig {
        gk,
        primary,
        standby,
        ledger,
    }
}

pub(super) fn quick(
    ms: u64,
) -> (
    Duration,
    Result<crate::domain::entities::answer::Decision, BackendError>,
) {
    (Duration::from_millis(ms), Ok(decision(OpenRouter)))
}

pub(super) async fn decide(r: &Rig) -> Outcome {
    r.gk.decide(
        DecisionKind::Test,
        state(),
        &questions(),
        DEADLINE,
        &CancellationToken::new(),
    )
    .await
}

#[tokio::test(start_paused = true)]
async fn off_by_default_sends_nothing() {
    let r = rig(
        Settings::default(),
        FakeBackend::new(OpenRouter, vec![]),
        FakeBackend::new(TypeSafe, vec![]),
    );
    assert_eq!(decide(&r).await, Outcome::Fallback(FallbackReason::Off));
    assert_eq!(r.primary.calls() + r.standby.calls(), 0);
    assert!(
        r.ledger.0.lock().unwrap().is_empty(),
        "nothing asked, nothing logged as sent"
    );
}

#[tokio::test(start_paused = true)]
async fn shadow_without_consent_sends_nothing() {
    let settings = Settings {
        mode: Mode::Shadow,
        ..Settings::default()
    };
    let r = rig(
        settings,
        FakeBackend::new(OpenRouter, vec![]),
        FakeBackend::new(TypeSafe, vec![]),
    );
    assert_eq!(decide(&r).await, Outcome::Fallback(FallbackReason::Consent));
    assert_eq!(r.primary.calls(), 0);
}

#[tokio::test(start_paused = true)]
async fn a_decision_is_logged_with_model_and_answers_but_not_the_state() {
    let r = rig(
        live(),
        FakeBackend::new(OpenRouter, vec![quick(120)]),
        FakeBackend::new(TypeSafe, vec![]),
    );
    let Outcome::Decided(d) = decide(&r).await else {
        panic!("expected a decision")
    };
    assert_eq!(d.backend, OpenRouter);
    let rows = r.ledger.rows(1).await;
    let row = &rows[0];
    assert_eq!(row.model_requested.as_deref(), Some("typesafe/jev-1.13"));
    assert_eq!(row.model_answered.as_deref(), Some("jev-1.13.0"));
    assert!(row.answers.as_ref().unwrap().contains_key("greeting"));
    assert_eq!(row.state_fields, ["user_message"]);
    assert_eq!(
        row.state_json, None,
        "state text stays out unless keep_state_locally"
    );
    assert_eq!(row.fallback_reason, None);
    assert_eq!(r.gk.status().spent_today_usd, d.cost_usd);
}

#[tokio::test(start_paused = true)]
async fn keep_state_locally_puts_the_redacted_state_in_the_ledger() {
    let settings = Settings {
        keep_state_locally: true,
        ..live()
    };
    let r = rig(
        settings,
        FakeBackend::new(OpenRouter, vec![quick(10)]),
        FakeBackend::new(TypeSafe, vec![]),
    );
    decide(&r).await;
    assert!(r.ledger.rows(1).await[0].state_json.is_some());
}

#[tokio::test(start_paused = true)]
async fn the_owners_probe_skips_mode_and_consent_and_can_pin_a_backend() {
    let r = rig(
        Settings::default(),
        FakeBackend::new(OpenRouter, vec![]),
        FakeBackend::new(
            TypeSafe,
            vec![(Duration::from_millis(5), Ok(decision(TypeSafe)))],
        ),
    );
    let d =
        r.gk.probe(
            Some(TypeSafe),
            state(),
            &questions(),
            DEADLINE,
            &CancellationToken::new(),
        )
        .await
        .unwrap();
    assert_eq!(d.backend, TypeSafe);
    assert_eq!(r.primary.calls(), 0);
}

#[tokio::test(start_paused = true)]
async fn a_different_answering_version_flags_recalibration() {
    let mut drifted = decision(OpenRouter);
    drifted.model_answered = "jev-1.14.0".into();
    let r = rig(
        live(),
        FakeBackend::new(OpenRouter, vec![(Duration::from_millis(5), Ok(drifted))]),
        FakeBackend::new(TypeSafe, vec![]),
    );
    assert_eq!(r.gk.status().model_drift, None);
    decide(&r).await;
    assert_eq!(r.gk.status().model_drift.as_deref(), Some("jev-1.14.0"));
}

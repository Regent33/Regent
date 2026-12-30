//! `REGENT_GATEKEEPER=off` wins over any config, on a live instance, read per
//! call. Its own test binary: it flips a process-wide env var, which would race
//! the unit tests if it shared their process.

use async_trait::async_trait;
use regent_gatekeeper::{
    BackendError, BackendId, Clock, Decision, DecisionBackend, DecisionKind, DecisionRecord,
    FallbackReason, Gatekeeper, LedgerSink, Mode, Outcome, Question, QuestionSet, SafeState,
    Settings, StateBuilder,
};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use tokio_util::sync::CancellationToken;

struct Counting(AtomicUsize);

#[async_trait]
impl DecisionBackend for Counting {
    fn id(&self) -> BackendId {
        BackendId::OpenRouter
    }
    fn model(&self) -> &str {
        "typesafe/jev-1.13"
    }
    fn has_key(&self) -> bool {
        true
    }
    async fn evaluate(
        &self,
        _: &SafeState,
        _: &QuestionSet,
        _: Duration,
    ) -> Result<Decision, BackendError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(Decision {
            answers: Default::default(),
            model_requested: "typesafe/jev-1.13".into(),
            model_answered: "jev-1.13.0".into(),
            backend: BackendId::OpenRouter,
            latency_ms: 1,
            input_tokens: 1,
            cost_usd: 0.0,
        })
    }
}

struct NoLedger;
impl LedgerSink for NoLedger {
    fn record(&self, _: &DecisionRecord) -> Option<i64> {
        None
    }
}

struct Day;
impl Clock for Day {
    fn today(&self) -> i64 {
        1
    }
}

fn questions() -> QuestionSet {
    let q = Question::Noul {
        instructions: "`x` is true".into(),
        criteria: None,
    };
    QuestionSet {
        version: "kill@1",
        questions: [("x".to_owned(), q)].into(),
    }
}

#[tokio::test]
async fn the_kill_switch_overrides_config_on_a_live_instance() {
    let backend = Arc::new(Counting(AtomicUsize::new(0)));
    let settings = Settings {
        mode: Mode::On,
        consent: true,
        ..Settings::default()
    };
    let gk = Gatekeeper::new(
        settings,
        vec![backend.clone() as _],
        Arc::new(NoLedger),
        Arc::new(Day),
        0.0,
    );
    let state = || StateBuilder::new(256).flag("x", true).build().unwrap();
    let cancel = CancellationToken::new();
    let t = Duration::from_millis(450);

    // SAFETY: this binary's only test; nothing else reads the variable here.
    unsafe { std::env::set_var("REGENT_GATEKEEPER", "OFF") };
    let out = gk
        .decide(DecisionKind::Test, state(), &questions(), t, &cancel)
        .await;
    assert_eq!(out, Outcome::Fallback(FallbackReason::Off));
    let probe = gk
        .probe(None, state(), &questions(), t, &cancel)
        .await
        .unwrap_err();
    assert_eq!(
        probe.reason,
        FallbackReason::Off,
        "even the owner's test obeys it"
    );
    assert!(gk.status().kill_switch);
    assert_eq!(backend.0.load(Ordering::SeqCst), 0);

    unsafe { std::env::remove_var("REGENT_GATEKEEPER") };
    let out = gk
        .decide(DecisionKind::Test, state(), &questions(), t, &cancel)
        .await;
    assert!(
        matches!(out, Outcome::Decided(_)),
        "read per call, no restart"
    );
}

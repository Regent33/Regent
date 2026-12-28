//! The deadline covers the whole call (plan §6.5), ledger included (critic
//! round 2 #6). The ledger is SQLite shared with another deacon, and a busy
//! `state.db` can hold a read or a write for seconds; neither may hold the
//! caller's turn. Real time, not paused: the slowness is a blocked thread.

use super::tests::{DEADLINE, live, quick};
use crate::domain::contracts::{DecisionRecord, LedgerSink};
use crate::domain::entities::answer::BackendId::OpenRouter;
use crate::domain::entities::answer::{DecisionKind, FallbackReason, Outcome};
use crate::tests::support::{Calendar, FakeBackend, questions, state};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio_util::sync::CancellationToken;

/// A decision still fits its deadline, plus scheduling slack.
const SLACK: Duration = Duration::from_millis(300);

struct BusyLedger {
    read: Duration,
    write: Duration,
}

impl LedgerSink for BusyLedger {
    fn record(&self, _: &DecisionRecord) -> Option<i64> {
        std::thread::sleep(self.write);
        None
    }
    fn spent_today(&self) -> Option<f64> {
        std::thread::sleep(self.read);
        Some(0.0)
    }
}

fn over(ledger: BusyLedger) -> (super::Gatekeeper, Arc<FakeBackend>) {
    let backend = Arc::new(FakeBackend::new(OpenRouter, vec![quick(5)]));
    let gk = super::Gatekeeper::new(
        live(),
        vec![backend.clone() as _],
        Arc::new(ledger),
        Arc::new(Calendar::default()),
        0.0,
    );
    (gk, backend)
}

async fn timed(gk: &super::Gatekeeper) -> (Outcome, Duration) {
    let started = Instant::now();
    let out = gk
        .decide(
            DecisionKind::Test,
            state(),
            &questions(),
            DEADLINE,
            &CancellationToken::new(),
        )
        .await;
    (out, started.elapsed())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_blocked_ledger_write_never_holds_the_decision() {
    let (gk, _) = over(BusyLedger {
        read: Duration::ZERO,
        write: Duration::from_secs(2),
    });
    let (out, took) = timed(&gk).await;
    assert!(matches!(out, Outcome::Decided(_)), "{out:?}");
    assert!(took < DEADLINE + SLACK, "held {took:?} by the write");
}

/// A spend read that eats the whole deadline must not then send a call whose
/// answer would arrive too late to use.
#[tokio::test(flavor = "multi_thread")]
async fn a_blocked_budget_read_is_bounded_by_the_deadline() {
    let (gk, backend) = over(BusyLedger {
        read: Duration::from_secs(2),
        write: Duration::ZERO,
    });
    let (out, took) = timed(&gk).await;
    assert!(took < DEADLINE + SLACK, "held {took:?} by the read");
    assert_eq!(out, Outcome::Fallback(FallbackReason::Timeout));
    assert_eq!(backend.calls(), 0, "nothing sent past the deadline");
}

/// Critic round 3 #10: the spend read was raced only against the deadline,
/// so a stopped turn waited out a slow `state.db` read.
#[tokio::test(flavor = "multi_thread")]
async fn a_stop_during_a_slow_budget_read_ends_the_decision_at_once() {
    let (gk, backend) = over(BusyLedger {
        read: Duration::from_secs(2),
        write: Duration::ZERO,
    });
    let cancel = CancellationToken::new();
    let stop = cancel.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(50)).await;
        stop.cancel();
    });
    let started = Instant::now();
    let out = gk
        .decide(
            DecisionKind::Test,
            state(),
            &questions(),
            Duration::from_secs(5),
            &cancel,
        )
        .await;
    assert_eq!(out, Outcome::Fallback(FallbackReason::Cancelled));
    assert!(
        started.elapsed() < Duration::from_millis(500),
        "{:?}",
        started.elapsed()
    );
    assert_eq!(backend.calls(), 0);
}

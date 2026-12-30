//! The Gatekeeper layer's log-capture test (plan §14): a full decision
//! through the real adapter and wire leaves no key in any log line. Split
//! from gatekeeper_http.rs (file-size rule); shares its local server.

use super::ReqwestJsonHttp;
use super::tests::{KEY, T, serve};

/// Plan §14: a log-capture test shows no key value in any log line, across a
/// full decision through the real adapter and wire.
#[tokio::test]
async fn no_log_line_carries_the_key() {
    use regent_gatekeeper::{
        BackendId, Clock, DecisionKind, DecisionRecord, Gatekeeper, LedgerSink, Mode, Question,
        QuestionSet, Settings, StateBuilder, SystemOneBackend,
    };
    use std::sync::{Arc, Mutex};

    #[derive(Clone, Default)]
    struct Buf(Arc<Mutex<Vec<u8>>>);
    impl std::io::Write for Buf {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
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

    let buf = Buf::default();
    let sink = buf.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_writer(move || sink.clone())
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);

    // SAFETY: a variable name only this test uses.
    unsafe { std::env::set_var("GK_HTTP_LOG_TEST_KEY", KEY) };
    let base = serve().await;
    let backend = SystemOneBackend::new(
        BackendId::TypeSafe,
        Some(&format!("{base}/ok")),
        "jev-1.13.0",
        vec!["GK_HTTP_LOG_TEST_KEY".into()],
        Arc::new(ReqwestJsonHttp::new()),
    );
    let settings = Settings {
        mode: Mode::Shadow,
        consent: true,
        ..Settings::default()
    };
    let gk = Gatekeeper::new(
        settings,
        vec![Arc::new(backend) as _],
        Arc::new(NoLedger),
        Arc::new(Day),
        0.0,
    );
    let q = Question::Noul {
        instructions: "`x` is true".into(),
        criteria: None,
    };
    let questions = QuestionSet {
        version: "log@1",
        questions: [("ok".to_owned(), q)].into(),
    };
    let state = StateBuilder::new(512)
        .text("x", &format!("my key is {KEY}"), 200)
        .build()
        .unwrap();
    let out = gk
        .decide(
            DecisionKind::Test,
            state,
            &questions,
            T,
            &tokio_util::sync::CancellationToken::new(),
        )
        .await;
    assert!(
        matches!(out, regent_gatekeeper::Outcome::Decided(_)),
        "{out:?}"
    );

    let logs = String::from_utf8(buf.0.lock().unwrap().clone()).unwrap();
    assert!(
        logs.contains("gatekeeper decision"),
        "the decision was logged: {logs}"
    );
    assert!(
        logs.contains("jev-1.13.0") && logs.contains("0.97"),
        "model + probability logged"
    );
    assert!(!logs.contains(KEY), "a log line carried the key: {logs}");
}

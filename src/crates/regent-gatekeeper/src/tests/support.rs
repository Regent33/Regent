//! Test doubles shared by the crate's unit tests: a scripted HTTP endpoint, a
//! recording ledger, a settable calendar, and a small question set.

use crate::domain::contracts::{
    BackendError, Clock, DecisionBackend, DecisionRecord, HttpError, HttpReply, JsonHttp,
    LedgerSink,
};
use crate::domain::entities::answer::{Answer, BackendId, Decision};
use crate::domain::entities::question::{Question, QuestionSet};
use crate::domain::entities::safe_state::{SafeState, StateBuilder};
use async_trait::async_trait;
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::sync::Mutex;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Duration;

/// One scripted exchange: an optional delay, then a reply or an error.
pub struct Step {
    pub delay: Duration,
    pub reply: Result<HttpReply, HttpError>,
}

pub fn ok(body: Value) -> Step {
    status(200, body)
}

pub fn status(code: u16, body: Value) -> Step {
    Step {
        delay: Duration::ZERO,
        reply: Ok(HttpReply {
            status: code,
            retry_after_secs: None,
            body: body.to_string().into_bytes(),
        }),
    }
}

pub fn fail(error: HttpError) -> Step {
    Step {
        delay: Duration::ZERO,
        reply: Err(error),
    }
}

/// What the fake saw: url, bearer, body.
pub type Seen = (String, String, Value);

#[derive(Default)]
pub struct FakeHttp {
    script: Mutex<VecDeque<Step>>,
    pub seen: Mutex<Vec<Seen>>,
}

impl FakeHttp {
    pub fn with(steps: Vec<Step>) -> Self {
        Self {
            script: Mutex::new(steps.into()),
            seen: Mutex::default(),
        }
    }

    pub fn calls(&self) -> usize {
        self.seen.lock().unwrap().len()
    }
}

#[async_trait]
impl JsonHttp for FakeHttp {
    async fn post_json(
        &self,
        url: &str,
        bearer: &str,
        body: &Value,
        timeout: Duration,
    ) -> Result<HttpReply, HttpError> {
        self.seen
            .lock()
            .unwrap()
            .push((url.to_owned(), bearer.to_owned(), body.clone()));
        let step = self
            .script
            .lock()
            .unwrap()
            .pop_front()
            .expect("unscripted HTTP call");
        if step.delay > timeout {
            tokio::time::sleep(timeout).await;
            return Err(HttpError::Timeout);
        }
        tokio::time::sleep(step.delay).await;
        step.reply
    }
}

#[derive(Default)]
pub struct Ledger(pub Mutex<Vec<DecisionRecord>>);

impl Ledger {
    /// The rows once `n` have landed. The gatekeeper writes its ledger off the
    /// caller's path (a blocking thread), so a test waits rather than racing.
    pub async fn rows(&self, n: usize) -> std::sync::MutexGuard<'_, Vec<DecisionRecord>> {
        for _ in 0..2_000 {
            if self.0.lock().unwrap().len() >= n {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
            tokio::task::yield_now().await;
        }
        self.0.lock().unwrap()
    }
}

impl LedgerSink for Ledger {
    fn record(&self, record: &DecisionRecord) -> Option<i64> {
        self.0.lock().unwrap().push(record.clone());
        None
    }
}

#[derive(Default)]
pub struct Calendar(pub AtomicI64);

impl Clock for Calendar {
    fn today(&self) -> i64 {
        self.0.load(Ordering::SeqCst)
    }
}

/// One Noul and one Choice — enough to exercise both answer paths.
pub fn questions() -> QuestionSet {
    let mut q = std::collections::BTreeMap::new();
    q.insert(
        "greeting".to_owned(),
        Question::Noul {
            instructions: "`user_message` is a greeting".into(),
            criteria: None,
        },
    );
    q.insert(
        "tier".to_owned(),
        Question::Choice {
            instructions: "How much work does `user_message` ask for?".into(),
            criteria: [("quick", "A short reply"), ("main", "Needs tools")]
                .map(|(k, v)| (k.to_owned(), v.to_owned()))
                .into(),
        },
    );
    QuestionSet {
        version: "support@1",
        questions: q,
    }
}

pub fn state() -> SafeState {
    StateBuilder::new(2048)
        .text("user_message", "hello there", 200)
        .build()
        .unwrap()
}

/// A valid answer to [`questions`].
pub fn answer_body(model: &str) -> Value {
    json!({
        "model": model,
        "answers": {
            "greeting": {"type": "noul", "noul": 0.96},
            "tier": {"type": "choice", "choice": "quick",
                     "probabilities": {"quick": 0.9, "main": 0.1}, "confidence": 0.8}
        },
        "usage": {"input_tokens": 1000, "output_tokens": 0}
    })
}

/// A scripted backend for chain and gatekeeper tests: each call pops one
/// `(delay, result)`; an unscripted call is a test bug and panics.
pub struct FakeBackend {
    pub id: BackendId,
    pub key: bool,
    /// How late the backend's own timeout fires. A real HTTP client starts
    /// its timer at send(), after the gatekeeper computed the deadline.
    pub lag: Duration,
    script: Mutex<VecDeque<(Duration, Result<Decision, BackendError>)>>,
    pub calls: std::sync::atomic::AtomicUsize,
}

impl FakeBackend {
    pub fn new(id: BackendId, script: Vec<(Duration, Result<Decision, BackendError>)>) -> Self {
        Self {
            id,
            key: true,
            lag: Duration::ZERO,
            script: Mutex::new(script.into()),
            calls: Default::default(),
        }
    }

    pub fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

#[async_trait]
impl DecisionBackend for FakeBackend {
    fn id(&self) -> BackendId {
        self.id
    }

    fn model(&self) -> &str {
        "typesafe/jev-1.13"
    }

    fn has_key(&self) -> bool {
        self.key
    }

    async fn evaluate(
        &self,
        _state: &SafeState,
        _questions: &QuestionSet,
        timeout: Duration,
    ) -> Result<Decision, BackendError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let (delay, result) = self
            .script
            .lock()
            .unwrap()
            .pop_front()
            .expect("unscripted call");
        if delay > timeout {
            tokio::time::sleep(timeout + self.lag).await;
            return Err(BackendError::Timeout);
        }
        tokio::time::sleep(delay).await;
        result
    }
}

/// A decision as `id` would return it.
pub fn decision(id: BackendId) -> Decision {
    Decision {
        answers: [("greeting".to_owned(), Answer::Noul { noul: 0.9 })].into(),
        model_requested: "typesafe/jev-1.13".into(),
        model_answered: "jev-1.13.0".into(),
        backend: id,
        latency_ms: 120,
        input_tokens: 1000,
        cost_usd: 0.000_042,
    }
}

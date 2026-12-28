//! The route itself: one short chat call to a server on this computer.

use super::words::{build_request, parse_reply};
use crate::domain::contracts::{BackendError, DecisionBackend, JsonHttp};
use crate::domain::entities::answer::{BackendId, Decision};
use crate::domain::entities::question::QuestionSet;
use crate::domain::entities::safe_state::SafeState;
use crate::infra::{check_status, not_sent};
use async_trait::async_trait;
use std::sync::Arc;
use std::time::Duration;
use tokio::time::Instant;

/// Ollama's address; LM Studio (`:1234/v1`) and llama.cpp (`:8080/v1`) speak
/// the same API. `/chat/completions` is appended.
pub const LOCAL_BASE: &str = "http://localhost:11434/v1";

pub struct LocalBackend {
    url: String,
    model: String,
    http: Arc<dyn JsonHttp>,
}

impl LocalBackend {
    #[must_use]
    pub fn new(base_url: Option<&str>, model: &str, http: Arc<dyn JsonHttp>) -> Self {
        let base = base_url
            .filter(|b| !b.trim().is_empty())
            .unwrap_or(LOCAL_BASE);
        Self {
            url: format!("{}/chat/completions", base.trim().trim_end_matches('/')),
            model: model.trim().to_owned(),
            http,
        }
    }

    #[must_use]
    pub fn url(&self) -> &str {
        &self.url
    }
}

#[async_trait]
impl DecisionBackend for LocalBackend {
    fn id(&self) -> BackendId {
        BackendId::Local
    }

    fn model(&self) -> &str {
        &self.model
    }

    /// No key here: ready means a model was picked.
    fn has_key(&self) -> bool {
        !self.model.is_empty()
    }

    async fn evaluate(
        &self,
        state: &SafeState,
        questions: &QuestionSet,
        timeout: Duration,
    ) -> Result<Decision, BackendError> {
        if self.model.is_empty() {
            return Err(BackendError::NoKey);
        }
        let body = build_request(&self.model, state, questions);
        let started = Instant::now();
        let reply = self
            .http
            .post_json(&self.url, "", &body, timeout)
            .await
            .map_err(not_sent)?;
        let latency_ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
        if reply.status == 404 {
            let why = "that model is not on this computer's model server (HTTP 404)";
            return Err(BackendError::Rejected(why.to_owned()));
        }
        check_status(&reply)?;
        let read = parse_reply(&reply.body, questions).map_err(BackendError::BadResponse)?;
        Ok(Decision {
            answers: read.answers,
            model_requested: self.model.clone(),
            model_answered: read.model,
            backend: BackendId::Local,
            latency_ms,
            input_tokens: read.input_tokens,
            cost_usd: 0.0,
        })
    }
}

#[cfg(test)]
#[path = "tests/backend.rs"]
mod tests;

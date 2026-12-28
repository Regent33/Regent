//! A System One endpoint — OpenRouter's or TypeSafe's. Both speak the same
//! wire; only the URL, key and model id differ.

use super::wire::{build_request, parse_response};
use crate::domain::contracts::{BackendError, DecisionBackend, JsonHttp};
use crate::domain::entities::answer::{BackendId, Decision};
use crate::domain::entities::question::QuestionSet;
use crate::domain::entities::safe_state::SafeState;
use crate::domain::pricing::cost_usd;
use crate::infra::{check_status, not_sent};
use async_trait::async_trait;
use std::sync::Arc;
use std::time::Duration;
use tokio::time::Instant;

/// API bases; `/systemone` is appended. A `base_url` override replaces these.
pub const OPENROUTER_BASE: &str = "https://openrouter.ai/api/v1";
pub const TYPESAFE_BASE: &str = "https://api.typesafe.ai/v1";

pub struct SystemOneBackend {
    id: BackendId,
    url: String,
    model: String,
    /// Env vars tried in order; the first non-empty one is the key.
    key_envs: Vec<String>,
    http: Arc<dyn JsonHttp>,
}

impl SystemOneBackend {
    #[must_use]
    pub fn new(
        id: BackendId,
        base_url: Option<&str>,
        model: &str,
        key_envs: Vec<String>,
        http: Arc<dyn JsonHttp>,
    ) -> Self {
        let default = match id {
            BackendId::OpenRouter => OPENROUTER_BASE,
            // `Local` has its own backend and never comes here.
            BackendId::TypeSafe | BackendId::Local => TYPESAFE_BASE,
        };
        let base = base_url.filter(|b| !b.trim().is_empty()).unwrap_or(default);
        Self {
            id,
            url: format!("{}/systemone", base.trim().trim_end_matches('/')),
            model: model.to_owned(),
            key_envs,
            http,
        }
    }

    #[must_use]
    pub fn url(&self) -> &str {
        &self.url
    }

    /// Read at call time, never cached: a key saved while the deacon runs
    /// works on the next call, and a removed one stops working.
    fn key(&self) -> Option<String> {
        self.key_envs
            .iter()
            .filter_map(|name| std::env::var(name).ok())
            .map(|v| v.trim().to_owned())
            .find(|v| !v.is_empty())
    }
}

#[async_trait]
impl DecisionBackend for SystemOneBackend {
    fn id(&self) -> BackendId {
        self.id
    }

    fn model(&self) -> &str {
        &self.model
    }

    fn has_key(&self) -> bool {
        self.key().is_some()
    }

    async fn evaluate(
        &self,
        state: &SafeState,
        questions: &QuestionSet,
        timeout: Duration,
    ) -> Result<Decision, BackendError> {
        let key = self.key().ok_or(BackendError::NoKey)?;
        let body = build_request(&self.model, state, questions);
        let started = Instant::now();
        let reply = self
            .http
            .post_json(&self.url, &key, &body, timeout)
            .await
            .map_err(not_sent)?;
        let latency_ms = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);
        check_status(&reply)?;
        let wire = parse_response(&reply.body, questions).map_err(BackendError::BadResponse)?;
        // A route that leaves `usage` out, or reports 0, must still cost
        // something, or it never draws down the daily cap: ~4 bytes a token.
        let input_tokens = if wire.input_tokens > 0 {
            wire.input_tokens
        } else {
            u32::try_from(body.to_string().len().div_ceil(4)).unwrap_or(u32::MAX)
        };
        Ok(Decision {
            answers: wire.answers,
            model_requested: self.model.clone(),
            model_answered: wire.model,
            backend: self.id,
            latency_ms,
            input_tokens,
            cost_usd: wire.cost_usd.unwrap_or_else(|| cost_usd(input_tokens)),
        })
    }
}

#[cfg(test)]
#[path = "tests/backend.rs"]
mod tests;

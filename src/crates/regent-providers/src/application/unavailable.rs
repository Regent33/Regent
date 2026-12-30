//! A provider that cannot run, standing in for the model the user picked.
//!
//! When the picked model's provider has no key (or is not configured), the
//! router must not hand the turn to some other host: the user chose THIS one,
//! and a silent move to another provider (the legacy one, OpenRouter) is the
//! "I switched and it is still on openrouter" failure. So the turn fails, on
//! every call, saying why. No network, no key, no other host is touched.

use crate::domain::contracts::ChatProvider;
use crate::domain::entities::{ChatRequest, ChatResponse};
use crate::domain::errors::ProviderError;
use async_trait::async_trait;

pub struct Unavailable {
    model: String,
    reason: String,
}

impl Unavailable {
    /// `model` is the id the user picked; `reason` is shown to them verbatim.
    pub fn new(model: impl Into<String>, reason: impl Into<String>) -> Self {
        Self {
            model: model.into(),
            reason: reason.into(),
        }
    }
}

#[async_trait]
impl ChatProvider for Unavailable {
    async fn complete(&self, _request: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        Err(ProviderError::NotConfigured(self.reason.clone()))
    }

    fn model(&self) -> &str {
        &self.model
    }

    fn can_answer(&self) -> bool {
        false
    }
}

#[cfg(test)]
#[path = "unavailable_tests.rs"]
mod tests;

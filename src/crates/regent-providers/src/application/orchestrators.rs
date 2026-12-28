//! Provider failover chain (`fallback_providers`): when the active provider
//! fails, move on and stay on the survivor while the first one rests (flapping
//! would thrash the prompt cache), then go back to the one that was picked.

use crate::domain::contracts::{ChatProvider, DeltaSink};
use crate::domain::entities::{ChatRequest, ChatResponse};
use crate::domain::errors::ProviderError;
use async_trait::async_trait;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
#[path = "fallback_policy.rs"]
mod policy;
#[path = "walk.rs"]
mod walk;
pub use policy::{credit_notice, with_credit_notice};

/// Fired when the answering provider changes: `(on_fallback, model_id)`, so a UI
/// can show the real model during a failover and clear it on recovery.
pub type ActiveChangeFn = Arc<dyn Fn(bool, &str) + Send + Sync>;

pub use super::health::FallbackHealth;
use walk::Walk;

pub struct FallbackChat {
    providers: Vec<Arc<dyn ChatProvider>>,
    health_keys: Vec<String>,
    slots: Vec<(String, u8)>,
    health: Arc<FallbackHealth>,
    active: AtomicUsize,
    notified: AtomicUsize,
    on_change: Option<ActiveChangeFn>,
}

impl FallbackChat {
    /// `providers` is ordered: primary first. Must be non-empty.
    pub fn new(providers: Vec<Arc<dyn ChatProvider>>) -> Result<Self, ProviderError> {
        let keys = providers.iter().map(|p| p.model().to_owned()).collect();
        Self::with_shared_health(providers, keys, Arc::new(FallbackHealth::default()))
    }

    /// Builds a chain over registry-owned health shared by all sessions.
    pub fn with_shared_health(
        providers: Vec<Arc<dyn ChatProvider>>,
        health_keys: Vec<String>,
        health: Arc<FallbackHealth>,
    ) -> Result<Self, ProviderError> {
        if providers.is_empty() {
            return Err(ProviderError::Parse(
                "fallback chain cannot be empty".into(),
            ));
        }
        if providers.len() != health_keys.len() {
            return Err(ProviderError::Parse(
                "fallback health keys must match provider count".into(),
            ));
        }
        Ok(Self {
            providers,
            slots: health_keys.iter().map(|key| (key.clone(), 1)).collect(),
            health_keys,
            health,
            active: AtomicUsize::new(0),
            notified: AtomicUsize::new(0),
            on_change: None,
        })
    }

    /// Attach a callback fired whenever the answering provider changes (failover
    /// engaged or recovered) — for surfacing the live model to the UI.
    #[must_use]
    pub fn with_on_change(mut self, cb: ActiveChangeFn) -> Self {
        self.on_change = Some(cb);
        self
    }

    #[must_use]
    pub fn active_index(&self) -> usize {
        self.active.load(Ordering::Relaxed)
    }

    /// Record which provider answered and, if it changed since the last
    /// notification, fire the on-change callback (index 0 = primary/recovered).
    fn record(&self, index: usize) {
        self.active.store(index, Ordering::Relaxed);
        if self.notified.swap(index, Ordering::Relaxed) != index
            && let Some(cb) = &self.on_change
        {
            cb(index != 0, self.providers[index].model());
        }
    }
}

#[async_trait]
impl ChatProvider for FallbackChat {
    async fn complete(&self, request: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        let mut walk = Walk::new(self);
        while let Some(index) = walk.next() {
            let provider = &self.providers[index];
            match provider.complete(&request.named(provider.model())).await {
                // Reasoning alone can be repaired by the agent. Only retry truly empty replies.
                Ok(response) if response.produced_nothing() && walk.passes_over(index) => {}
                Ok(response) => {
                    walk.answered(index, !response.produced_nothing());
                    return Ok(response);
                }
                Err(error) if error.should_failover() => walk.failed(index, error)?,
                Err(error) => return Err(error),
            }
        }
        Err(walk.nobody())
    }

    /// Streaming failover. A provider is only abandoned if it fails **before
    /// emitting any delta** — once text has reached the user, re-running on
    /// another provider would duplicate it, so a mid-stream failure surfaces.
    async fn complete_streaming(
        &self,
        request: &ChatRequest,
        on_delta: DeltaSink<'_>,
    ) -> Result<ChatResponse, ProviderError> {
        let mut walk = Walk::new(self);
        while let Some(index) = walk.next() {
            let emitted = Arc::new(AtomicBool::new(false));
            let credit = walk.credit;
            let wrapped = |fragment: &str| {
                if !fragment.is_empty() && !emitted.swap(true, Ordering::Relaxed) {
                    self.announce(credit, index);
                }
                on_delta(fragment);
            };
            let provider = &self.providers[index];
            let mut request = request.named(provider.model()).into_owned();
            // Steps that were begun can't be taken back either.
            let begun = Arc::clone(&emitted);
            request.on_call = request
                .on_call
                .map(|sink| sink.after(move || begun.store(true, Ordering::Relaxed)));
            let answer = provider.complete_streaming(&request, &wrapped).await;
            let silent = !emitted.load(Ordering::Relaxed);
            match answer {
                // Empty 200 with nothing streamed: fail over (same as `complete`).
                // Once text streamed a second run would duplicate it.
                Ok(response)
                    if response.produced_nothing() && silent && walk.passes_over(index) => {}
                Ok(response) => {
                    walk.answered(index, !response.produced_nothing() || !silent);
                    return Ok(response);
                }
                Err(error) if error.should_failover() && silent => walk.failed(index, error)?,
                Err(error) => return Err(error),
            }
        }
        Err(walk.nobody())
    }

    fn model(&self) -> &str {
        self.providers[self.active_index()].model()
    }

    /// Delegate to the ACTIVE chain member — the trait default would consult
    /// only the static table and miss a member's discovered/override window.
    fn context_window(&self) -> Option<u32> {
        self.providers[self.active_index()].context_window()
    }

    /// Each member drops a picture it can't see as it sends (`for_model`).
    fn sees_pictures(&self) -> bool {
        self.providers[self.active_index()].sees_pictures()
    }

    fn can_answer(&self) -> bool {
        self.providers.iter().any(|provider| provider.can_answer())
    }

    fn without_thinking(&self) -> crate::WithoutThinking {
        self.providers[self.active_index()].without_thinking()
    }

    fn fast_mode(&self) -> crate::FastMode {
        self.providers[self.active_index()].fast_mode()
    }
}

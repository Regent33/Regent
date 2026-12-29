//! A billing refusal applies to one provider key, across all its models.
//! Notices belong to the caller's turn, never to a global UI channel.
use super::{ChatProvider, FallbackChat, FallbackHealth, ProviderError};
use crate::application::gone;
use crate::credit::Credit;
use regent_kernel::ModelRef;
use std::sync::{Arc, Once};
use std::time::Duration;

tokio::task_local! {
    static CREDIT: (Once, Box<dyn Fn(String) + Send + Sync>);
}

pub async fn with_credit_notice<F: Future>(
    send: impl Fn(String) + Send + Sync + 'static,
    turn: F,
) -> F::Output {
    CREDIT.scope((Once::new(), Box::new(send)), turn).await
}

/// Tells the turn that is running now, once however often it happens.
pub fn credit_notice(note: String) {
    let _ = CREDIT.try_with(|(once, send)| once.call_once(|| send(note)));
}

impl FallbackChat {
    /// Keep billing identity separate from the model id and its display label.
    pub fn for_models(
        providers: Vec<Arc<dyn ChatProvider>>,
        models: &[ModelRef],
        health: Arc<FallbackHealth>,
    ) -> Result<Self, ProviderError> {
        let keys = models.iter().map(ToString::to_string).collect();
        let mut chat = Self::with_shared_health(providers, keys, health)?;
        chat.slots = models
            .iter()
            .map(|m| (m.provider.clone(), m.key_slot.unwrap_or(1).max(1)))
            .collect();
        Ok(chat)
    }

    /// Where this request starts: the one that answered last, so a chat keeps
    /// to one model, but the first one, which the owner picked, as soon as it
    /// may be asked again. It never went back: after one refusal a weaker
    /// model kept the calls for the rest of the evening (2026-12-26).
    pub(super) fn first(&self) -> usize {
        let first = self.available(0) && !self.health.cooling(&self.health_keys[0]);
        if first { 0 } else { self.active_index() }
    }

    pub(super) fn finish(
        &self,
        start: usize,
        index: usize,
        credit: Option<(usize, Credit)>,
        answered: bool,
    ) {
        if answered {
            self.health.healthy(&self.health_keys[index]);
            gone::back(&self.slots[index].0, self.providers[index].model());
            self.health.paid(&self.slots[index]);
            self.announce(credit, index);
        } else {
            self.health.failed(&self.health_keys[index]);
        }
        if index != start {
            tracing::warn!(
                from = self.providers[start].model(),
                to = self.providers[index].model(),
                "provider failover engaged (sticky)"
            );
        }
        self.record(index);
    }

    pub(super) fn announce(&self, failed: Option<(usize, Credit)>, answering: usize) {
        let Some((failed, why)) = failed else { return };
        let (provider, slot) = &self.slots[failed];
        let model = self.providers[answering].model();
        let why = match why {
            Credit::Busy => format!("The balance of {provider} is tied up by other requests"),
            Credit::KeyLimit => format!("{provider} key {slot} has reached its spending limit"),
            Credit::PlanLimit => "Regent can't use more of your ChatGPT plan right now".to_owned(),
            Credit::Empty => format!("{provider} is out of credit on key {slot}"),
        };
        credit_notice(format!("{why}. Answering with {model} instead."));
    }

    pub(super) fn available(&self, index: usize) -> bool {
        !self.health.unpaid(&self.slots[index])
    }

    pub(super) fn cool(
        &self,
        index: usize,
        error: &ProviderError,
        failed: &mut Option<(usize, Credit)>,
    ) {
        if let ProviderError::Api { status: 402, body } = error {
            let why = Credit::of(body);
            failed.get_or_insert((index, why));
            if why == Credit::Busy {
                let soon = Some(Duration::from_secs(5));
                return self.health.failed_for(&self.health_keys[index], soon);
            }
            return self.health.no_credit(&self.slots[index]);
        }
        if let ProviderError::Api { status: 404, body } = error {
            gone::note(&self.slots[index].0, self.providers[index].model(), body);
        }
        self.health.failed_for(
            &self.health_keys[index],
            error.retry_after_ms().map(Duration::from_millis),
        );
    }

    pub(super) fn candidates(&self, start: usize) -> Vec<usize> {
        let all: Vec<usize> = (start..self.providers.len())
            .filter(|&i| self.available(i))
            .collect();
        if all.is_empty() {
            // Nobody has credit: ask once more all the same, or a person who
            // has just topped up is refused for ten minutes.
            return vec![start];
        }
        let ready: Vec<usize> = all
            .iter()
            .copied()
            .filter(|index| !self.health.cooling(&self.health_keys[*index]))
            .collect();
        if ready.is_empty() {
            // Every link is cooling: make ONE best-effort attempt rather than
            // serially paying every known-bad provider's timeout again. Pick
            // the one closest to recovering — `all.last()` was arbitrary, and
            // during a storm it meant hammering whichever provider happened to
            // sit at the end of the chain.
            return all
                .iter()
                .copied()
                .min_by_key(|index| self.health.cooling_until(&self.health_keys[*index]))
                .into_iter()
                .collect();
        }
        ready
    }
}

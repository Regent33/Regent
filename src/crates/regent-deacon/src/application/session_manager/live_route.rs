//! A model switch reaches work already under way (T4 steps 5, 6). At turn
//! start and before every model call, config.yaml is followed (another deacon
//! may have saved a switch) and the session's routing stamp is compared with
//! the epoch, so a running job takes a switch on its next step.

use super::SessionManager;
use regent_agent::ProviderRefresh;
use regent_providers::ChatProvider;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

/// Re-reads config.yaml when another process changed it, and applies it the
/// way a `config.set` here would; `true` says that keys changed, so the way to
/// the model is built again either way. Installed by the composition root.
pub type ConfigFollow = Arc<dyn Fn(bool) + Send + Sync>;

/// A model the owner set for the chat apps alone.
pub(super) type OwnModel = Arc<Mutex<Option<String>>>;

/// What a chat runs on: the App's model, or, for a chat that came in over a
/// messaging app (`outside`), the one the owner set for those.
fn chosen(outside: bool, own: &OwnModel, current: &Mutex<String>) -> String {
    let own = outside.then(|| own.lock().unwrap_or_else(PoisonError::into_inner).clone());
    own.flatten()
        .unwrap_or_else(|| current.lock().unwrap().clone())
}

impl SessionManager {
    /// Composition root only; a second call is ignored.
    pub fn install_config_follow(&self, follow: ConfigFollow) {
        let _ = self.config_follow.set(follow);
    }

    /// One stat of config.yaml; a re-read and reload only when it moved.
    pub fn follow_config(&self) {
        if let Some(follow) = self.config_follow.get() {
            follow(false);
        }
    }

    /// A key was saved by another process. The providers here were built with
    /// the old one and kept it: a chat in a messaging app went on saying "wrong
    /// key" until the gateway was started again.
    pub(super) fn keys_changed(&self) {
        if let Some(follow) = self.config_follow.get() {
            follow(true);
        }
    }

    /// `gateway.model`, as config.yaml has it. Open chats take a change with
    /// their next model call, once the routing is bumped.
    pub fn set_gateway_model(&self, model: Option<&str>) {
        let mut own = self
            .gateway_model
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        *own = model.map(str::to_owned);
    }

    /// The model the chat `key` runs on (`None`: one of the owner's own).
    #[must_use]
    pub fn model_for(&self, key: Option<&str>) -> String {
        chosen(key.is_some(), &self.gateway_model, &self.current_model)
    }

    /// A fresh provider for the chat `key`, as every session gets one.
    pub(super) fn provider_for(&self, key: Option<&str>) -> Arc<dyn ChatProvider> {
        (self.provider_factory)(&self.model_for(key))
    }

    /// The check a turn asks before each model call: a fresh provider for this
    /// chat's model when the epoch moved past this session's `stamp`.
    pub(super) fn provider_refresh(
        &self,
        stamp: &Arc<AtomicU64>,
        key: Option<&str>,
    ) -> ProviderRefresh {
        let (outside, own) = (key.is_some(), Arc::clone(&self.gateway_model));
        let follow = self.config_follow.get().cloned();
        let epoch = Arc::clone(&self.routing_epoch);
        let model = Arc::clone(&self.current_model);
        let factory = Arc::clone(&self.provider_factory);
        let stamp = Arc::clone(stamp);
        Arc::new(move || {
            if let Some(follow) = &follow {
                follow(false);
            }
            let now = epoch.load(Ordering::Acquire);
            if stamp.swap(now, Ordering::AcqRel) == now {
                return None;
            }
            Some(factory(&chosen(outside, &own, &model)))
        })
    }
}

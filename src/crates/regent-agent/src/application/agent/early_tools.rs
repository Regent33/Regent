//! Tools loaded before the model asks for them (ADR-047). A deferred tool
//! costs a whole extra model call: `load_tools`, then the call itself. When
//! the Gatekeeper answers, beside the turn's first model call, that a tool
//! will be needed, the deacon offers it here. If the model has said nothing
//! yet, that call starts over with the tool in place. The turn never waits
//! for an offer, and one that comes later is dropped.

use super::Agent;
use std::sync::{Arc, Mutex};
use tokio::sync::Notify;

/// Shared handle: the deacon keeps a clone and offers while a turn (which
/// owns the `Agent`) waits for its model.
#[derive(Clone, Default)]
pub struct EarlyTools(Arc<(Mutex<Groups>, Notify)>);

/// Tools that serve one kind of need, offered together.
type Groups = Vec<Vec<String>>;

impl EarlyTools {
    /// Names this session does not have, or already shows, are ignored.
    pub fn offer(&self, groups: Vec<Vec<String>>) {
        *self.0.0.lock().unwrap() = groups;
        self.0.1.notify_one();
    }

    /// What was offered so far, once.
    pub(crate) fn take(&self) -> Groups {
        std::mem::take(&mut *self.0.0.lock().unwrap())
    }

    /// Resolves when something is offered.
    pub(crate) async fn offered(&self) -> Groups {
        loop {
            let groups = self.take();
            if !groups.is_empty() {
                return groups;
            }
            self.0.1.notified().await;
        }
    }
}

impl Agent {
    /// The handle the deacon offers tools through.
    #[must_use]
    pub fn early_tools(&self) -> EarlyTools {
        self.early_tools.clone()
    }
}

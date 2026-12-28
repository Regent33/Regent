//! A model of its own for work behind a chat, when the owner set one.

use regent_providers::ChatProvider;
use std::fmt;
use std::sync::Arc;

type Ask = dyn Fn() -> Option<Arc<dyn ChatProvider>> + Send + Sync;

/// Asked each time it is needed, so a change reaches open chats. The default
/// has none: the chat's own model does the work.
#[derive(Clone, Default)]
pub struct SideModel(Option<Arc<Ask>>);

impl SideModel {
    pub fn new(ask: impl Fn() -> Option<Arc<dyn ChatProvider>> + Send + Sync + 'static) -> Self {
        Self(Some(Arc::new(ask)))
    }

    #[must_use]
    pub fn get(&self) -> Option<Arc<dyn ChatProvider>> {
        self.0.as_ref().and_then(|ask| ask())
    }
}

impl fmt::Debug for SideModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SideModel")
    }
}

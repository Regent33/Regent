//! What the owner switched off (`tools.disabled`). Every open chat shares one
//! list, so a switch holds from the next step on, in both directions. Leaving a
//! tool out of the catalog when a chat began did not: the App showed the switch
//! as off, and the engine used the tool until it was started again.

use super::ToolCatalog;
use std::collections::BTreeSet;
use std::sync::{Arc, RwLock};

/// The names of the tools that are off.
#[derive(Clone, Default)]
pub struct Switches(Arc<RwLock<BTreeSet<String>>>);

impl Switches {
    #[must_use]
    pub fn new(off: Vec<String>) -> Self {
        let switches = Self::default();
        switches.set(off);
        switches
    }

    pub fn set(&self, off: Vec<String>) {
        *self.0.write().expect("switches lock poisoned") = off.into_iter().collect();
    }

    #[must_use]
    pub fn is_off(&self, tool: &str) -> bool {
        self.0
            .read()
            .expect("switches lock poisoned")
            .contains(tool)
    }
}

impl ToolCatalog {
    /// From now on the tools that are off are neither offered nor run.
    pub fn follow(&mut self, switches: &Switches) {
        self.switches = switches.clone();
    }
}

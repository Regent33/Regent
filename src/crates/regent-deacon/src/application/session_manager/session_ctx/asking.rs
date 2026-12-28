//! What the owner wants to be asked about. Shared by every open session and
//! read per request, so changing a setting reaches all of them at once.

use std::sync::atomic::{AtomicBool, Ordering};

pub(in crate::application::session_manager) struct Asking {
    auto: AtomicBool,
    before_final: AtomicBool,
}

impl Asking {
    pub(in crate::application::session_manager) fn new(auto: bool, before_final: bool) -> Self {
        Self {
            auto: AtomicBool::new(auto),
            before_final: AtomicBool::new(before_final),
        }
    }

    pub(in crate::application::session_manager) fn set(&self, auto: bool, before_final: bool) {
        self.auto.store(auto, Ordering::Release);
        self.before_final.store(before_final, Ordering::Release);
    }

    /// Auto mode (`tools.auto_approve`): go ahead without asking.
    pub(in crate::application::session_manager) fn auto(&self) -> bool {
        self.auto.load(Ordering::Acquire)
    }

    /// `tools.ask_before_final`: ask before what cannot be undone, Auto mode
    /// or not, and on the screen before nothing else.
    pub(super) fn before_final(&self) -> bool {
        self.before_final.load(Ordering::Acquire)
    }
}

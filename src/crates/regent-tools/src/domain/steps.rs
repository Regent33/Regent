//! The screen actions of one model answer. The model planned them all from
//! one look, so each is checked against what the one before it left in front.

use super::entities::ToolContext;
use super::pointing::Rect;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Shared by the screen actions of one answer; a new answer starts afresh.
#[derive(Clone, Default)]
pub struct Steps {
    left: Arc<Mutex<Option<Left>>>,
    follows: Arc<Mutex<Option<Followed>>>,
    restless: Arc<AtomicBool>,
    more: bool,
}

/// A step marked on the owner's screen for them to do themselves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Followed {
    /// Where a click does it, and what it is called.
    pub(crate) area: Rect,
    pub(crate) name: String,
    /// When its mark went up (epoch millis).
    pub(crate) shown_ms: u64,
}

/// What the last action left behind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Left {
    /// This window in front, and what has to wait until it holds still.
    Window { id: isize, wait: Wait },
    /// Something that may open an app or a page: what is in front is a guess.
    Unknown,
}

/// What the next action waits for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Wait {
    /// Typed text sets nothing off.
    Never,
    /// A key that only moved or erased: another key can follow at once.
    UnlessKeys,
    /// A stroke of a drawing: the next one is on the same sheet.
    UnlessDrag,
    Always,
}

impl Steps {
    /// These steps, for an action that is (`more`) or is not followed by another.
    #[must_use]
    pub fn then(&self, more: bool) -> Self {
        Self {
            left: Arc::clone(&self.left),
            follows: Arc::clone(&self.follows),
            restless: Arc::clone(&self.restless),
            more,
        }
    }

    /// Whether another screen action follows in the same answer: nobody reads
    /// the screen between the two, so a look now would be thrown away.
    #[must_use]
    pub fn more_follow(&self) -> bool {
        self.more
    }

    /// Something else in the answer may have opened a window.
    pub fn lose_track(&self) {
        self.leave(Left::Unknown);
    }

    pub(crate) fn leave(&self, left: Left) {
        *self.left.lock().unwrap_or_else(|e| e.into_inner()) = Some(left);
    }

    /// `None` for the first action of an answer.
    pub(crate) fn left(&self) -> Option<Left> {
        *self.left.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The screen never held still (a video): don't wait as long again.
    pub(crate) fn never_still(&self) {
        self.restless.store(true, Ordering::Relaxed);
    }

    pub(crate) fn restless(&self) -> bool {
        self.restless.load(Ordering::Relaxed)
    }

    /// The step the owner is on; the next one waits until they have done it.
    pub(crate) fn follow(&self, step: Option<Followed>) {
        *self.follows.lock().unwrap_or_else(|e| e.into_inner()) = step;
    }

    pub(crate) fn followed(&self) -> Option<Followed> {
        self.follows
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }
}

impl ToolContext {
    /// This context, for one of several screen actions in an answer.
    #[must_use]
    pub fn with_steps(mut self, steps: Steps) -> Self {
        self.steps = Some(steps);
        self
    }

    #[must_use]
    pub fn steps(&self) -> Option<&Steps> {
        self.steps.as_ref()
    }
}

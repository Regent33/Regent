//! A model's thinking: who hears it as it streams, and what asking for none does.

use serde::Serialize;
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;

/// What a model does when it is asked not to think (`model.thinking: false`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum WithoutThinking {
    /// It answers without thinking.
    Stops,
    /// It always thinks, so it is asked for the least.
    Least,
    /// Nobody could tell.
    #[default]
    Unknown,
}

type Hear = dyn Fn(&str, u32) + Send + Sync;

/// Hears the thinking as it streams, with the milliseconds since the model was
/// asked. It is private: shown to the owner, never part of the reply.
#[derive(Clone)]
pub struct ThinkingSink {
    hear: Arc<Hear>,
    asked: Instant,
    ms: Arc<AtomicU32>,
}

impl ThinkingSink {
    pub fn new(hear: impl Fn(&str, u32) + Send + Sync + 'static) -> Self {
        Self {
            hear: Arc::new(hear),
            asked: Instant::now(),
            ms: Arc::default(),
        }
    }

    /// The same listener for a model that is asked now.
    #[must_use]
    pub fn from_now(&self) -> Self {
        Self {
            hear: Arc::clone(&self.hear),
            asked: Instant::now(),
            ms: Arc::default(),
        }
    }

    pub(crate) fn send(&self, thought: &str) {
        if thought.is_empty() {
            return;
        }
        let ms = u32::try_from(self.asked.elapsed().as_millis()).unwrap_or(u32::MAX);
        self.pass_on(thought, ms.max(1));
    }

    /// A thought heard earlier, `ms` after the model was asked.
    pub fn pass_on(&self, thought: &str, ms: u32) {
        self.ms.store(ms, Ordering::Relaxed);
        (self.hear)(thought, ms);
    }

    /// How long it thought. `None` when nothing was heard.
    #[must_use]
    pub fn ms(&self) -> Option<u32> {
        Some(self.ms.load(Ordering::Relaxed)).filter(|ms| *ms > 0)
    }
}

impl fmt::Debug for ThinkingSink {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ThinkingSink")
    }
}

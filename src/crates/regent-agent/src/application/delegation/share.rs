//! What a turn shares with the agents it starts: the model it runs on, and one
//! count of tokens for the whole message.

use or_core::TokenUsage;
use regent_providers::ChatProvider;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

tokio::task_local! {
    /// Set while a turn's tools run: the agents run inside that same future.
    pub(crate) static TURN: Shared;
}

#[derive(Clone)]
pub(crate) struct Shared {
    /// Who answers this turn now. `delegate_task` was built with the session,
    /// and the owner may have switched the model since.
    pub(crate) provider: Arc<dyn ChatProvider>,
    pub(crate) spent: Spent,
}

impl Shared {
    /// The turn whose tool is running. `None`: something else called the tool.
    pub(crate) fn current() -> Option<Self> {
        TURN.try_with(Clone::clone).ok()
    }
}

/// Tokens used for one message: by its turn, its agents and theirs.
#[derive(Clone, Default)]
pub(crate) struct Spent(Arc<Count>);

#[derive(Default)]
struct Count {
    input: AtomicU64,
    output: AtomicU64,
    partial: AtomicBool,
}

impl Spent {
    pub(crate) fn add(&self, usage: &TokenUsage) {
        self.0.input.fetch_add(usage.prompt_tokens.into(), Relaxed);
        self.0
            .output
            .fetch_add(usage.completion_tokens.into(), Relaxed);
    }

    /// A call whose tokens were never reported: the count is too low, and must
    /// not be shown as complete.
    pub(crate) fn missed_one(&self) {
        self.0.partial.store(true, Relaxed);
    }

    pub(crate) fn is_complete(&self) -> bool {
        !self.0.partial.load(Relaxed)
    }

    /// What was read and what was written.
    pub(crate) fn tokens(&self) -> (u64, u64) {
        (self.0.input.load(Relaxed), self.0.output.load(Relaxed))
    }

    /// Whether `limit` (`AgentConfig::max_turn_tokens`) is used up.
    pub(crate) fn reaches(&self, limit: Option<u32>) -> bool {
        let (read, written) = self.tokens();
        limit.is_some_and(|limit| read + written >= u64::from(limit))
    }
}

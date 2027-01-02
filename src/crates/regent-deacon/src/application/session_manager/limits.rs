//! The settings that give a chat its size: how much it may hold, when it is
//! shortened, and what one message may spend. They are read again on every
//! change, so an open chat follows with its next message.

use super::SessionManager;
use crate::domain::config::DeaconConfig;
use regent_agent::{AgentConfig, CompressionConfig};

/// What config.yaml asks of every agent; the rest is the agent's own default.
#[must_use]
pub fn agent_template_from(cfg: &DeaconConfig) -> AgentConfig {
    AgentConfig {
        max_context_tokens: cfg.context.max_tokens,
        context_windows: cfg.context.windows.clone(),
        max_turn_tokens: cfg.limits.max_turn_tokens,
        compression: CompressionConfig {
            trigger_fraction: cfg.context.trigger_fraction,
            protect_last_n: cfg.context.protect_last_n,
            prune_after_turns: cfg.context.prune_after_turns,
            ..CompressionConfig::default()
        },
        ..AgentConfig::default()
    }
}

impl SessionManager {
    /// A copy of the template. What it shares (effort, the Thinking switch)
    /// stays shared.
    pub(super) fn template(&self) -> AgentConfig {
        self.agent_template
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// `context.*` and `limits.*` as config.yaml has them now. New chats start
    /// with them; an open one takes them over in `run`, where it also takes a
    /// changed model.
    // ponytail: agents a chat has already been given keep the old per-message
    // limit; the chat's own limit counts their tokens too, so it still holds.
    pub fn set_limits(&self, config: &DeaconConfig) {
        self.store.limit_the_day(config.limits.dollars_a_day);
        self.agent_template
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .take_limits(&agent_template_from(config));
    }
}

#[cfg(test)]
#[path = "tests/limits.rs"]
mod tests;

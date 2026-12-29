//! Effort, Ultra and Thinking for the sessions: what the owner set, who may
//! work the Ultra way, and who is shown a model's thinking.

use crate::application::session_manager::SessionManager;
use crate::application::session_manager::guest::guest;
use crate::application::session_manager::lifecycle::SessionKind;
use crate::application::session_manager::prompt_lines::voice_session_active;
use crate::domain::config::DeaconConfig;
use crate::domain::entities::RpcNotification;
use regent_agent::{MOST_AGENTS, Swarm};
use regent_providers::{FastMode, ThinkingSink, WithoutThinking};
use serde_json::json;
use std::sync::atomic::Ordering;
use std::sync::{Arc, OnceLock};

impl SessionManager {
    /// `model.effort`, `model.fast`, `model.thinking`, `swarm` and `chat.show_thinking`, as
    /// config.yaml has them: open chats take a change with their next model call.
    pub fn set_thinking(&self, config: &DeaconConfig) {
        let shared = self.template();
        *shared.effort.write().unwrap_or_else(|e| e.into_inner()) =
            config.model.effort.when(config.model.thinking);
        shared.fast.store(config.model.fast, Ordering::Relaxed);
        // A number written into the file by hand is brought within bounds.
        *shared.swarm.write().unwrap_or_else(|e| e.into_inner()) = Swarm {
            on: config.swarm.enabled,
            agents: config.swarm.agents.clamp(2, MOST_AGENTS),
        };
        shared
            .show_thinking
            .store(config.chat.show_thinking, Ordering::Relaxed);
    }

    /// `chat.show_thinking`, for the stored chat as for a live one.
    #[must_use]
    pub fn shows_thinking(&self) -> bool {
        self.template().show_thinking.load(Ordering::Relaxed)
    }

    /// Whether the current model has what it needs to answer, such as its key.
    #[must_use]
    pub fn can_answer(&self) -> bool {
        self.provider().can_answer()
    }

    /// What the current model does with thinking turned off.
    #[must_use]
    pub fn without_thinking(&self) -> WithoutThinking {
        self.provider().without_thinking()
    }

    /// Whether the current model has a quicker queue to answer from.
    #[must_use]
    pub fn fast_mode(&self) -> FastMode {
        self.provider().fast_mode()
    }

    /// Whether this session may work the Ultra way, and who hears it think.
    /// Ultra is for the owner's chats: never a voice call (it can't wait), a
    /// guest (it would spend the owner's money), or an agent. Thinking is
    /// private: it goes to the App and the CLI, never to a messaging app.
    pub(super) fn thinking_for(
        &self,
        kind: SessionKind,
        key: Option<&str>,
        sid_cell: &Arc<OnceLock<String>>,
    ) -> (bool, Option<ThinkingSink>) {
        let chat = kind == SessionKind::Chat && !voice_session_active();
        let sink = (chat && key.is_none()).then(|| self.thinking_sink(sid_cell));
        (chat && !guest(key), sink)
    }

    /// Sends thinking as `thinking.delta`, with the milliseconds since the model
    /// was asked. A client that doesn't know the method ignores it.
    fn thinking_sink(&self, sid_cell: &Arc<OnceLock<String>>) -> ThinkingSink {
        let (sid_cell, out_tx) = (Arc::clone(sid_cell), self.out_tx.clone());
        ThinkingSink::new(move |thought, ms| {
            let sid = sid_cell.get().cloned().unwrap_or_default();
            let params = json!({ "session_id": sid, "text": thought, "ms": ms });
            let notif = RpcNotification::new("thinking.delta", params);
            if let Ok(line) = serde_json::to_string(&notif) {
                out_tx.send(line).ok();
            }
        })
    }
}

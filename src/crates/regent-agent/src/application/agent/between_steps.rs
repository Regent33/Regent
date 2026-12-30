//! What a running turn asks between its steps. The turn owns the `Agent`, so
//! nothing can reach in from outside; it asks through these two checks: has
//! the model been switched, and has anyone paused it or sent it something.

use super::Agent;
use crate::domain::config::AgentConfig;
use futures::future::BoxFuture;
use regent_kernel::{ChatMessage, RegentError};
use regent_providers::ChatProvider;
use regent_tools::ToolCatalog;
use std::sync::Arc;

/// Asked before each model call: a newer provider when the model was switched
/// while this turn runs (the deacon's routing epoch), else `None`.
pub type ProviderRefresh = Arc<dyn Fn() -> Option<Arc<dyn ChatProvider>> + Send + Sync>;

/// Something said to a turn while it runs, and who wrote it (ADR-051).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    Owner(String),
    /// Another chat's model passed it on; `from` is where that chat may have
    /// got it, when not from the user.
    PassedOn {
        text: String,
        from: Option<&'static str>,
    },
}

/// Asked between two steps. It takes as long as the turn is paused, then
/// hands over what was said to it.
pub type StepGate = Arc<dyn Fn() -> BoxFuture<'static, Vec<Said>> + Send + Sync>;

// `outside::own_words` reads these after a restart: what follows the first is
// the owner's, what follows the second is nobody's word.
pub(super) const OWNER_SAYS: &str = "[System note — the user sent this while you work. Take it into account \
     and go on with the job; your final report covers the whole job, this included.]";
pub(super) const PASSED_ON: &str = "[Background job — sent while you work, through the chat that started this \
     job. Take it into account and go on; your final report covers the whole job, this included.]";

impl Agent {
    /// How much this chat may hold and spend, after the owner changed it.
    pub fn set_limits(&mut self, from: &AgentConfig) {
        self.config.take_limits(from);
    }

    /// Installs the check asked before each model call (T4 step 6), so a long
    /// turn takes a model switch on its next step. `None` turns it off, as a
    /// one-turn model override does: that turn keeps the model it was given.
    pub fn set_provider_refresh(&mut self, refresh: Option<ProviderRefresh>) {
        self.provider_refresh = refresh;
    }

    /// Swaps in the newer provider when the hook has one; the new model's
    /// cache is cold, like a turn-start routing swap.
    pub(crate) fn refresh_provider(&mut self) {
        if let Some(provider) = self.provider_refresh.as_ref().and_then(|refresh| refresh()) {
            self.provider = provider;
            self.note_cache_reset("routing");
        }
    }

    /// Changes this session's tools between two turns. The list of tools goes
    /// ahead of the chat, so the provider reads all of it anew, once.
    pub fn change_tools(
        &mut self,
        change: impl FnOnce(&mut ToolCatalog) -> Result<(), RegentError>,
    ) -> Result<(), RegentError> {
        let mut catalog = (*self.catalog).clone();
        change(&mut catalog)?;
        self.catalog = std::sync::Arc::new(catalog);
        self.note_cache_reset("tiering");
        Ok(())
    }

    /// Lets someone pause this agent's turns and talk to them.
    pub fn set_step_gate(&mut self, gate: StepGate) {
        self.step_gate = Some(gate);
    }

    /// The same, unless someone already can.
    pub fn set_step_gate_if_none(&mut self, gate: StepGate) {
        self.step_gate.get_or_insert(gate);
    }

    /// A safe point: every tool call has its result. Waits while paused, then
    /// adds what was said as one user message. `true`: there was something.
    pub(crate) async fn between_steps(&mut self) -> Result<bool, RegentError> {
        let Some(gate) = self.step_gate.clone() else {
            return Ok(false);
        };
        let said = tokio::select! {
            biased;
            () = self.cancel.cancelled() => return Err(RegentError::Interrupted),
            said = gate() => said,
        };
        if said.is_empty() {
            return Ok(false);
        }
        let mut head = OWNER_SAYS;
        let mut texts = Vec::with_capacity(said.len());
        for one in said {
            let text = match one {
                Said::Owner(text) => {
                    self.owner_says(&text);
                    text
                }
                Said::PassedOn { text, from } => {
                    head = PASSED_ON;
                    if let Some(from) = from {
                        self.heard(from, &text);
                    }
                    text
                }
            };
            texts.push(text);
        }
        let message = ChatMessage::user(format!("{head}\n\n{}", texts.join("\n\n")));
        self.transcript.push(message.clone())?;
        self.persist(message, None, None).await?;
        Ok(true)
    }
}

//! What reaches into a chat turn while it runs: words the owner adds
//! (`/steer`, `/subgoal`), and the copies of files it is about to change
//! (`/rollback`).

use super::SessionManager;
use super::turn_files::TurnFiles;
use crate::domain::errors::DeaconError;
use regent_agent::{Agent, Said, StepGate};
use regent_kernel::SessionId;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub(super) struct LiveTurns {
    /// Said to a running turn, not read yet.
    said: Mutex<HashMap<SessionId, Vec<String>>>,
    /// What was added to each running `/goal` since it started.
    added: Mutex<HashMap<SessionId, String>>,
    pub(super) files: Arc<TurnFiles>,
}

impl LiveTurns {
    fn add(&self, session: &SessionId, text: String) {
        if let Ok(mut said) = self.said.lock() {
            said.entry(session.clone()).or_default().push(text);
        }
    }

    fn take(&self, session: &SessionId) -> Vec<String> {
        let mut said = self.said.lock().ok();
        let texts = said.as_mut().and_then(|said| said.remove(session));
        texts.unwrap_or_default()
    }

    pub(super) fn open_goal(&self, session: &SessionId) {
        if let Ok(mut added) = self.added.lock() {
            added.insert(session.clone(), String::new());
        }
    }

    pub(super) fn added_to_goal(&self, session: &SessionId) -> String {
        let added = self.added.lock().ok();
        let text = added.and_then(|added| added.get(session).cloned());
        text.unwrap_or_default()
    }

    /// Ends the goal. With `checked`, only if nothing was added since that:
    /// `false` means something was, and the goal goes on.
    pub(super) fn close_goal(&self, session: &SessionId, checked: Option<&str>) -> bool {
        let Ok(mut added) = self.added.lock() else {
            return true;
        };
        let now = added.get(session);
        let grew = checked.is_some_and(|checked| now.is_some_and(|now| now != checked));
        if !grew {
            added.remove(session);
        }
        !grew
    }
}

impl SessionManager {
    /// Hands `text` to the turn `session_id` is running, which reads it before
    /// its next step. `false`: no turn is running, so there is nobody to tell.
    pub async fn steer(&self, session_id: &SessionId, text: &str) -> Result<bool, DeaconError> {
        if self.known(session_id).await?.try_lock().is_ok() {
            return Ok(false);
        }
        self.live_turns.add(session_id, text.to_owned());
        Ok(true)
    }

    /// `/subgoal`: one more thing the running goal needs. The turn at work
    /// hears it, and the check looks for it. `false`: no goal is running.
    pub async fn add_to_goal(
        &self,
        session_id: &SessionId,
        text: &str,
    ) -> Result<bool, DeaconError> {
        self.known(session_id).await?;
        {
            let mut added = self.live_turns.added.lock().ok();
            let Some(added) = added.as_mut().and_then(|all| all.get_mut(session_id)) else {
                return Ok(false);
            };
            added.push_str("\nAlso: ");
            added.push_str(text);
        }
        // Between two turns nobody listens, and the next one starts from the goal.
        let said = format!("Added to the goal: {text}");
        self.steer(session_id, &said).await?;
        Ok(true)
    }

    /// Lets the owner talk to this turn. A background worker already has its
    /// own ear (`listen_as_job`) and keeps it.
    pub(super) fn listen_as_chat(&self, session_id: &SessionId, agent: &mut Agent) {
        let (live, session) = (Arc::clone(&self.live_turns), session_id.clone());
        let gate: StepGate = Arc::new(move || {
            let said = live.take(&session).into_iter().map(Said::Owner).collect();
            Box::pin(std::future::ready(said))
        });
        agent.set_step_gate_if_none(gate);
    }

    /// The turn failed or was stopped: what was meant for it must not surface
    /// in the next one.
    pub(super) fn forget_steering(&self, session_id: &SessionId) {
        self.live_turns.take(session_id);
    }
}

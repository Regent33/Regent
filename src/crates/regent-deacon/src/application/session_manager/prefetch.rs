//! Look-ahead for a session's next turn (see `Agent::prefetch`).

use super::SessionManager;
use regent_agent::Agent;
use regent_kernel::SessionId;
use serde_json::Value;
use std::sync::Arc;

impl SessionManager {
    /// Runs `tool(args)` for `session_id`'s next turn when it is an allowlisted
    /// read. A screenshot starts under the session lock, then runs outside it
    /// so an unrelated question can proceed. Returns None for a missing session.
    pub async fn prefetch(&self, session_id: &SessionId, tool: &str, args: Value) -> Option<bool> {
        let agent = {
            let entries = self.entries.lock().await;
            Arc::clone(&entries.get(session_id)?.agent)
        };
        let mut agent = agent.lock().await;
        Some(agent.prefetch(tool, args).await)
    }
}

/// A local session's first message carries the project's rules and files (see
/// `Agent::look_at_the_project`). Not a platform conversation, whose sender
/// doesn't own this computer's files, and not a voice call, where the read
/// would only delay the first word.
pub(super) async fn look_at_the_project(agent: &mut Agent, conversation_key: Option<&str>) {
    if conversation_key.is_none() && !super::prompt_lines::voice_session_active() {
        agent.look_at_the_project().await;
    }
}

//! The commands a project brings along (`regent_tools::infra::project::commands`),
//! for the session that works in it.

use super::SessionManager;
use regent_kernel::SessionId;
use regent_tools::infra::project::commands::{ProjectCommand, called, commands_of};

impl SessionManager {
    pub async fn project_commands(&self, session_id: &SessionId) -> Vec<ProjectCommand> {
        let folder = self.workspace_root(session_id).await;
        folder
            .map(|folder| commands_of(&folder))
            .unwrap_or_default()
    }

    /// `text` is the message as it goes to the model, `typed` what the person
    /// wrote in it. Where that calls one of the project's commands, the model is
    /// told which.
    pub async fn by_its_command(
        &self,
        session_id: &SessionId,
        typed: &str,
        text: String,
    ) -> String {
        if !typed.trim_start().starts_with('/') {
            return text;
        }
        let folder = self.workspace_root(session_id).await;
        match folder.and_then(|folder| called(typed, &folder)) {
            Some(call) => text.replacen(typed, &call, 1),
            None => text,
        }
    }
}

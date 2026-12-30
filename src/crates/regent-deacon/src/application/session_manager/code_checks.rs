//! What looks at a coding run's work: the project's own tests, and a review
//! under a skill. Split from `code.rs` (file-size rule).

use super::SessionManager;
use super::lifecycle::SessionKind;
use crate::domain::errors::DeaconError;
use regent_kernel::SessionId;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

impl SessionManager {
    /// What runs the project's tests after a turn: the terminal of the session
    /// that did the work, so its sandbox and none of Regent's keys. It knows
    /// what that session read: a page may be behind the tests.
    pub(super) async fn code_verifier(
        &self,
        session_id: &SessionId,
    ) -> Result<regent_code::VerifyRunner, DeaconError> {
        let terminal = self
            .terminal_backend(&Arc::new(OnceLock::from(session_id.to_string())))
            .map_err(DeaconError::Core)?;
        let agent = self.agent_of(session_id).await;
        let agent = agent.ok_or_else(|| DeaconError::SessionNotFound(session_id.to_string()))?;
        let ctx = agent.lock().await.context();
        Ok(regent_code::VerifyRunner::new(terminal, ctx))
    }

    /// One read-only review turn: a `CodePlan`-kind session (write tools
    /// physically absent) wearing `skill` reviews the diff.
    pub(super) async fn run_review_phase(
        &self,
        skill: &str,
        task: &str,
        diff: &str,
        workspace: Option<PathBuf>,
    ) -> Result<String, DeaconError> {
        // The reviewer reads surrounding files for context, so it must sit in
        // the same tree the diff came from.
        let session_id = self
            .create_session_keyed(None, SessionKind::CodePlan, Some(skill), workspace)
            .await?;
        self.run_turn(
            &session_id,
            &format!(
                "Review the changes just made for the task below, following your active \
                 skill's instructions. Judge the DIFF (you may read surrounding files for \
                 context). Report your findings as your reply.\n\nTask: {task}\n\nDiff:\n{diff}"
            ),
        )
        .await
    }
}

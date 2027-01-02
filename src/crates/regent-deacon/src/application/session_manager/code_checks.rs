//! What looks at a coding run's work: the project's own tests, and a review
//! under a skill. Split from `code.rs` (file-size rule).

use super::SessionManager;
use super::lifecycle::SessionKind;
use crate::domain::errors::DeaconError;
use regent_code::{Checkpoint, GitCheckpoint, Verifier, VerifyOutcome, VerifyRunner};
use regent_kernel::SessionId;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

/// `Checkpoint::take_back`, also when the run is stopped meanwhile: halfway, the
/// work would be out of the folder and nobody told.
pub(super) async fn take_back(
    checkpoint: GitCheckpoint,
    id: String,
    tests: VerifyRunner,
    folder: PathBuf,
) -> (bool, String) {
    let back = tokio::spawn(async move { checkpoint.take_back(&id, &tests, &folder).await });
    back.await
        .unwrap_or_else(|why| (false, format!("Taking the work back failed: {why}")))
}

/// Gap H4: bounded fix turns after a red verify before the revert backstop.
const MAX_FIX_ATTEMPTS: u32 = 2;

/// What the project's tests said of a run's work.
pub(super) struct Tested {
    /// `None`: no tests here, or they couldn't be run.
    pub verify: Option<VerifyOutcome>,
    pub fix_attempts: u32,
    /// Why they couldn't be run: no verdict, so nothing is undone.
    pub unchecked: Option<String>,
}

impl Tested {
    pub fn red(&self) -> bool {
        self.verify.as_ref().is_some_and(|tests| !tests.passed)
    }
}

impl SessionManager {
    /// Runs the project's tests and, while they are red, feeds their output back
    /// into the session that did the work: its context holds what it just did.
    pub(super) async fn until_green(
        &self,
        session_id: &SessionId,
        verifier: &VerifyRunner,
        folder: &Path,
        report: &mut String,
    ) -> Result<Tested, DeaconError> {
        let (mut verify, mut unchecked) = match verifier.verify(folder).await {
            Ok(verify) => (verify, None),
            Err(why) => (None, Some(why.to_string())),
        };
        let mut fix_attempts = 0;
        loop {
            if let Some(outcome) = &verify {
                self.emit_event(
                    "code.verify",
                    serde_json::json!({
                        "session_id": session_id.to_string(),
                        "passed": outcome.passed,
                        "summary": outcome.summary,
                        "fix_attempts": fix_attempts,
                    }),
                );
            }
            let red = match &verify {
                Some(outcome) if !outcome.passed && fix_attempts < MAX_FIX_ATTEMPTS => outcome,
                _ => break,
            };
            fix_attempts += 1;
            tracing::info!(fix_attempts, "verify red — running a fix turn");
            let asked = regent_code::fix_prompt(red);
            let fix = self.run_turn(session_id, &asked);
            *report = self.to_the_end(session_id, fix).await?;
            match verifier.verify(folder).await {
                Ok(again) => verify = again,
                Err(why) => {
                    // The red verdict stands: nothing has shown a fix.
                    unchecked = Some(why.to_string());
                    break;
                }
            }
        }
        Ok(Tested {
            verify,
            fix_attempts,
            unchecked,
        })
    }

    /// What runs the project's tests after a turn: the terminal of the session
    /// that did the work, so its sandbox and none of Regent's keys. It knows
    /// what that session read: a page may be behind the tests.
    pub(super) async fn code_verifier(
        &self,
        session_id: &SessionId,
    ) -> Result<VerifyRunner, DeaconError> {
        let terminal = self
            .terminal_backend(&Arc::new(OnceLock::from(session_id.to_string())))
            .map_err(DeaconError::Core)?;
        let agent = self.agent_of(session_id).await;
        let agent = agent.ok_or_else(|| DeaconError::SessionNotFound(session_id.to_string()))?;
        let ctx = agent.lock().await.context();
        Ok(VerifyRunner::new(terminal, ctx))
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

//! Big coding work is tried by someone who didn't write it before it is handed
//! over (ADR-067): a fresh session that can read and run, and changes nothing.
//! What it finds goes back to the writer once.

use super::SessionManager;
use super::code_checks::Tested;
use super::lifecycle::SessionKind;
use crate::domain::errors::DeaconError;
use regent_code::{Checkpoint, GitCheckpoint, VerifyRunner};
use regent_kernel::{RegentError, SessionId};
use std::path::{Path, PathBuf};

/// So many files are a program, or a big part of one. A look costs about as
/// much as reading all of the work once more.
const BIG: usize = 6;

/// The run whose work is looked at.
pub(super) struct Run<'a> {
    pub writer: &'a SessionId,
    pub task: &'a str,
    pub folder: &'a Path,
    /// The folder the session was opened in, if any.
    pub workspace: Option<PathBuf>,
    pub checkpoint: &'a GitCheckpoint,
    /// Before the work, and how many files weren't committed then. `None`: no
    /// git here, so nothing says how big the work is.
    pub snapshot: Option<&'a str>,
    pub open_before: Option<usize>,
    pub tests: &'a VerifyRunner,
}

impl SessionManager {
    /// Has big work that isn't red looked at, and what was found put right.
    pub(super) async fn look_again(
        &self,
        run: Run<'_>,
        report: &mut String,
        tested: Tested,
    ) -> Result<Tested, DeaconError> {
        let open = run.checkpoint.open_files().await;
        let big = (open.zip(run.open_before)).is_some_and(|(now, then)| now >= then + BIG);
        if !big || tested.red() {
            return Ok(tested);
        }
        let Some(found) = self.found_by_another(&run).await? else {
            return Ok(tested);
        };
        let good = match run.snapshot {
            Some(id) => run.checkpoint.keep_as_it_is(id).await.ok().flatten(),
            None => None,
        };
        let asked = regent_code::found_prompt(&found);
        let repair = self.run_turn(run.writer, &asked);
        *report = self.to_the_end(run.writer, repair).await?;
        let again = self.until_green(run.writer, run.tests, run.folder, report);
        let again = again.await?;
        let Some(good) = good else {
            return Ok(again);
        };
        let back = again.red() && run.checkpoint.bring_back(&good).await.is_ok();
        run.checkpoint.forget(&good).await;
        if !back {
            return Ok(again);
        }
        report.push_str(&format!(
            "\n\nA second look at the work found the points below. Their repair broke the tests, \
             so the files are as they were before it, with the tests passing:\n{found}"
        ));
        Ok(tested)
    }

    /// What someone else finds wrong with the work. A look that fails is no
    /// reason to lose the work, but one that is stopped stops the run.
    async fn found_by_another(&self, run: &Run<'_>) -> Result<Option<String>, DeaconError> {
        let (kind, folder) = (SessionKind::CodeCheck, run.workspace.clone());
        let other = self.create_session_keyed(None, kind, None, folder).await?;
        // The chat shows its steps beside the writer's.
        let params = serde_json::json!({ "session_id": other.to_string() });
        self.emit_event("code.checking", params);
        let asked = regent_code::check_prompt(run.task);
        let look = self.run_turn(&other, &asked);
        let said = self.to_the_end(&other, look).await;
        let found = match said {
            Ok(found) => found.trim().to_owned(),
            Err(DeaconError::Core(RegentError::Interrupted)) => {
                return Err(DeaconError::Core(RegentError::Interrupted));
            }
            Err(why) => {
                tracing::warn!(%why, "the second look failed");
                return Ok(None);
            }
        };
        // A page it read may be behind its words.
        if let Some(agent) = self.agent_of(&other).await
            && let Some(from) = agent.lock().await.has_read().1
        {
            self.heard(run.writer, from, &found).await;
        }
        let nothing = found.is_empty() || found.trim_end_matches('.') == regent_code::NOTHING;
        tracing::info!(session = %other, nothing, "a second look at big work");
        Ok((!nothing).then_some(found))
    }
}

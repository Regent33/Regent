//! What the harness needs from outside: the project's own checks, and a way back.

use crate::domain::VerifyOutcome;
use async_trait::async_trait;
use regent_kernel::RegentError;
use std::path::Path;

/// Runs the repo's detected verify lane after an edit batch. Split from the
/// harness so the loop is testable without spawning real build commands.
#[async_trait]
pub trait Verifier: Send + Sync {
    /// `Ok(None)` = no verify lane detected (verify skipped); `Ok(Some(_))` =
    /// the lane ran, with its pass/fail outcome.
    async fn verify(&self, workspace: &Path) -> Result<Option<VerifyOutcome>, RegentError>;
}

/// Snapshots the working tree before execution so a failed verify can revert to
/// the last green state (compensation/saga — never stack on a broken state).
#[async_trait]
pub trait Checkpoint: Send + Sync {
    /// `Ok(None)` = cannot snapshot here (e.g. not a git repo) → revert will
    /// degrade to report-only, surfaced rather than silently skipped.
    async fn snapshot(&self) -> Result<Option<String>, RegentError>;
    /// Restores the working tree to snapshot `id`. What it held is kept first,
    /// under the name this returns; `None` when nothing had changed.
    async fn restore(&self, id: &str) -> Result<Option<String>, RegentError>;
    /// Puts what `restore` kept as `kept` back into the folder.
    async fn bring_back(&self, kept: &str) -> Result<(), RegentError>;
    /// The tests stayed red after the work on top of snapshot `id`. Work that
    /// broke them goes; work that found them red, or found none, stays (the
    /// owner, 2027-01-01). Returns whether it is gone, and what to say of it.
    async fn take_back(&self, id: &str, tests: &dyn Verifier, folder: &Path) -> (bool, String) {
        let kept = match self.restore(id).await {
            Ok(Some(kept)) => kept,
            Ok(None) => {
                let said = "The tests are red, and this task changed no file.";
                return (false, said.to_owned());
            }
            Err(why) => {
                let said = format!("The tests stayed red. The changes weren't taken back: {why}");
                return (false, said);
            }
        };
        let way_back = format!(
            "git keeps it as `{kept}`, and `git checkout {kept} -- .` in the project folder \
             brings it back."
        );
        // The folder is as it was before the work, so this is how the tests were.
        let before = tests.verify(folder).await.ok().flatten();
        if before.is_some_and(|tests| tests.passed) {
            let said = format!(
                "The tests passed before this task and not after it, so the files are as they \
                 were. The work isn't lost: {way_back}"
            );
            return (true, said);
        }
        match self.bring_back(&kept).await {
            Ok(()) => {
                let said = "The tests are still red. They didn't pass before this task either, \
                            so its work stays.";
                (false, said.to_owned())
            }
            Err(why) => {
                let said = format!(
                    "The tests are red, as before this task. Its work couldn't be put back into \
                     the folder ({why}), but it isn't lost: {way_back}"
                );
                (true, said)
            }
        }
    }
    /// A cheap fingerprint of the working tree, or `None` where one cannot be
    /// taken. Used only to answer "did that fix turn change anything?" — see
    /// the fix loop below. Defaults to `None` so a Checkpoint that cannot
    /// fingerprint simply keeps the old always-re-verify behaviour.
    async fn fingerprint(&self) -> Option<String> {
        None
    }
}

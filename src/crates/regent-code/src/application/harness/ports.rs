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
    /// [`Self::restore`], told in `report`. `true` once the files are as they
    /// were; when they can't be kept they stay, and the work isn't failed.
    async fn take_back(&self, id: &str, report: &mut String) -> bool {
        let (said, back) = match self.restore(id).await {
            Ok(None) => return true,
            Ok(Some(kept)) => (
                format!(
                    "The tests stayed red, so the files are as they were before this task. The \
                     work isn't lost: git keeps it as `{kept}`, and `git checkout {kept} -- .` in \
                     the project folder brings it back."
                ),
                true,
            ),
            Err(why) => (
                format!("The tests stayed red. The changes weren't taken back: {why}"),
                false,
            ),
        };
        report.push_str(&format!("\n\n{said}"));
        back
    }
    /// A cheap fingerprint of the working tree, or `None` where one cannot be
    /// taken. Used only to answer "did that fix turn change anything?" — see
    /// the fix loop below. Defaults to `None` so a Checkpoint that cannot
    /// fingerprint simply keeps the old always-re-verify behaviour.
    async fn fingerprint(&self) -> Option<String> {
        None
    }
}

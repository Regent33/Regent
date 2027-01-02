//! A project's own builds and tests, outside the Windows sandbox (ADR-059).
//! They work inside since ADR-066. Where the sandbox stops one all the same,
//! the owner is asked once for each project, by a card that only a person
//! answers: not Auto mode, not `--yes`. What was read from outside is asked
//! about before this, for every program (`terminal::may_start`).

use super::{SandboxHost, SandboxedBackend, lock};
use crate::domain::builds::builds;
use crate::domain::entities::ToolContext;
use regent_kernel::paths::spawn_cwd;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Gets Regent's home and the project.
pub type Keep = Arc<dyn Fn(&Path, &Path) + Send + Sync>;

impl SandboxHost {
    /// `keep` writes a project the owner said yes for into their settings.
    pub fn keep_builds_with(&self, keep: Keep) {
        let _ = self.keep.set(keep);
    }

    fn may_build(&self, project: &Path) -> bool {
        let same = |known: &PathBuf| std::fs::canonicalize(known).ok();
        let project = std::fs::canonicalize(project).ok();
        project.is_some()
            && (lock(&self.state).policy.builds_outside.iter()).any(|p| same(p) == project)
    }

    fn let_build(&self, project: &Path) {
        lock(&self.state)
            .policy
            .builds_outside
            .push(project.to_owned());
        if let Some(keep) = self.keep.get() {
            keep(&self.regent_home, project);
        }
    }
}

fn could(host: &SandboxHost, command: &str, cwd: &Path, ctx: &ToolContext) -> bool {
    cfg!(windows)
        && !ctx.is_untrusted()
        && !ctx.outside().unattended()
        && builds(command, cwd, &ctx.cwd)
        && !host.is_regents_own(&ctx.cwd)
}

impl SandboxedBackend {
    /// Whether the owner lets this command run without the sandbox. Regent's
    /// own folder and work nobody watches never do.
    pub(super) fn builds_outside(&self, command: &str, cwd: &Path, ctx: &ToolContext) -> bool {
        could(&self.host, command, cwd, ctx) && self.host.may_build(&spawn_cwd(&ctx.cwd))
    }

    /// The same, and it is asked about the first time.
    pub(super) async fn may_build_outside(
        &self,
        command: &str,
        cwd: &Path,
        ctx: &ToolContext,
    ) -> bool {
        if !could(&self.host, command, cwd, ctx) {
            return false;
        }
        let project = spawn_cwd(&ctx.cwd);
        let mut said_no = self.said_no.lock().await;
        if self.host.may_build(&project) {
            return true;
        }
        if said_no.contains(&project) || !ctx.approval.can_ask_to_spend() {
            return false;
        }
        let why = format!(
            "The Windows sandbox stopped this build. Your yes lets builds and tests of {} run \
             outside it from now on, with all your rights on this computer, as if you had started \
             them. You can take it back in Settings, Safety.",
            project.display()
        );
        // Only a person answers this kind of card.
        if ctx
            .approval
            .request_spend("terminal", command, &why)
            .await
            .denied()
        {
            said_no.insert(project);
            return false;
        }
        self.host.let_build(&project);
        true
    }
}

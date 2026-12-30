//! Infra for the harness: the verify runner (runs the detected test/build
//! command in the session's terminal), the git checkpoint that backs revert-to-last-green, the
//! read/write git operations a workspace surface needs (status/diff/commit/
//! push), and the edit-time diagnostics decorator.

mod checkpoint;
mod diagnostics;
mod git_changes;
mod git_ops;
mod git_push;
mod host_git;
mod project_tool;
mod verify;

pub use checkpoint::GitCheckpoint;
pub use diagnostics::{Diagnostics, wrap_diagnostics};
pub use git_changes::git_changes;
pub use git_ops::{GitStatus, GitStatusEntry, git_commit, git_diff, git_status};
pub use git_push::git_push;
pub use verify::VerifyRunner;

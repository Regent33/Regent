//! Git-backed working-tree checkpoint for revert-to-last-green. Snapshot
//! captures the pre-execute tree state (preserving any pre-existing uncommitted
//! work); restore rewinds tracked modifications/deletions and removes files the
//! execute phase newly created. Outside a git repo, snapshot returns `None` so
//! the harness degrades to report-only rather than guessing.
//!
//! Given the session's sandbox ([`GitCheckpoint::with_sandbox`]), every git
//! call runs inside it, so a filter a sandboxed command planted runs
//! sandboxed (sandbox critic r2 CR3).

mod keep;

use super::host_git::DIFF_HEAD;
use crate::application::Checkpoint;
use async_trait::async_trait;
use regent_kernel::RegentError;
use regent_sandbox::Wrap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// Reverts via `git`, rooted at a workspace directory.
pub struct GitCheckpoint {
    workspace: PathBuf,
    /// Where git runs; `None` is the host.
    sandbox: Option<Arc<dyn Wrap>>,
    /// Untracked files present at snapshot time. On restore, untracked files
    /// NOT in this set were created during execute and are removed.
    /// ponytail: assumes one snapshot→restore per instance (one harness run),
    /// which is exactly how the harness uses it.
    untracked_before: Mutex<Vec<String>>,
}

impl GitCheckpoint {
    #[must_use]
    pub fn new(workspace: impl Into<PathBuf>) -> Self {
        Self {
            workspace: workspace.into(),
            sandbox: None,
            untracked_before: Mutex::new(Vec::new()),
        }
    }

    /// Runs every git call inside `sandbox`.
    #[must_use]
    pub fn with_sandbox(mut self, sandbox: Arc<dyn Wrap>) -> Self {
        self.sandbox = Some(sandbox);
        self
    }

    /// Runs a git subcommand, returning stdout with only its trailing newline
    /// removed. NOT `.trim()`: that strips leading whitespace from the whole
    /// buffer, and git sorts `0x20` before nearly every printable character, so
    /// an untracked file named " leading.txt" is deterministically the first
    /// record and lost its space — re-opening, for whitespace-prefixed names,
    /// exactly the content-blind hole `-z` was added to close.
    async fn git(&self, args: &[&str]) -> Result<String, RegentError> {
        let output = super::host_git::run(&self.workspace, args, self.sandbox.as_deref())
            .await
            .map_err(ckpt_err)?;
        if output.code != Some(0) {
            return Err(ckpt_err(format!(
                "git {} failed: {}",
                args.join(" "),
                String::from_utf8_lossy(&output.stderr).trim()
            )));
        }
        Ok(String::from_utf8_lossy(&output.stdout)
            .trim_end_matches(['\n', '\r'])
            .to_owned())
    }

    async fn is_git_repo(&self) -> bool {
        self.git(&["rev-parse", "--is-inside-work-tree"])
            .await
            .map(|out| out == "true")
            .unwrap_or(false)
    }

    /// Currently-untracked, non-ignored files.
    ///
    /// `-z` for NUL separation, because git's default `core.quotePath` C-quotes
    /// any path with a non-ASCII byte — `café.rs` comes back as the literal
    /// `"caf\303\251.rs"`. Joining THAT to the workspace resolves to nothing,
    /// which silently broke both callers: `fingerprint` hashed the unreadable
    /// marker instead of the file's contents (re-opening the very blind spot it
    /// was written to close), and `restore` failed to remove such a file.
    /// `-z` also makes a path containing a newline unambiguous.
    async fn untracked(&self) -> Result<Vec<String>, RegentError> {
        let out = self
            .git(&["ls-files", "--others", "--exclude-standard", "-z"])
            .await?;
        Ok(out
            .split('\0')
            .filter(|p| !p.is_empty())
            .map(str::to_owned)
            .collect())
    }

    /// The untracked files that weren't there at snapshot time. A repo inside
    /// this one ends with a slash, and is left alone.
    async fn new_since_snapshot(&self) -> Result<Vec<String>, RegentError> {
        let mut new = self.untracked().await?;
        let before = self.untracked_before.lock().expect("checkpoint mutex");
        new.retain(|path| !path.ends_with('/') && !before.contains(path));
        Ok(new)
    }
}

fn ckpt_err(message: impl Into<String>) -> RegentError {
    RegentError::Tool {
        tool: "checkpoint".into(),
        message: message.into(),
    }
}

#[async_trait]
impl Checkpoint for GitCheckpoint {
    /// Tracked changes, plus the CONTENT of untracked files.
    ///
    /// Status and `diff HEAD` between them cover tracked work, but neither can
    /// see inside an untracked file: `?? path` is printed identically whatever
    /// the file holds, and `diff HEAD` does not consider untracked paths at
    /// all. That gap is the common `regent-code` shape — the execute turn
    /// CREATES a file (never staged), verify goes red on an error inside it,
    /// and the fix turn edits that same new file. A fingerprint blind to the
    /// edit reports "nothing changed", the gate is skipped, the stale red
    /// stands, and `restore` then deletes the very file the fix corrected.
    /// So untracked content is hashed, not just listed.
    async fn fingerprint(&self) -> Option<String> {
        if !self.is_git_repo().await {
            return None;
        }
        let status = ["status", "--porcelain", "-uall", "--ignore-submodules=all"];
        let status = self.git(&status).await.ok()?;
        let diff = self.git(DIFF_HEAD).await.unwrap_or_default();
        let mut hasher = DefaultHasher::new();
        // `--exclude-standard` (see `untracked`) already drops ignored paths,
        // so this reads new source files, not build output.
        for path in self.untracked().await.unwrap_or_default() {
            path.hash(&mut hasher);
            match tokio::fs::read(self.workspace.join(&path)).await {
                Ok(bytes) => bytes.hash(&mut hasher),
                // Unreadable (racing delete, permissions) — record the failure
                // itself so it still differs from a readable file.
                Err(_) => 0u8.hash(&mut hasher),
            }
        }
        Some(format!("{status}\u{1}{diff}\u{1}{:x}", hasher.finish()))
    }

    async fn snapshot(&self) -> Result<Option<String>, RegentError> {
        if !self.is_git_repo().await {
            return Ok(None);
        }
        // `git init` and nothing committed yet: no state to go back to.
        let Ok(head) = self.git(&["rev-parse", "--verify", "-q", "HEAD"]).await else {
            return Ok(None);
        };
        let untracked = self.untracked().await?;
        // `stash create` captures tracked changes as a dangling commit WITHOUT
        // touching the working tree; empty when the tree is clean → use HEAD.
        let stash = self
            .git(&["stash", "create", "regent-code checkpoint"])
            .await;
        let base = match stash {
            Ok(stash) if !stash.is_empty() => stash,
            Ok(_) => head,
            // It also ends with 1, without a word, when a file was written
            // again with the same words: clean once git has read it.
            Err(_) if self.git(DIFF_HEAD).await.is_ok_and(|d| d.is_empty()) => head,
            Err(why) => return Err(why),
        };
        *self.untracked_before.lock().expect("checkpoint mutex") = untracked;
        Ok(Some(base))
    }

    async fn restore(&self, id: &str) -> Result<Option<String>, RegentError> {
        // Only what `snapshot` returns, a hex commit id: it reaches `checkout`
        // (and, sandboxed, a cmd.exe line).
        if id.is_empty() || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(ckpt_err(format!("{id:?} is not a checkpoint id")));
        }
        let new = self.new_since_snapshot().await?;
        let kept = self.keep(id, &new).await?;
        // Restore tracked files (modified + deleted) to the snapshot state.
        self.git(&["checkout", id, "--", "."]).await?;
        // Remove files the execute phase newly created (untracked now, but not
        // at snapshot); pre-existing untracked work is left untouched.
        for path in self.new_since_snapshot().await? {
            let full = self.workspace.join(&path);
            if full.is_file() {
                std::fs::remove_file(&full).map_err(|e| ckpt_err(e.to_string()))?;
            }
        }
        Ok(kept)
    }

    async fn bring_back(&self, kept: &str) -> Result<(), RegentError> {
        // What the work had deleted goes again; files git doesn't know stay.
        self.git(&["checkout", "--no-overlay", kept, "--", "."])
            .await?;
        self.git(&["reset", "-q", "--", "."]).await.map(drop)
    }
}

#[cfg(test)]
#[path = "checkpoint_tests.rs"]
mod tests;

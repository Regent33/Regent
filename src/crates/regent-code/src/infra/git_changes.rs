//! What the owner reads before a commit: every changed file, the new ones too,
//! and nothing cut off. `git_diff` is for a reviewing model: it leaves new files
//! out and ends after 60,000 letters, so the App said "31 changes" and showed 23
//! (owner, 2026-12-30).

use super::git_ops::{git, repo_root};
use super::host_git::DIFF_HEAD;
use regent_sandbox::Wrap;
use std::fmt::Write as _;
use std::path::Path;

/// A new file bigger than this is named and not shown.
const BIGGEST: u64 = 512 * 1024;
/// So much of all new files together.
const TOGETHER: usize = 4 * 1024 * 1024;

/// The working tree against HEAD as one diff, new files as all added. `None`
/// outside a repo.
pub async fn git_changes(cwd: &Path, sb: Option<&dyn Wrap>) -> Option<String> {
    let root = repo_root(cwd)?.canonicalize().ok()?;
    // Before the first commit there is no HEAD, and every file is new or staged.
    let mut diff = git(cwd, DIFF_HEAD, sb).await.unwrap_or_default();
    let ask = [
        "ls-files",
        "--others",
        "--exclude-standard",
        "-z",
        "--full-name",
        ":/",
    ];
    let new = git(cwd, &ask, sb).await.ok()?;
    let most = diff.len() + TOGETHER;
    for path in new.split('\0').filter(|path| !path.is_empty()) {
        let shown = (diff.len() < most).then(|| new_file(&root, path)).flatten();
        let _ = write!(diff, "\ndiff --git a/{path} b/{path}\nnew file mode 100644");
        diff += &shown.unwrap_or_default();
    }
    Some(diff.trim_start_matches('\n').to_owned())
}

/// The text of a new file, as a diff has it. `None`: too big, no text, or a link
/// that leads out of the repo.
fn new_file(root: &Path, path: &str) -> Option<String> {
    let file = root.join(path).canonicalize().ok()?;
    let about = file.metadata().ok()?;
    if !file.starts_with(root) || !about.is_file() || about.len() > BIGGEST {
        return None;
    }
    let text = String::from_utf8(std::fs::read(file).ok()?).ok()?;
    if text.is_empty() || text.contains('\0') {
        return None;
    }
    let mut shown = format!("\n@@ -0,0 +1,{} @@", text.lines().count());
    for line in text.lines() {
        shown += "\n+";
        shown += line;
    }
    Some(shown)
}

#[cfg(test)]
#[path = "tests/git_changes.rs"]
mod tests;

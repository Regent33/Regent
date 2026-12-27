//! Read/write git operations for a workspace: status, diff, commit, push.
//! Stateless free functions (unlike `GitCheckpoint`, which carries snapshot
//! state), each rooted at a caller-supplied directory.
//!
//! Shells out to the `git` CLI rather than linking a git library, matching
//! `checkpoint.rs` — and deliberately so for `push`, which then reuses the
//! user's own credential helper, SSH agent, and git config for free.
//!
//! Failures carry git's OWN stderr verbatim. "no upstream configured" tells
//! the user exactly which command fixes it; paraphrasing would hide that.
//!
//! Given the session's sandbox, status, diff and commit run inside it, so a
//! program a sandboxed command planted runs sandboxed (sandbox critic r2
//! CR3). `push` always runs on the host: it signs in as the owner.

use regent_kernel::RegentError;
use regent_sandbox::Wrap;
use std::path::Path;

/// One changed path in a working tree.
pub struct GitStatusEntry {
    pub path: String,
    /// The raw two-letter porcelain code (e.g. " M", "??", "A ").
    pub status: String,
    /// Whether the index (not just the worktree) carries the change.
    pub staged: bool,
}

/// A working tree's state: whether it is a repo at all, where it points, and
/// what has changed.
#[derive(Default)]
pub struct GitStatus {
    pub is_repo: bool,
    pub branch: Option<String>,
    pub upstream: Option<String>,
    pub ahead: u32,
    pub behind: u32,
    pub entries: Vec<GitStatusEntry>,
}

impl GitStatus {
    /// A tree with nothing to commit — the panel disables Commit on this.
    #[must_use]
    pub fn dirty(&self) -> bool {
        !self.entries.is_empty()
    }
}

fn git_err(message: impl Into<String>) -> RegentError {
    RegentError::Tool {
        tool: "git".into(),
        message: message.into(),
    }
}

/// Run a git subcommand, returning stdout with only TRAILING whitespace
/// removed; a non-zero exit is an error carrying git's stderr (falling back to
/// stdout, which is where some git commands — notably `commit` on a clean tree
/// — put their explanation).
///
/// `trim_end`, never `trim`: `status --porcelain` encodes index/worktree state
/// in columns 0-1, so a modified-unstaged file starts with a SPACE (" M a.txt").
/// Trimming the front eats it and shifts every parsed path by one character.
async fn git(cwd: &Path, args: &[&str], sb: Option<&dyn Wrap>) -> Result<String, RegentError> {
    let output = super::host_git::run(cwd, args, sb).await.map_err(git_err)?;
    if output.code != Some(0) {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        let detail = if stderr.is_empty() {
            String::from_utf8_lossy(&output.stdout).trim().to_owned()
        } else {
            stderr
        };
        return Err(git_err(format!("git {} failed: {detail}", args.join(" "))));
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .trim_end()
        .to_owned())
}

/// Whether `cwd` lies in a repo. Looked up on disk, because git's own no reads
/// the same as "git isn't installed" or a sandbox that could not run it.
fn in_repo(cwd: &Path) -> bool {
    cwd.ancestors().any(|dir| dir.join(".git").exists())
}

/// Parse `git status --porcelain` (v1). Columns 0/1 are index/worktree state,
/// the path starts at column 3.
fn parse_porcelain(out: &str) -> Vec<GitStatusEntry> {
    out.lines()
        .filter(|line| line.len() > 3)
        .map(|line| {
            let code = &line[..2];
            // A rename reads "R  old -> new"; the new path is what the user edits.
            let raw = &line[3..];
            let path = raw.rsplit(" -> ").next().unwrap_or(raw);
            GitStatusEntry {
                path: path.trim_matches('"').to_owned(),
                status: code.to_owned(),
                staged: !matches!(code.as_bytes()[0], b' ' | b'?'),
            }
        })
        .collect()
}

/// The `## ` line of `status --branch`, such as `main...origin/main [ahead 1,
/// behind 2]`: branch, upstream, ahead, behind. No branch on a loose HEAD, and
/// an upstream that is gone is none.
fn parse_head(line: &str) -> (Option<String>, Option<String>, u32, u32) {
    let line = line.strip_prefix("No commits yet on ").unwrap_or(line);
    if line.starts_with("HEAD (") {
        return (None, None, 0, 0);
    }
    let (names, distance) = line.split_once(" [").unwrap_or((line, ""));
    let distance = distance.trim_end_matches(']');
    let (branch, upstream) = match names.split_once("...") {
        Some((branch, upstream)) => (branch, Some(upstream)),
        None => (names, None),
    };
    let count = |word: &str| {
        let mut parts = distance.split(", ");
        parts
            .find_map(|part| part.strip_prefix(word)?.trim().parse().ok())
            .unwrap_or(0)
    };
    let upstream = upstream.filter(|_| distance != "gone").map(str::to_owned);
    (
        Some(branch.to_owned()),
        upstream,
        count("ahead"),
        count("behind"),
    )
}

/// The working tree's state. A non-repo is reported as `is_repo: false` rather
/// than an error — "this folder isn't a repo yet" is a normal thing for the
/// panel to display, not a failure.
///
/// One git run says it all: the panel asks every few seconds, and each run in
/// a sandbox takes a good part of a second.
pub async fn git_status(cwd: &Path, sb: Option<&dyn Wrap>) -> Result<GitStatus, RegentError> {
    let ask = "status --porcelain --branch --ignore-submodules=all";
    let ask: Vec<&str> = ask.split(' ').collect();
    let out = match git(cwd, &ask, sb).await {
        Ok(out) => out,
        Err(_) if !in_repo(cwd) => return Ok(GitStatus::default()),
        Err(why) => return Err(why),
    };
    let (head, rest) = out.split_once('\n').unwrap_or((&out, ""));
    let (branch, upstream, ahead, behind) = parse_head(head.trim_start_matches("## "));
    let entries = parse_porcelain(rest);
    Ok(GitStatus {
        is_repo: true,
        branch,
        upstream,
        ahead,
        behind,
        entries,
    })
}

/// Stage everything but submodules and commit. Returns the new short sha. A
/// clean tree, a missing identity, and a non-repo all surface git's own
/// wording.
///
/// `add -A` asks every submodule whether it is dirty, which runs that repo's
/// own filters (sandbox critic r2 CR3 probe D), and no setting stops it: so
/// submodules are left out, as status leaves them out. The pathspecs and
/// the message reach git in files, never on a sandbox's cmd.exe line.
pub async fn git_commit(
    cwd: &Path,
    message: &str,
    sb: Option<&dyn Wrap>,
) -> Result<String, RegentError> {
    let index = ["ls-files", "--stage", "-z", "--full-name", ":/"];
    let index = git(cwd, &index, sb).await?;
    let mut specs = String::from(":/\0");
    for entry in index.split('\0') {
        if let Some((_, path)) = entry
            .strip_prefix("160000 ")
            .and_then(|e| e.split_once('\t'))
        {
            specs += &format!(":(exclude,literal,top){path}\0");
        }
    }
    let (specs, message) = (scratch(&specs)?, scratch(message)?);
    let from = format!("--pathspec-from-file={}", specs.display());
    git(cwd, &["add", "-A", &from, "--pathspec-file-nul"], sb).await?;
    git(cwd, &["commit", "-F", &message.display().to_string()], sb).await?;
    git(cwd, &["rev-parse", "--short", "HEAD"], sb).await
}

/// `text` in a new file in the system temp folder, deleted on drop. A
/// sandbox can read it there and never write it.
fn scratch(text: &str) -> Result<tempfile::TempPath, RegentError> {
    let fail = |e: std::io::Error| git_err(format!("couldn't write a temp file for git: {e}"));
    let mut file = tempfile::NamedTempFile::new().map_err(fail)?;
    std::io::Write::write_all(&mut file, text.as_bytes()).map_err(fail)?;
    Ok(file.into_temp_path())
}

/// Push the current branch to its configured upstream. No implicit
/// `--set-upstream`: on a branch without one, git's error names the exact
/// command to run, and silently inventing a remote/branch pairing is the kind
/// of guess that pushes work somewhere the user didn't intend.
///
/// Where it would go is read with git itself, and anything but https or ssh
/// is refused before `push` starts (sandbox critic r2 CR3 probe E: a folder
/// as the remote runs that repo's own hooks, unsandboxed).
pub async fn git_push(cwd: &Path) -> Result<String, RegentError> {
    let heads = [
        "for-each-ref",
        "--format=%(HEAD)%(push:remotename)",
        "refs/heads",
    ];
    let heads = git(cwd, &heads, None).await?;
    let remote = (heads.lines().find_map(|l| l.strip_prefix('*')))
        .filter(|r| !r.is_empty())
        .unwrap_or("origin");
    let urls = ["remote", "get-url", "--push", "--all", "--", remote];
    let urls = git(cwd, &urls, None).await?;
    if let Some(url) = urls.lines().find(|u| !super::host_git::pushable(u)) {
        return Err(git_err(format!(
            "Regent pushes only over https or ssh, and `{remote}` pushes to {url}. Push it \
             yourself if that is where it should go."
        )));
    }
    git(cwd, &["push", "--no-recurse-submodules"], None).await
}

/// The working tree's diff against HEAD (staged + unstaged), capped so a huge
/// change can't blow up a review prompt. `None` when git is unavailable or this
/// isn't a repo.
// ponytail: untracked files don't show in `git diff HEAD` — reviews cover
// edits; add `--intent-to-add` plumbing if new-file review ever matters.
pub async fn git_diff(cwd: &Path, sb: Option<&dyn Wrap>) -> Option<String> {
    const DIFF_CAP_CHARS: usize = 60_000;
    let mut diff = git(cwd, super::host_git::DIFF_HEAD, sb).await.ok()?;
    if diff.chars().count() > DIFF_CAP_CHARS {
        diff = diff.chars().take(DIFF_CAP_CHARS).collect();
        diff.push_str("\n[diff truncated for review]");
    }
    Some(diff)
}

#[cfg(test)]
#[path = "git_ops_tests.rs"]
mod tests;

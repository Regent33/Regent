//! Unit tests for `git_ops` — real `git` subprocesses in a temp repo, same
//! shape as `checkpoint.rs`'s tests (and the same self-skip when git is
//! unavailable, so CI without git stays green).

use super::*;
use regent_sandbox::{CommandOutput, SandboxError};
use std::path::Path;
use std::time::Duration;

/// Run a setup git command, reporting whether it succeeded.
fn setup(dir: &Path, args: &[&str]) -> bool {
    std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// A temp git repo with one commit, or `None` when git can't be used here.
fn repo_with_commit(root: &Path) -> bool {
    if !setup(root, &["init", "-q"])
        || !setup(root, &["config", "user.email", "t@t.t"])
        || !setup(root, &["config", "user.name", "t"])
        || !setup(root, &["config", "commit.gpgsign", "false"])
    {
        return false;
    }
    std::fs::write(root.join("a.txt"), "original\n").unwrap();
    setup(root, &["add", "-A"]) && setup(root, &["commit", "-q", "-m", "init"])
}

#[tokio::test]
async fn status_outside_a_repo_reports_not_a_repo_rather_than_erroring() {
    let dir = tempfile::tempdir().unwrap();
    let status = git_status(dir.path(), None).await.unwrap();
    assert!(!status.is_repo, "a plain directory is not a repo");
    assert!(status.entries.is_empty());
    assert!(status.branch.is_none());
}

/// A sandbox in which git can't start.
struct NoGit;

#[async_trait::async_trait]
impl Wrap for NoGit {
    async fn run(&self, _: &str, _: &Path, _: Duration) -> Result<CommandOutput, SandboxError> {
        Ok(CommandOutput {
            code: Some(1),
            stderr: b"'git' is not recognized".to_vec(),
            ..Default::default()
        })
    }
}

#[tokio::test]
async fn git_that_cannot_start_is_said_and_never_taken_for_no_repo() {
    let dir = tempfile::tempdir().unwrap();
    let plain = git_status(dir.path(), Some(&NoGit)).await.unwrap();
    assert!(
        !plain.is_repo,
        "a plain folder is no repo with or without git"
    );
    std::fs::create_dir(dir.path().join(".git")).unwrap();
    let why = git_status(dir.path(), Some(&NoGit))
        .await
        .err()
        .expect("a reason");
    assert!(why.to_string().contains("not recognized"), "{why}");
}

#[tokio::test]
async fn status_on_a_clean_repo_lists_no_entries() {
    let dir = tempfile::tempdir().unwrap();
    if !repo_with_commit(dir.path()) {
        return;
    }
    let status = git_status(dir.path(), None).await.unwrap();
    assert!(status.is_repo);
    assert!(status.entries.is_empty(), "clean tree has no entries");
    assert!(
        status.branch.is_some(),
        "a committed repo reports its branch"
    );
    assert!(status.upstream.is_none(), "no remote configured yet");
}

#[tokio::test]
async fn status_reports_modified_and_untracked_files() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    if !repo_with_commit(root) {
        return;
    }
    std::fs::write(root.join("a.txt"), "edited\n").unwrap();
    std::fs::write(root.join("new.txt"), "fresh\n").unwrap();

    let status = git_status(root, None).await.unwrap();
    let paths: Vec<&str> = status.entries.iter().map(|e| e.path.as_str()).collect();
    assert!(paths.contains(&"a.txt"), "modified file listed: {paths:?}");
    assert!(
        paths.contains(&"new.txt"),
        "untracked file listed: {paths:?}"
    );
}

#[tokio::test]
async fn commit_stages_everything_and_returns_the_new_sha() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    if !repo_with_commit(root) {
        return;
    }
    std::fs::write(root.join("a.txt"), "edited\n").unwrap();
    std::fs::write(root.join("new.txt"), "fresh\n").unwrap();

    let sha = git_commit(root, "test: edit and add", None).await.unwrap();
    assert!(!sha.is_empty(), "a commit reports its sha");
    // Everything was staged, so the tree is clean afterwards.
    let status = git_status(root, None).await.unwrap();
    assert!(status.entries.is_empty(), "commit -A leaves a clean tree");
}

#[tokio::test]
async fn committing_a_clean_tree_fails_with_a_clear_message() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    if !repo_with_commit(root) {
        return;
    }
    let err = git_commit(root, "nothing to do", None).await.unwrap_err();
    let text = err.to_string().to_lowercase();
    assert!(
        text.contains("nothing to commit") || text.contains("no changes"),
        "a no-op commit must say so plainly, got: {text}"
    );
}

#[tokio::test]
async fn committing_outside_a_repo_is_an_error_not_a_panic() {
    let dir = tempfile::tempdir().unwrap();
    assert!(git_commit(dir.path(), "msg", None).await.is_err());
}

#[tokio::test]
async fn push_without_an_upstream_surfaces_gits_own_message() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    if !repo_with_commit(root) {
        return;
    }
    let err = git_push(root).await.unwrap_err();
    // Verbatim git stderr — the fix ("git push -u origin <branch>") is in it,
    // and inventing our own wording would hide that.
    assert!(!err.to_string().is_empty());
}

// A push that delivers needs an https or ssh server (a folder as the remote
// is refused, sandbox critic r2 CR3): `host_git_r2_tests` checks that https
// gets past Regent to git, and that a folder or plain http does not.

#[tokio::test]
async fn status_reports_ahead_count_against_an_upstream() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    if !repo_with_commit(root) {
        return;
    }
    // An https upstream that is never contacted: its tracking ref is made
    // locally, where a fetch would have put it.
    let branch = git_status(root, None).await.unwrap().branch.unwrap();
    let tracking = format!("refs/remotes/origin/{branch}");
    if !setup(
        root,
        &["remote", "add", "origin", "https://example.invalid/r.git"],
    ) || !setup(root, &["update-ref", &tracking, "HEAD"])
        || !setup(
            root,
            &["branch", "--set-upstream-to", &format!("origin/{branch}")],
        )
    {
        return;
    }

    std::fs::write(root.join("a.txt"), "ahead\n").unwrap();
    git_commit(root, "test: ahead by one", None).await.unwrap();

    let status = git_status(root, None).await.unwrap();
    assert!(status.upstream.is_some(), "upstream is reported once set");
    assert_eq!(status.ahead, 1, "one unpushed commit");
    assert_eq!(status.behind, 0);
}

#[test]
fn the_head_line_names_branch_upstream_and_distance() {
    let some = |s: &str| Some(s.to_owned());
    let cases = [
        ("main", (some("main"), None, 0, 0)),
        ("No commits yet on main", (some("main"), None, 0, 0)),
        ("HEAD (no branch)", (None, None, 0, 0)),
        ("a/b...origin/a/b", (some("a/b"), some("origin/a/b"), 0, 0)),
        ("m...o/m [ahead 3]", (some("m"), some("o/m"), 3, 0)),
        ("m...o/m [behind 2]", (some("m"), some("o/m"), 0, 2)),
        (
            "m...o/m [ahead 3, behind 2]",
            (some("m"), some("o/m"), 3, 2),
        ),
        ("m...o/m [gone]", (some("m"), None, 0, 0)),
    ];
    for (line, want) in cases {
        assert_eq!(parse_head(line), want, "{line}");
    }
}

/// Before the first commit and on no branch at all, as git itself says it.
#[tokio::test]
async fn status_names_the_branch_before_a_commit_and_none_on_a_loose_head() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    if !setup(root, &["init", "-q", "-b", "trunk"]) {
        return;
    }
    let status = git_status(root, None).await.unwrap();
    assert_eq!(
        (status.is_repo, status.branch.as_deref()),
        (true, Some("trunk"))
    );

    if !repo_with_commit(root) || !setup(root, &["checkout", "-q", "--detach"]) {
        return;
    }
    let status = git_status(root, None).await.unwrap();
    assert_eq!((status.is_repo, status.branch), (true, None));
}

#[tokio::test]
async fn diff_returns_none_outside_a_repo_and_text_inside() {
    let dir = tempfile::tempdir().unwrap();
    assert!(git_diff(dir.path(), None).await.is_none());

    let repo = dir.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    if !repo_with_commit(&repo) {
        return;
    }
    std::fs::write(repo.join("a.txt"), "changed\n").unwrap();
    let diff = git_diff(&repo, None).await.expect("inside a repo");
    assert!(diff.contains("a.txt"), "diff names the changed file");
}

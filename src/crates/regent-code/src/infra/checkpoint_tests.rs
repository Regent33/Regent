//! Unit tests for `checkpoint` (real `git` in a temp repo; self-skip without git).

use super::*;

/// Runs a setup git command synchronously; returns false if git is missing
/// or the command fails (so the test self-skips in a gitless environment).
pub(super) fn setup(dir: &std::path::Path, args: &[&str]) -> bool {
    std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

#[tokio::test]
async fn restore_rewinds_edits_and_removes_new_files() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    // Self-skip when git isn't available / can't be configured.
    if !setup(root, &["init", "-q"])
        || !setup(root, &["config", "user.email", "t@t.t"])
        || !setup(root, &["config", "user.name", "t"])
        || !setup(root, &["config", "commit.gpgsign", "false"])
    {
        return;
    }
    std::fs::write(root.join("a.txt"), "original").unwrap();
    assert!(setup(root, &["add", "-A"]));
    assert!(setup(root, &["commit", "-q", "-m", "init"]));

    let ckpt = GitCheckpoint::new(root);
    let id = ckpt.snapshot().await.unwrap().expect("inside a git repo");

    // Simulate an execute phase: modify a tracked file + create a new one.
    std::fs::write(root.join("a.txt"), "clobbered").unwrap();
    std::fs::write(root.join("b.txt"), "new file").unwrap();

    ckpt.restore(&id).await.unwrap();

    assert_eq!(
        std::fs::read_to_string(root.join("a.txt")).unwrap(),
        "original"
    );
    assert!(
        !root.join("b.txt").exists(),
        "a newly-created file is removed on revert"
    );
}

/// A file written again with the same words looks changed to git until it
/// reads it, and then `stash create` ends with 1 and says nothing. That is a
/// clean tree, not a failure (9 of 44 coding tasks died here, 2026-12-29).
#[tokio::test]
async fn snapshot_of_a_file_written_again_with_the_same_words_is_head() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    if !setup(root, &["init", "-q"])
        || !setup(root, &["config", "user.email", "t@t.t"])
        || !setup(root, &["config", "user.name", "t"])
        || !setup(root, &["config", "commit.gpgsign", "false"])
    {
        return;
    }
    std::fs::write(root.join("a.txt"), "original").unwrap();
    assert!(setup(root, &["add", "-A"]));
    assert!(setup(root, &["commit", "-q", "-m", "init"]));
    // A different time on the file is what makes git look twice.
    let later = std::time::SystemTime::now() + std::time::Duration::from_secs(5);
    let file = std::fs::File::options()
        .write(true)
        .open(root.join("a.txt"));
    file.unwrap().set_modified(later).unwrap();

    let ckpt = GitCheckpoint::new(root);
    let id = ckpt.snapshot().await.unwrap().expect("inside a git repo");
    std::fs::write(root.join("a.txt"), "clobbered").unwrap();
    ckpt.restore(&id).await.unwrap();
    let text = std::fs::read_to_string(root.join("a.txt")).unwrap();
    assert_eq!(text, "original");
}

/// `git init` and nothing committed yet: there is no state to go back to, and
/// that must not stop the work.
#[tokio::test]
async fn snapshot_before_the_first_commit_degrades_to_none() {
    let dir = tempfile::tempdir().unwrap();
    if !setup(dir.path(), &["init", "-q"]) {
        return;
    }
    std::fs::write(dir.path().join("a.txt"), "new").unwrap();
    let ckpt = GitCheckpoint::new(dir.path());
    assert!(ckpt.snapshot().await.unwrap().is_none());
}

#[tokio::test]
async fn snapshot_outside_git_degrades_to_none() {
    let dir = tempfile::tempdir().unwrap();
    let ckpt = GitCheckpoint::new(dir.path());
    assert!(ckpt.snapshot().await.unwrap().is_none());
}

/// The fingerprint decides whether the harness re-runs the verify gate. A
/// blind spot here is not a missed optimisation — the stale RED stands and
/// `restore` then deletes the file the fix turn just corrected. `git status`
/// prints `?? path` whatever the file holds and `git diff HEAD` ignores
/// untracked paths entirely, so this is exactly the case that got missed.
#[tokio::test]
async fn fingerprint_sees_a_content_edit_to_an_untracked_file() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    if !setup(root, &["init", "-q"])
        || !setup(root, &["config", "user.email", "t@t.t"])
        || !setup(root, &["config", "user.name", "t"])
        || !setup(root, &["config", "commit.gpgsign", "false"])
    {
        return;
    }
    std::fs::write(root.join("a.txt"), "original").unwrap();
    assert!(setup(root, &["add", "-A"]));
    assert!(setup(root, &["commit", "-q", "-m", "init"]));

    let ckpt = GitCheckpoint::new(root);

    // The execute turn creates a new file — never staged, so untracked.
    std::fs::write(root.join("new_mod.rs"), "fn broken( {").unwrap();
    let after_create = ckpt.fingerprint().await.expect("inside a git repo");

    // The fix turn edits that same untracked file. Nothing about its
    // git STATUS changes; only its contents do.
    std::fs::write(root.join("new_mod.rs"), "fn fixed() {}").unwrap();
    let after_fix = ckpt.fingerprint().await.unwrap();

    assert_ne!(
        after_create, after_fix,
        "an edit to an untracked file must move the fingerprint, or the              harness skips the gate and reverts a tree the fix just made green"
    );

    // And an untouched tree must still compare equal, or the optimisation
    // never fires at all.
    assert_eq!(after_fix, ckpt.fingerprint().await.unwrap());
}

/// git C-quotes non-ASCII paths by default, so the untracked list came back
/// as the literal `"caf\303\251.rs"` — a path that resolves to nothing. The
/// fingerprint then hashed its unreadable marker instead of the contents,
/// which is exactly the blind spot it exists to close, narrowed to files
/// with accented or CJK names.
#[tokio::test]
async fn fingerprint_sees_an_edit_to_an_untracked_non_ascii_name() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    if !setup(root, &["init", "-q"])
        || !setup(root, &["config", "user.email", "t@t.t"])
        || !setup(root, &["config", "user.name", "t"])
        || !setup(root, &["config", "commit.gpgsign", "false"])
    {
        return;
    }
    std::fs::write(root.join("a.txt"), "original").unwrap();
    assert!(setup(root, &["add", "-A"]));
    assert!(setup(root, &["commit", "-q", "-m", "init"]));

    let ckpt = GitCheckpoint::new(root);
    std::fs::write(root.join("café.rs"), "fn broken( {").unwrap();
    let before = ckpt.fingerprint().await.expect("inside a git repo");
    std::fs::write(root.join("café.rs"), "fn fixed() {}").unwrap();

    assert_ne!(
        before,
        ckpt.fingerprint().await.unwrap(),
        "a C-quoted path must still resolve, or the gate is blind again"
    );
}

/// git sorts 0x20 first, so a file named " leading.txt" is deterministically
/// the FIRST record — and a `.trim()` over the whole stdout buffer ate that
/// space, leaving a path that resolves to nothing. Same blind spot as the
/// C-quoting one, just moved next door.
#[tokio::test]
async fn fingerprint_sees_an_edit_to_a_path_beginning_with_whitespace() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    if !setup(root, &["init", "-q"])
        || !setup(root, &["config", "user.email", "t@t.t"])
        || !setup(root, &["config", "user.name", "t"])
        || !setup(root, &["config", "commit.gpgsign", "false"])
    {
        return;
    }
    std::fs::write(root.join("a.txt"), "original").unwrap();
    assert!(setup(root, &["add", "-A"]));
    assert!(setup(root, &["commit", "-q", "-m", "init"]));

    let ckpt = GitCheckpoint::new(root);
    std::fs::write(root.join(" leading.txt"), "v1").unwrap();
    let before = ckpt.fingerprint().await.expect("inside a git repo");
    std::fs::write(root.join(" leading.txt"), "v2 entirely different").unwrap();

    assert_ne!(
        before,
        ckpt.fingerprint().await.unwrap(),
        "a leading space must survive, or the gate is blind for that file"
    );
}

/// The id goes to `git checkout` (and, sandboxed, onto a cmd.exe line):
/// only a hex commit id, as `snapshot` returns, is taken.
#[tokio::test]
async fn restore_takes_only_a_commit_id() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    if !setup(root, &["init", "-q"])
        || !setup(root, &["config", "user.email", "t@t.t"])
        || !setup(root, &["config", "user.name", "t"])
        || !setup(root, &["config", "commit.gpgsign", "false"])
    {
        return;
    }
    std::fs::write(root.join("a.txt"), "original").unwrap();
    assert!(setup(root, &["add", "-A"]) && setup(root, &["commit", "-q", "-m", "init"]));
    let ckpt = GitCheckpoint::new(root);
    for id in ["HEAD", "--orphan", "", "ab12 cd"] {
        let err = ckpt.restore(id).await.expect_err(id).to_string();
        assert!(err.contains("not a checkpoint id"), "{id}: {err}");
    }
}

#[tokio::test]
async fn fingerprint_outside_git_is_none_so_the_gate_always_runs() {
    let dir = tempfile::tempdir().unwrap();
    assert!(GitCheckpoint::new(dir.path()).fingerprint().await.is_none());
}

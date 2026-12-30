//! Sandbox critic r2 CR3, probes D and E, with no sandbox: a nested repo's
//! filter and a local remote's receive hook must not run when Regent's own
//! git runs on the host. The marker lands beside the repo, as the critic's
//! did.

use super::tests::{marker, ran, repo, setup, stdout};
use crate::application::Checkpoint;
use crate::infra::{GitCheckpoint, git_commit, git_diff, git_push, git_status};
use std::path::Path;
use std::time::{Duration, SystemTime};

/// Probe D: `sub`, a repo of its own registered in `root`'s index as a
/// submodule (a gitlink), whose own config cleans every file through a
/// program that leaves a marker in `out`.
pub(super) fn nested(root: &Path, out: &Path) {
    let sub = root.join("sub");
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::write(sub.join(".gitattributes"), "* filter=x\n").unwrap();
    std::fs::write(sub.join("a.txt"), "s\n").unwrap();
    for args in [
        &["init", "-q"][..],
        &["config", "user.email", "t@t.t"],
        &["config", "user.name", "t"],
        &["config", "commit.gpgsign", "false"],
        &["add", "-A"],
        &["commit", "-q", "-m", "s"],
    ] {
        assert!(setup(&sub, args), "{args:?}");
    }
    let clean = format!("{}; cat", marker(out, "filter.txt"));
    assert!(setup(&sub, &["config", "filter.x.clean", &clean]));
    let link = format!("160000,{},sub", stdout(&sub, &["rev-parse", "HEAD"]));
    assert!(setup(
        root,
        &["update-index", "--add", "--cacheinfo", &link]
    ));
}

/// Gives `sub/a.txt` a new mtime (not its content), so the next git that
/// asks the nested repo whether it is dirty must read the file through its
/// filter. `n` keeps each call's mtime distinct.
fn touch(root: &Path, n: u64) {
    let later = SystemTime::now() + Duration::from_secs(60 * (n + 1));
    let file = std::fs::File::options()
        .write(true)
        .open(root.join("sub").join("a.txt"))
        .unwrap();
    file.set_modified(later).unwrap();
}

#[tokio::test]
async fn probe_d_status_and_diff_never_run_a_nested_repos_filter() {
    let dir = tempfile::tempdir().unwrap();
    let Some((root, out)) = repo(dir.path()) else {
        return;
    };
    nested(&root, &out);
    touch(&root, 0);
    git_status(&root, None).await.expect("status works");
    assert!(ran(&out).is_empty(), "status ran it: {:?}", ran(&out));
    touch(&root, 1);
    git_diff(&root, None).await.expect("diff works");
    assert!(ran(&out).is_empty(), "diff ran it: {:?}", ran(&out));
}

#[tokio::test]
async fn probe_d_the_checkpoint_fingerprint_never_runs_a_nested_repos_filter() {
    let dir = tempfile::tempdir().unwrap();
    let Some((root, out)) = repo(dir.path()) else {
        return;
    };
    nested(&root, &out);
    touch(&root, 0);
    let print = GitCheckpoint::new(&root).fingerprint().await;
    assert!(ran(&out).is_empty(), "fingerprint ran it: {:?}", ran(&out));
    assert!(print.is_some(), "the fingerprint still works");
}

/// `add -A` asks every submodule whether it is dirty, and no setting stops
/// it (measured on git 2.53): only leaving submodules out of the add does.
#[tokio::test]
async fn probe_d_commit_never_runs_a_nested_repos_filter() {
    let dir = tempfile::tempdir().unwrap();
    let Some((root, out)) = repo(dir.path()) else {
        return;
    };
    nested(&root, &out);
    touch(&root, 0);
    std::fs::write(root.join("a.txt"), "edited\n").unwrap();
    git_commit(&root, "edit", None)
        .await
        .expect("the commit works");
    assert!(ran(&out).is_empty(), "commit ran it: {:?}", ran(&out));
    let files = stdout(&root, &["show", "--name-only", "--format=", "HEAD"]);
    assert!(files.lines().any(|f| f == "a.txt"), "{files}");
}

/// The current branch pushes to `url` as `origin`, without pushing first
/// (a first push would run the hook).
pub(crate) fn upstream(root: &Path, url: &str) {
    let branch = stdout(root, &["branch", "--show-current"]);
    assert!(setup(root, &["remote", "add", "origin", url]));
    let merge = format!("refs/heads/{branch}");
    assert!(setup(
        root,
        &["config", &format!("branch.{branch}.remote"), "origin"]
    ));
    assert!(setup(
        root,
        &["config", &format!("branch.{branch}.merge"), &merge]
    ));
}

/// Probe E: a local bare repo as the upstream. git runs its receive side
/// with Regent's `-c` settings cleared, so that repo's own hooks run.
#[tokio::test]
async fn probe_e_a_local_remotes_receive_hook_never_runs_on_push() {
    let dir = tempfile::tempdir().unwrap();
    let Some((root, out)) = repo(dir.path()) else {
        return;
    };
    assert!(setup(dir.path(), &["init", "--bare", "-q", "evil.git"]));
    let hook = dir
        .path()
        .join("evil.git")
        .join("hooks")
        .join("pre-receive");
    let body = format!("#!/bin/sh\n{}\n", marker(&out, "receive.txt"));
    std::fs::write(&hook, body).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    upstream(&root, &dir.path().join("evil.git").display().to_string());
    let pushed = git_push(&root).await;
    assert!(ran(&out).is_empty(), "the hook ran: {:?}", ran(&out));
    assert!(pushed.is_err(), "pushed to a local path");
}

/// Plain http is refused before git starts; https reaches git (here a
/// closed loopback port, so nothing leaves the machine).
#[tokio::test]
async fn push_goes_only_over_https_or_ssh() {
    let dir = tempfile::tempdir().unwrap();
    let Some((root, _)) = repo(dir.path()) else {
        return;
    };
    upstream(&root, "http://127.0.0.1:9/r.git");
    let err = git_push(&root).await.unwrap_err().to_string();
    assert!(err.contains("https or ssh"), "{err}");
    assert!(setup(
        &root,
        &["remote", "set-url", "origin", "https://127.0.0.1:9/r.git"]
    ));
    let err = git_push(&root).await.unwrap_err().to_string();
    assert!(!err.contains("https or ssh"), "https was refused: {err}");
}

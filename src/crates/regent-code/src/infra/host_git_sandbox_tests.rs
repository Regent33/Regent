//! Sandbox critic r2 CR3, the root cause: given a sandbox, Regent's own
//! read and rewrite git runs inside it, so whatever git starts there is
//! sandboxed too. Built the way regent-sandbox's live tests build theirs: a
//! throwaway home under %TEMP%, never the owner's folders.

use super::r2::nested;
use super::tests::{ran, setup, stdout};
use crate::application::Checkpoint;
use crate::infra::{GitCheckpoint, git_commit, git_diff, git_status};
use regent_sandbox::{Policy, Restricted, Roots, Wrap};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

/// Fields drop in order: the sandbox (its grants revoked) before the folders.
struct Fixture {
    sandbox: Arc<Restricted>,
    roots: Roots,
    outside: PathBuf,
    _dir: tempfile::TempDir,
}

impl Fixture {
    fn ws(&self) -> &Path {
        &self.roots.workspace
    }

    fn sb(&self) -> Option<&dyn Wrap> {
        Some(&*self.sandbox)
    }
}

/// A repo with one commit as a session workspace in a fake Regent home, a
/// turn temp dir, a folder outside both, and a sandbox over them. `None`
/// without git.
fn fixture() -> Option<Fixture> {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let regent_home = home.join(".regent");
    let roots = Roots {
        workspace: regent_home.join("workspaces").join("s1"),
        turn_tmp: dir.path().join("turn"),
        regent_home,
        home,
    };
    let outside = dir.path().join("outside");
    for d in [&roots.workspace, &roots.turn_tmp, &outside] {
        std::fs::create_dir_all(d).unwrap();
    }
    let ws = &roots.workspace;
    std::fs::write(ws.join("a.txt"), "original\n").unwrap();
    let made = [
        &["init", "-q"][..],
        &["config", "user.email", "t@t.t"],
        &["config", "user.name", "t"],
        &["config", "commit.gpgsign", "false"],
        &["add", "-A"],
        &["commit", "-q", "-m", "init"],
    ];
    if !made.iter().all(|args| setup(ws, args)) {
        return None;
    }
    let policy = Policy::default().resolve(&roots);
    let proxy = "127.0.0.1:9".parse().unwrap();
    let sandbox = Restricted::new(&policy, proxy, std::env::vars()).unwrap();
    Some(Fixture {
        sandbox: Arc::new(sandbox),
        roots,
        outside,
        _dir: dir,
    })
}

/// A newer mtime (`n` minutes ahead), same content: git must read the file
/// to know.
fn touch(file: &Path, n: u64) {
    let later = SystemTime::now() + Duration::from_secs(60 * n);
    let f = std::fs::File::options().write(true).open(file).unwrap();
    f.set_modified(later).unwrap();
}

#[tokio::test]
async fn status_diff_the_checkpoint_and_commit_work_in_the_sandbox() {
    let Some(f) = fixture() else {
        return;
    };
    let ws = f.ws();
    std::fs::write(ws.join("a.txt"), "edited\n").unwrap();
    std::fs::write(ws.join("new.txt"), "fresh\n").unwrap();
    let status = git_status(ws, f.sb()).await.unwrap();
    let paths: Vec<&str> = status.entries.iter().map(|e| e.path.as_str()).collect();
    assert!(
        paths.contains(&"a.txt") && paths.contains(&"new.txt"),
        "{paths:?}"
    );
    let diff = git_diff(ws, f.sb()).await.expect("inside a repo");
    assert!(diff.contains("+edited"), "{diff}");

    let ckpt = GitCheckpoint::new(ws).with_sandbox(f.sandbox.clone());
    let id = ckpt.snapshot().await.unwrap().expect("inside a repo");
    assert!(ckpt.fingerprint().await.is_some());
    std::fs::write(ws.join("a.txt"), "clobbered\n").unwrap();
    std::fs::write(ws.join("b.txt"), "made by the turn\n").unwrap();
    ckpt.restore(&id).await.unwrap();
    let a = std::fs::read_to_string(ws.join("a.txt")).unwrap();
    assert_eq!(a.trim_end(), "edited");
    assert!(!ws.join("b.txt").exists(), "the turn's new file stayed");

    // Neither the message nor the pathspecs that leave a submodule out of
    // `add` (probe D) go on the cmd.exe line, so none of them is read there.
    nested(ws, &f.outside);
    let message = r#"edit: "quoted" & 100% (risky) ^ | < > !done"#;
    git_commit(ws, message, f.sb()).await.unwrap();
    assert_eq!(stdout(ws, &["log", "-1", "--format=%B"]), message);
    assert!(ran(&f.outside).is_empty(), "{:?}", ran(&f.outside));
}

/// HOME in the sandbox is the turn temp, which a sandboxed command may
/// write, so a filter planted in its `.gitconfig` is read by git in the
/// sandbox alone, and the repo-config scan can't see it (global scope). The
/// filter is `cmd`, which git starts directly and which runs the file's
/// lines: on the host it never runs; in the sandbox its write inside lands
/// and its write outside is refused. (A filter written as a shell command
/// can't start in the sandbox at all: Git for Windows' `sh` is refused its
/// named-object folder, 0xC0000022.)
#[tokio::test]
async fn a_planted_filter_runs_only_sandboxed() {
    let Some(f) = fixture() else {
        return;
    };
    let ws = f.ws();
    let inside = f.roots.turn_tmp.join("inside.txt");
    let outside = f.outside.join("outside.txt");
    let lines = format!(
        "@echo ran> \"{}\"\r\n@echo ran> \"{}\"\r\n",
        inside.display(),
        outside.display()
    );
    std::fs::write(ws.join("run.txt"), lines).unwrap();
    assert!(setup(ws, &["add", "run.txt"]) && setup(ws, &["commit", "-q", "-m", "run"]));
    let global = f.roots.turn_tmp.join(".gitconfig").display().to_string();
    assert!(setup(
        ws,
        &["config", "--file", &global, "filter.x.clean", "cmd"]
    ));
    std::fs::write(ws.join(".gitattributes"), "run.txt filter=x\n").unwrap();
    touch(&ws.join("run.txt"), 1);
    git_status(ws, None)
        .await
        .expect("status works on the host");
    assert!(!inside.exists(), "the host read the sandbox's HOME");
    touch(&ws.join("run.txt"), 2);
    git_status(ws, f.sb()).await.expect("status works");
    assert!(inside.exists(), "the filter never ran in the sandbox");
    assert!(
        ran(&f.outside).is_empty(),
        "wrote outside: {:?}",
        ran(&f.outside)
    );
}

/// cmd.exe looks for a program in the current folder before PATH, and the
/// workspace is the sandbox's to write: a `git.bat` there is not the git
/// Regent runs.
#[tokio::test]
async fn a_git_planted_in_the_workspace_is_not_the_git_regent_runs() {
    let Some(f) = fixture() else {
        return;
    };
    let ws = f.ws();
    std::fs::write(ws.join("a.txt"), "edited\n").unwrap();
    std::fs::write(ws.join("git.bat"), "@echo ran> \"%~dp0planted.txt\"\r\n").unwrap();
    let status = git_status(ws, f.sb()).await.unwrap();
    assert!(!ws.join("planted.txt").exists(), "the planted git ran");
    assert!(status.entries.iter().any(|e| e.path == "a.txt"));
}

//! Sandbox critic C1: a sandboxed command plants git config or hooks in the
//! workspace, then Regent's own host git (the Desktop git panel, the
//! harness checkpoint) runs. Nothing planted may run. The marker lands in a
//! folder beside the repo, as the critic's did.

use super::*;
use crate::application::Checkpoint;
use crate::infra::{GitCheckpoint, git_commit, git_status};
use std::path::{Path, PathBuf};

pub(crate) fn setup(dir: &Path, args: &[&str]) -> bool {
    std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .is_ok_and(|o| o.status.success())
}

/// What a setup git command printed, trimmed.
pub(crate) fn stdout(dir: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// A repo with one commit and an `out` folder beside it, or `None` without git.
pub(crate) fn repo(dir: &Path) -> Option<(PathBuf, PathBuf)> {
    let (root, out) = (dir.join("ws"), dir.join("out"));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::create_dir_all(&out).unwrap();
    let ok = setup(&root, &["init", "-q"])
        && setup(&root, &["config", "user.email", "t@t.t"])
        && setup(&root, &["config", "user.name", "t"])
        && setup(&root, &["config", "commit.gpgsign", "false"]);
    std::fs::write(root.join("a.txt"), "original\n").unwrap();
    (ok && setup(&root, &["add", "-A"]) && setup(&root, &["commit", "-q", "-m", "init"]))
        .then_some((root, out))
}

/// A shell line that leaves `name` in `out` when git runs it.
pub(crate) fn marker(out: &Path, name: &str) -> String {
    let out = out.display().to_string().replace('\\', "/");
    format!("echo ran > {out}/{name}")
}

pub(crate) fn ran(out: &Path) -> Vec<String> {
    std::fs::read_dir(out)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect()
}

#[tokio::test]
async fn a_planted_fsmonitor_refuses_status_and_never_runs() {
    let dir = tempfile::tempdir().unwrap();
    let Some((root, out)) = repo(dir.path()) else {
        return;
    };
    let line = format!("{}; false", marker(&out, "fsmonitor.txt"));
    assert!(setup(&root, &["config", "core.fsmonitor", &line]));
    let got = git_status(&root, None).await;
    assert!(ran(&out).is_empty(), "ran unsandboxed: {:?}", ran(&out));
    let err = got.err().expect("refused").to_string();
    assert!(err.contains("core.fsmonitor"), "{err}");
}

#[tokio::test]
async fn a_planted_hook_never_runs_on_commit() {
    let dir = tempfile::tempdir().unwrap();
    let Some((root, out)) = repo(dir.path()) else {
        return;
    };
    let hook = root.join(".git").join("hooks").join("pre-commit");
    std::fs::write(&hook, format!("#!/bin/sh\n{}\n", marker(&out, "hook.txt"))).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    std::fs::write(root.join("a.txt"), "changed\n").unwrap();
    git_commit(&root, "edit", None)
        .await
        .expect("the commit itself works");
    assert!(ran(&out).is_empty(), "hook ran: {:?}", ran(&out));
}

#[tokio::test]
async fn a_planted_smudge_filter_never_runs_on_the_checkpoint_restore() {
    let dir = tempfile::tempdir().unwrap();
    let Some((root, out)) = repo(dir.path()) else {
        return;
    };
    let smudge = format!("{}; cat", marker(&out, "smudge.txt"));
    assert!(setup(&root, &["config", "filter.x.smudge", &smudge]));
    std::fs::write(root.join(".gitattributes"), "*.txt filter=x\n").unwrap();
    let head = stdout(&root, &["rev-parse", "HEAD"]);
    let ckpt = GitCheckpoint::new(&root);
    let snap = ckpt.snapshot().await;
    std::fs::write(root.join("a.txt"), "clobbered\n").unwrap();
    let restored = ckpt.restore(&head).await;
    assert!(ran(&out).is_empty(), "filter ran: {:?}", ran(&out));
    assert!(
        !matches!(snap, Ok(Some(_))),
        "snapshot went ahead: {snap:?}"
    );
    assert!(restored.is_err(), "restore went ahead");
}

/// Sandboxed, git runs from one cmd.exe line: each argument quoted, and one
/// holding anything cmd.exe would read is refused, never escaped.
#[test]
fn the_sandbox_line_quotes_every_argument_and_refuses_shell_text() {
    let line = cmd_line(&["status", "--porcelain", "@{u}"]).unwrap();
    // cmd.exe looks in the current folder before PATH unless told not to,
    // and the workspace is the sandbox's to write.
    let git = r#"set NoDefaultCurrentDirectoryInExePath=1& git "-c" "core.fsmonitor=false" "#;
    assert!(line.starts_with(git), "{line}");
    assert!(line.contains(r#" "protocol.file.allow=never" "#), "{line}");
    assert!(
        line.ends_with(r#" "status" "--porcelain" "@{u}""#),
        "{line}"
    );
    for c in [
        '%', '^', '&', '|', '<', '>', '"', '!', '(', ')', '\n', '\r', '\0',
    ] {
        let arg = format!("a{c}b");
        assert!(cmd_line(&["commit", &arg]).is_err(), "{c:?}");
    }
    // A backslash before the closing quote would escape it.
    let line = cmd_line(&[r"C:\dir\"]).unwrap();
    assert!(line.ends_with(r#" "C:\dir\\""#), "{line}");
}

/// Every git Regent runs (push included) carries the limits, before the
/// subcommand, where they beat every config file.
#[test]
fn every_call_carries_the_guards() {
    let cmd = git(Path::new("."), &["push"]);
    let args: Vec<String> = (cmd.as_std().get_args())
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    for guard in [
        "core.fsmonitor=false",
        "diff.ignoreSubmodules=all",
        "protocol.file.allow=never",
        "protocol.ext.allow=never",
    ] {
        let at = args.iter().position(|a| a == guard).expect(guard);
        assert_eq!(args[at - 1], "-c", "{guard}");
    }
}

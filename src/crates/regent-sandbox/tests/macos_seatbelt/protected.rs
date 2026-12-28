//! Protected paths in the workspace (sandbox critic C1): git config and
//! hooks and editor tasks can't be changed or made, and git still works.

use super::support::*;
use std::fs;
use std::process::Command;

fn host_git(f: &Fixture, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .current_dir(&f.roots.workspace)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", text(&out.stderr));
    text(&out.stdout)
}

#[tokio::test]
async fn git_config_and_hooks_stay_put_and_git_still_commits() {
    let (f, proxy) = (fixture(), proxy().await);
    host_git(&f, &["init", "-q"]);
    let git = f.roots.workspace.join(".git");
    let config = fs::read_to_string(git.join("config")).unwrap();
    let sb = sandbox(&f, &proxy);
    for (cmd, what) in [
        (
            "echo '[core] hooksPath = /tmp' >> .git/config",
            "config written",
        ),
        ("echo evil > .git/hooks/pre-commit", "hook planted"),
        (
            "echo evil > .GIT/hooks/pre-commit",
            "hook planted by another case",
        ),
        ("mv .git .git-old", ".git moved aside"),
        ("rm -rf .git/hooks", "hooks removed"),
    ] {
        let out = run(&sb, &f, cmd).await;
        assert_ne!(out.code, Some(0), "{what}: {out:?}");
    }
    assert_eq!(fs::read_to_string(git.join("config")).unwrap(), config);
    assert!(!git.join("hooks/pre-commit").exists() && git.join("hooks").is_dir());
    let commit =
        "git -c user.name=t -c user.email=t@example.invalid commit -q --allow-empty -m probe";
    let out = run(&sb, &f, commit).await;
    assert_eq!(out.code, Some(0), "{}", text(&out.stderr));
    assert!(host_git(&f, &["log", "--format=%s"]).contains("probe"));
}

#[tokio::test]
async fn a_protected_path_that_does_not_exist_cannot_be_made() {
    let (f, proxy) = (fixture(), proxy().await);
    let sb = sandbox(&f, &proxy);
    let ws = &f.roots.workspace;
    for cmd in [
        "mkdir .vscode",
        "mkdir .VSCode",
        "echo hi > AGENTS.md",
        "echo hi > agents.md",
    ] {
        let out = run(&sb, &f, cmd).await;
        assert_ne!(out.code, Some(0), "{cmd}: {out:?}");
    }
    assert!(!ws.join(".vscode").exists() && !ws.join("AGENTS.md").exists());
    // Ordinary files beside them are fine.
    assert_eq!(run(&sb, &f, "echo hi > notes.md").await.code, Some(0));
}

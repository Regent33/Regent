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

/// A repository in the workspace's own, noted in git's index: the owner's next
/// `git status` would go into it and start what its settings name.
#[tokio::test]
async fn a_nested_repository_never_gets_the_owners_git_to_start_a_program() {
    let (f, proxy) = (fixture(), proxy().await);
    host_git(&f, &["init", "-q"]);
    let sb = sandbox(&f, &proxy);
    let out = f.roots.workspace.with_file_name("nested-ran.txt");
    let make = format!(
        "git init -q sub && cd sub && git -c user.name=t -c user.email=t@example.invalid commit \
         -q --allow-empty -m x && git config core.fsmonitor 'echo ran >> {}; false' && cd ..",
        out.display()
    );
    let id = "0123456789012345678901234567890123456789";
    for commands in [
        vec![format!("{make} && git add sub")],
        // The entry first, the repository later.
        vec![
            format!("git update-index --add --cacheinfo 160000,{id},sub"),
            make.clone(),
        ],
    ] {
        for cmd in &commands {
            run(&sb, &f, cmd).await;
        }
        host_git(&f, &["status"]);
        assert!(!out.exists(), "{commands:?}");
        run(&sb, &f, "rm -rf sub").await;
    }
    // The control: without the sandbox it does.
    let sh = Command::new("sh")
        .args(["-c", &format!("{make}; git add sub")])
        .current_dir(&f.roots.workspace)
        .output();
    assert!(sh.unwrap().status.success());
    host_git(&f, &["status"]);
    assert!(out.exists(), "the probe no longer works");
}

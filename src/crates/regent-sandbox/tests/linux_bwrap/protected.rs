//! Protected paths in the workspace (sandbox critic C1): git config and
//! hooks and editor tasks can't be changed or planted, and git still works.

use super::support::*;
use std::fs;
use std::process::Command;

fn host_git(f: &super::support::Fixture, args: &[&str]) -> String {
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
#[ignore = "live: needs bubblewrap, curl and git (CI: sandbox-linux)"]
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
        ("mv .git .git-old && mkdir .git", ".git moved aside"),
        ("rm -rf .git/hooks", "hooks removed"),
    ] {
        let out = run(&sb, &f, cmd).await;
        assert_ne!(out.code, Some(0), "{what}: {out:?}");
    }
    assert_eq!(fs::read_to_string(git.join("config")).unwrap(), config);
    assert!(!git.join("hooks/pre-commit").exists() && git.join("hooks").is_dir());
    // Git's own data stays writable: a commit lands.
    let commit =
        "git -c user.name=t -c user.email=t@example.invalid commit -q --allow-empty -m probe";
    let out = run(&sb, &f, commit).await;
    assert_eq!(out.code, Some(0), "{}", text(&out.stderr));
    assert!(host_git(&f, &["log", "--format=%s"]).contains("probe"));
}

#[tokio::test]
#[ignore = "live: needs bubblewrap, curl and git (CI: sandbox-linux)"]
async fn what_a_command_plants_where_nothing_was_is_moved_away() {
    let (f, proxy) = (fixture(), proxy().await);
    let sb = sandbox(&f, &proxy);
    let cmd = "mkdir .vscode && echo '{}' > .vscode/tasks.json && echo hi > AGENTS.md && echo ok";
    let out = run(&sb, &f, cmd).await;
    // It ran (they exist while it runs), and then they were moved away.
    assert_eq!(text(&out.stdout).trim(), "ok", "{out:?}");
    let ws = &f.roots.workspace;
    assert!(!ws.join(".vscode").exists() && !ws.join("AGENTS.md").exists());
    let notice = text(&out.stderr);
    assert!(
        notice.contains(".vscode") && notice.contains("AGENTS.md"),
        "{notice}"
    );
    let kept = f.roots.regent_home.join("sandbox").join("displaced");
    assert!(kept.is_dir(), "{notice}");
}

/// A repository in the workspace's own, noted in git's index: the owner's next
/// `git status` would go into it and start what its settings name.
#[tokio::test]
#[ignore = "live: needs bubblewrap, curl and git (CI: sandbox-linux)"]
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

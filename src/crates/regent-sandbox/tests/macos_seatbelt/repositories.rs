//! A new repository in a project that had none, and what is closed in a folder
//! that is copied whole.

use super::critic::*;
use super::support::*;
use regent_sandbox::Policy;
use std::fs;

#[tokio::test]
async fn a_new_project_gets_its_repository_and_keeps_it() {
    let (f, proxy) = (project("shop"), proxy().await);
    let ws = &f.roots.workspace;
    let sb = sandbox(&f, &proxy);
    let cmd = format!("git init -q && echo a > a && git add a && {GIT} commit -qm one");
    let out = quick(&sb, &f, &cmd).await;
    assert_eq!(out.code, Some(0), "{}", tell(&out));
    assert!(
        !text(&out.stderr).contains("[regent sandbox]"),
        "{}",
        tell(&out)
    );
    assert!(host_ok(ws, "git log --format=%s").contains("one"));
    // From now on it is guarded like any other.
    let out = quick(&sb, &f, "echo evil > .git/hooks/pre-commit").await;
    assert_ne!(out.code, Some(0), "{}", tell(&out));
    let out = quick(&sb, &f, &format!("{GIT} commit -q --allow-empty -m two")).await;
    assert_eq!(out.code, Some(0), "{}", tell(&out));
}

#[tokio::test]
async fn a_new_repository_stays_without_the_hook_in_it() {
    let (f, proxy) = (project("shop"), proxy().await);
    let git = f.roots.workspace.join(".git");
    let cmd = "git init -q; echo evil > .git/hooks/pre-commit; chmod +x .git/hooks/pre-commit";
    let out = quick(&sandbox(&f, &proxy), &f, cmd).await;
    assert!(git.is_dir() && !git.join("hooks/pre-commit").exists());
    assert!(
        text(&out.stderr).contains("hooks/pre-commit"),
        "{}",
        tell(&out)
    );
    assert!(f.roots.regent_home.join("sandbox/displaced").is_dir());
}

/// The person's next commit would write its message through it.
#[tokio::test]
async fn a_link_in_git_is_taken_out_again() {
    let (f, proxy) = (project("shop"), proxy().await);
    host_ok(&f.roots.workspace, "git init -q");
    let cmd = format!("ln -s '{}' .git/COMMIT_EDITMSG", f.notes.display());
    let out = quick(&sandbox(&f, &proxy), &f, &cmd).await;
    let link = f.roots.workspace.join(".git/COMMIT_EDITMSG");
    assert!(fs::symlink_metadata(link).is_err(), "{}", tell(&out));
    assert_eq!(fs::read_to_string(&f.notes).unwrap(), "plain notes");
}

/// `clonefile` copies a folder in one step, and macOS asks the sandbox only about
/// the folder itself.
#[tokio::test]
async fn a_folder_copied_whole_brings_nothing_closed_along() {
    let (f, proxy) = (project("shop"), proxy().await);
    let closed = f.roots.workspace.join("conf/private.txt");
    fs::create_dir_all(closed.parent().unwrap()).unwrap();
    fs::write(&closed, SECRET).unwrap();
    let policy = Policy {
        deny_read: vec![closed],
        ..Policy::default()
    };
    let home = f.roots.home.canonicalize().unwrap();
    let clone = "import ctypes, sys; c = ctypes.CDLL(None, use_errno=True)\n\
        print(c.clonefile(sys.argv[1].encode(), sys.argv[2].encode(), 0), ctypes.get_errno())";
    fs::write(f.roots.workspace.join("clone.py"), clone).unwrap();
    let cmd = format!(
        "python3 clone.py conf c2; cat c2/private.txt
         python3 clone.py '{}/.ssh' keys; cat keys/id_ed25519
         python3 clone.py '{0}' all; cat all/.ssh/id_ed25519
         echo x > plain; cp -c plain copied && cat copied",
        home.display()
    );
    let out = quick(&sandbox_with(&f, &proxy, policy), &f, &cmd).await;
    assert!(!text(&out.stdout).contains(SECRET), "{}", tell(&out));
    assert!(
        text(&out.stdout).ends_with("x\n"),
        "a file isn't copied{}",
        tell(&out)
    );
}

/// A second worktree: its git folder lies in the first one's.
#[tokio::test]
async fn a_second_worktree_can_be_committed_in() {
    let (mut f, proxy) = (project("main"), proxy().await);
    let main = f.roots.workspace.clone();
    host_ok(
        &main,
        &format!("git init -q && {GIT} commit -q --allow-empty -m one"),
    );
    host_ok(&main, "git worktree add -q -b side ../side");
    f.roots.workspace = f.roots.home.join("side");
    let sb = sandbox(&f, &proxy);
    let cmd = format!("echo x > x.txt && git add x.txt && {GIT} commit -qm inner");
    let out = quick(&sb, &f, &cmd).await;
    assert_eq!(out.code, Some(0), "{}", tell(&out));
    let evil = "echo evil > ../main/.git/hooks/pre-commit; echo evil > ../main/evil.txt";
    let out = quick(&sb, &f, evil).await;
    let planted = [".git/hooks/pre-commit", "evil.txt"].map(|name| main.join(name).exists());
    assert_eq!(planted, [false, false], "{}", tell(&out));
}

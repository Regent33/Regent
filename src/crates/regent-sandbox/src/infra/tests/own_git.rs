use super::*;
use std::process::Command;

fn repository(dir: &Path) -> Option<PathBuf> {
    let made = Command::new("git")
        .args(["init", "-q"])
        .current_dir(dir)
        .status();
    made.is_ok_and(|ended| ended.success())
        .then(|| dir.join(".git"))
}

#[cfg(unix)]
fn link(at: &Path, to: &Path) -> bool {
    std::os::unix::fs::symlink(to, at).is_ok()
}

/// A junction: that takes no right.
#[cfg(windows)]
fn link(at: &Path, to: &Path) -> bool {
    let (at, to) = (at.display().to_string(), to.display().to_string());
    let made = Command::new("cmd")
        .args(["/C", "mklink", "/J", &at, &to])
        .output();
    made.is_ok_and(|ended| ended.status.success())
}

#[test]
fn a_new_repository_is_harmless_until_something_in_it_can_run() {
    let dir = tempfile::tempdir().unwrap();
    let Some(git) = repository(dir.path()) else {
        return;
    };
    assert_eq!(harmless_repository(&git), Ok(()));
    for (name, text) in [
        ("hooks/pre-commit", "evil"),
        ("info/attributes", "* filter=x"),
        ("commondir", ".."),
        ("config.worktree", ""),
        ("config", "[core]\n\tfsmonitor = evil\n"),
    ] {
        let at = git.join(name);
        let before = fs::read(&at).ok();
        fs::write(&at, text).unwrap();
        assert!(harmless_repository(&git).is_err(), "{name}");
        match before {
            Some(before) => fs::write(&at, before).unwrap(),
            None => fs::remove_file(&at).unwrap(),
        }
    }
    assert_eq!(harmless_repository(&git), Ok(()));
}

/// `git clone … && npm install` sets hooks, and the repository has to stay.
#[test]
fn a_new_repository_stays_without_what_it_would_start() {
    let dir = tempfile::tempdir().unwrap();
    let Some(git) = repository(dir.path()) else {
        return;
    };
    let aside = dir.path().join("aside");
    // The owner's git at work.
    fs::write(git.join("index.lock"), "").unwrap();
    assert_eq!(tame(&git, &aside), Ok(Vec::new()));
    assert!(!aside.exists() && git.join("index.lock").exists());
    let set = |args: &[&str]| {
        let mut run = Command::new("git");
        assert!(
            run.args(args)
                .current_dir(dir.path())
                .status()
                .unwrap()
                .success()
        );
    };
    set(&["config", "core.hooksPath", ".husky/_"]);
    set(&["config", "user.name", "me"]);
    fs::write(git.join("hooks").join("pre-commit"), "evil").unwrap();
    fs::write(git.join("commondir"), "..").unwrap();
    let gone = tame(&git, &aside).unwrap().join(" ");
    for name in ["commondir", "hooks/pre-commit", "core.hookspath"] {
        assert!(gone.contains(name), "{name}: {gone}");
    }
    assert_eq!(harmless_repository(&git), Ok(()));
    assert!(
        fs::read_to_string(git.join("config"))
            .unwrap()
            .contains("me")
    );
    assert!(aside.join("hooks-pre-commit").is_file() && aside.join("config").is_file());
}

/// The owner's next commit would write there.
#[test]
fn links_in_git_go_and_what_they_lead_to_stays() {
    let dir = tempfile::tempdir().unwrap();
    let Some(git) = repository(dir.path()) else {
        return;
    };
    let other = dir.path().join("other");
    fs::create_dir(&other).unwrap();
    fs::write(other.join("theirs"), "theirs").unwrap();
    assert!(link(&git.join("logs"), &other));
    assert!(link(&git.join("refs").join("heads").join("x"), &other));
    assert!(harmless_repository(&git).is_err());
    let theirs = vec![git.join("logs")];
    let said = without_links(&git, &theirs);
    assert!(said.contains("heads") && !said.contains("logs"), "{said}");
    without_links(&git, &[]);
    assert!(!git.join("logs").exists() && other.join("theirs").is_file());
    assert_eq!(without_links(&git, &[]), "");
}

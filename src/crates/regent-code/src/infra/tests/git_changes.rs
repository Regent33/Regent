use super::super::git_status;
use super::*;
use std::fs;

fn run(dir: &Path, args: &[&str]) -> bool {
    let git = std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .output();
    git.is_ok_and(|out| out.status.success())
}

/// "31 changes" and 23 to look at: the new files were missing, and the list
/// ended after 60,000 letters (owner, 2026-12-30).
#[tokio::test]
async fn whatever_counts_as_a_change_can_be_read() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    if !run(root, &["init", "-q"]) {
        return eprintln!("skipped: no git");
    }
    for (key, value) in [
        ("user.email", "t@t.t"),
        ("user.name", "t"),
        ("commit.gpgsign", "false"),
    ] {
        assert!(run(root, &["config", key, value]));
    }
    fs::create_dir_all(root.join("app/new")).unwrap();
    fs::write(root.join("app/a.txt"), "one\n").unwrap();
    assert!(run(root, &["add", "-A"]) && run(root, &["commit", "-q", "-m", "first"]));

    fs::write(root.join("app/a.txt"), "two\n".repeat(20_000)).unwrap();
    fs::write(root.join("app/new/b c.txt"), "hello\nthere\n").unwrap();
    fs::write(root.join("app/new/é.txt"), "accent\n").unwrap();
    fs::write(root.join("picture.png"), [137, 80, 0, 1]).unwrap();
    fs::write(root.join("empty"), "").unwrap();

    let status = git_status(&root.join("app"), None).await.unwrap();
    assert_eq!(status.prefix, "app/");
    let diff = git_changes(&root.join("app"), None).await.unwrap();
    assert_eq!(status.entries.len(), 5);
    for entry in &status.entries {
        let head = format!("diff --git a/{0} b/{0}", entry.path);
        assert!(diff.contains(&head), "{} is missing", entry.path);
    }
    assert!(diff.contains("\n@@ -0,0 +1,2 @@\n+hello\n+there"));
    assert_eq!(diff.matches("\n+two").count(), 20_000, "nothing is cut off");
    assert!(!diff.contains('\0'));
    let plain = tempfile::tempdir().unwrap();
    assert_eq!(git_changes(plain.path(), None).await, None);
}

#[cfg(unix)]
#[test]
fn a_link_out_of_the_repo_shows_nothing() {
    let (repo, other) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    fs::write(other.path().join("private"), "x\n").unwrap();
    std::os::unix::fs::symlink(other.path().join("private"), repo.path().join("link")).unwrap();
    assert_eq!(new_file(&repo.path().canonicalize().unwrap(), "link"), None);
}

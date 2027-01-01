//! What a red run made is kept before it is taken back (real `git`).

use super::super::tests::setup;
use super::*;
use crate::application::Checkpoint;
use std::path::Path;

/// A project with one commit, and its checkpoint. `None` without git.
fn project(root: &Path) -> Option<GitCheckpoint> {
    for (name, text) in [("a.txt", "one"), ("gone.txt", "two"), ("old.txt", "three")] {
        std::fs::write(root.join(name), text).unwrap();
    }
    let ready = setup(root, &["init", "-q"])
        && setup(root, &["config", "user.email", "t@t.t"])
        && setup(root, &["config", "user.name", "t"])
        && setup(root, &["config", "commit.gpgsign", "false"])
        && setup(root, &["config", "core.autocrlf", "false"])
        && setup(root, &["add", "-A"])
        && setup(root, &["commit", "-q", "-m", "init"]);
    ready.then(|| GitCheckpoint::new(root))
}

fn read(path: impl AsRef<Path>) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

/// Two repairs didn't make the tests green, and hours of work were deleted
/// (found 2027-01-01).
#[tokio::test]
async fn all_a_run_made_can_be_had_back() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let Some(ckpt) = project(root) else { return };
    std::fs::write(root.join("mine.txt"), "the owner's").unwrap();
    let id = ckpt
        .snapshot()
        .await
        .unwrap()
        .expect("a commit to go back to");

    std::fs::write(root.join("a.txt"), "one and more").unwrap();
    std::fs::remove_file(root.join("gone.txt")).unwrap();
    assert!(setup(root, &["mv", "old.txt", "new.txt"]));
    std::fs::create_dir(root.join("sub")).unwrap();
    std::fs::write(root.join("sub/café [1].txt"), "odd").unwrap();
    std::fs::write(root.join("staged.txt"), "staged").unwrap();
    assert!(setup(root, &["add", "staged.txt"]));

    let kept = ckpt.restore(&id).await.unwrap().expect("there was work");
    assert_eq!(read(root.join("a.txt")).as_deref(), Some("one"));
    assert_eq!(read(root.join("gone.txt")).as_deref(), Some("two"));
    assert_eq!(read(root.join("old.txt")).as_deref(), Some("three"));
    assert_eq!(read(root.join("mine.txt")).as_deref(), Some("the owner's"));
    for made in ["new.txt", "staged.txt", "sub/café [1].txt"] {
        assert!(!root.join(made).exists(), "{made} is still there");
    }

    // The very words of the report.
    assert!(setup(root, &["checkout", &kept, "--", "."]), "{kept}");
    assert_eq!(read(root.join("a.txt")).as_deref(), Some("one and more"));
    assert_eq!(read(root.join("new.txt")).as_deref(), Some("three"));
    assert_eq!(read(root.join("staged.txt")).as_deref(), Some("staged"));
    assert_eq!(read(root.join("sub/café [1].txt")).as_deref(), Some("odd"));
    let branches = ckpt.git(&["branch", "--list", "*kept*"]).await.unwrap();
    assert_eq!(
        branches, "",
        "it must not go along with a push of all branches"
    );
}

#[tokio::test]
async fn a_run_that_changed_nothing_leaves_no_copy() {
    let dir = tempfile::tempdir().unwrap();
    let Some(ckpt) = project(dir.path()) else {
        return;
    };
    std::fs::write(dir.path().join("mine.txt"), "the owner's").unwrap();
    std::fs::write(dir.path().join("a.txt"), "the owner's edit").unwrap();
    let id = ckpt.snapshot().await.unwrap().unwrap();
    assert_eq!(ckpt.restore(&id).await.unwrap(), None);
    let edit = read(dir.path().join("a.txt"));
    assert_eq!(edit.as_deref(), Some("the owner's edit"));
}

/// What can't be kept isn't taken away, and the report says so.
#[tokio::test]
async fn without_a_copy_nothing_is_taken_back() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let Some(ckpt) = project(root) else { return };
    let id = ckpt.snapshot().await.unwrap().unwrap();
    std::fs::write(root.join("a.txt"), "one and more").unwrap();
    std::fs::write(root.join("new.txt"), "new").unwrap();
    // Another git at work in the same project.
    std::fs::write(root.join(".git/index.lock"), "").unwrap();

    let mut report = String::from("Done.");
    assert!(!ckpt.take_back(&id, &mut report).await);
    assert!(report.contains("weren't taken back"), "{report}");
    assert_eq!(read(root.join("a.txt")).as_deref(), Some("one and more"));
    assert_eq!(read(root.join("new.txt")).as_deref(), Some("new"));
}

//! Undo for a background job: write, undo, compare gives back the original
//! tree, in a plain folder and in a git repo.

use super::JobFiles;
use std::fs;
use std::path::Path;

fn tree(root: &Path) -> Vec<(String, String)> {
    let mut out: Vec<_> = fs::read_dir(root)
        .unwrap()
        .flatten()
        .filter(|e| e.path().is_file())
        .map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            (name, fs::read_to_string(e.path()).unwrap())
        })
        .collect();
    out.sort();
    out
}

/// What the job does: edits one file, creates another, through the hook's
/// capture-before-first-write.
fn run_job(files: &JobFiles, root: &Path) {
    let edited = root.join("a.txt");
    let created = root.join("b.txt");
    files.capture(&edited).unwrap();
    fs::write(&edited, "two").unwrap();
    files.capture(&created).unwrap();
    fs::write(&created, "new").unwrap();
    // A second write to the same file keeps the FIRST pre-image.
    files.capture(&edited).unwrap();
    fs::write(&edited, "three").unwrap();
}

fn write_undo_compare(root: &Path, jobs: &Path) {
    fs::write(root.join("a.txt"), "one").unwrap();
    fs::write(root.join("keep.txt"), "untouched").unwrap();
    let before = tree(root);
    let files = JobFiles::new(jobs, "job-1");
    run_job(&files, root);

    let changes = files.diff();
    let kinds: Vec<_> = changes
        .iter()
        .map(|c| (c.path.ends_with("a.txt"), c.change))
        .collect();
    assert!(kinds.contains(&(true, "modified")), "{changes:?}");
    assert!(kinds.contains(&(false, "created")), "{changes:?}");

    let report = files.undo().unwrap();
    assert_eq!(report.len(), 2, "{report:?}");
    assert_eq!(tree(root), before, "undo gives back the original tree");
    let again = files.undo().unwrap_err();
    assert!(again.contains("already undone"), "{again}");
}

#[test]
fn write_undo_compare_in_a_plain_folder() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("project");
    fs::create_dir_all(&root).unwrap();
    write_undo_compare(&root, &dir.path().join("jobs"));
}

#[tokio::test]
async fn write_undo_compare_in_a_git_repo() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    fs::create_dir_all(&root).unwrap();
    let git = |args: &[&str]| {
        let ok = std::process::Command::new("git")
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .current_dir(&root)
            .output()
            .is_ok_and(|o| o.status.success());
        assert!(ok, "git {args:?}");
    };
    git(&["init", "-q"]);
    fs::write(root.join("a.txt"), "one").unwrap();
    git(&["add", "."]);
    git(&["commit", "-qm", "init"]);

    let jobs = dir.path().join("jobs");
    let files = JobFiles::new(&jobs, "job-1");
    let base = files.record_git_base(&root, None).await;
    assert!(base.is_some(), "a repo gets a git checkpoint");
    assert_eq!(files.git_base(), base);
    write_undo_compare(&root, &jobs);
}

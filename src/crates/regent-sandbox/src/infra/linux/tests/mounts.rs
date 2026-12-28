//! What the disk says each command's mounts are, tested on every OS.

use super::*;
use std::fs;
use std::slice;
use tempfile::TempDir;

struct Disk {
    dir: TempDir,
}

impl Disk {
    fn new() -> Self {
        Self {
            dir: tempfile::tempdir().unwrap(),
        }
    }

    fn at(&self, rel: &str) -> PathBuf {
        self.dir.path().join(rel)
    }

    fn file(&self, rel: &str) -> PathBuf {
        let p = self.at(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, "x").unwrap();
        p
    }

    fn folder(&self, rel: &str) -> PathBuf {
        let p = self.at(rel);
        fs::create_dir_all(&p).unwrap();
        p
    }
}

#[test]
fn denied_paths_are_hidden_by_kind_and_missing_ones_skipped() {
    let d = Disk::new();
    let ssh = d.folder("home/.ssh");
    let netrc = d.file("home/.netrc");
    let ws = d.folder("ws");
    let (mounts, _) = plan(
        slice::from_ref(&ws),
        &[ssh.clone(), netrc.clone(), d.at("home/.aws")],
        &[],
    );
    assert_eq!(
        mounts,
        [
            Mount::Writable(ws),
            Mount::HideDir(ssh),
            Mount::HideFile(netrc)
        ]
    );
}

#[test]
fn a_writable_root_that_does_not_exist_is_not_bound() {
    let d = Disk::new();
    let (mounts, _) = plan(&[d.at("gone")], &[], &[]);
    assert!(mounts.is_empty(), "{mounts:?}");
}

#[test]
fn protected_paths_are_read_only_and_git_keeps_its_data_writable() {
    let d = Disk::new();
    let ws = d.folder("ws");
    let vscode = d.folder("ws/.vscode");
    for rel in [
        "config",
        "hooks/pre-commit",
        "objects/ab/cd",
        "refs/heads/main",
        "HEAD",
        "index",
    ] {
        d.file(&format!("ws/.git/{rel}"));
    }
    let protected = [ws.join(".git"), vscode.clone(), ws.join("AGENTS.md")];
    let (mounts, _) = plan(slice::from_ref(&ws), &[], &protected);
    let git = ws.join(".git");
    // `.git` itself is a mount point, so it can't be moved aside either.
    let mut want = vec![
        Mount::Writable(ws),
        Mount::Writable(git.clone()),
        Mount::ReadOnly(git.join("config")),
        Mount::ReadOnly(git.join("hooks")),
        Mount::ReadOnly(vscode),
    ];
    let mut got = mounts.clone();
    want.sort_by_key(|m| format!("{m:?}"));
    got.sort_by_key(|m| format!("{m:?}"));
    assert_eq!(
        got, want,
        "data (objects, refs, HEAD, index) stays writable"
    );
}

#[test]
fn a_git_file_is_read_only_whole() {
    let d = Disk::new();
    let ws = d.folder("ws");
    let git = d.file("ws/.git");
    let (mounts, _) = plan(slice::from_ref(&ws), &[], slice::from_ref(&git));
    assert_eq!(mounts, [Mount::Writable(ws), Mount::ReadOnly(git)]);
}

#[test]
fn what_a_command_plants_where_nothing_was_is_moved_away_and_named() {
    let d = Disk::new();
    let home = d.folder("regent");
    let ws = d.folder("ws");
    d.file("ws/.git/HEAD");
    let protected = [ws.join(".git"), ws.join(".vscode"), ws.join("AGENTS.md")];
    let (_, watch) = plan(slice::from_ref(&ws), &[], &protected);
    // The command plants a task, a hook folder and instructions, and does
    // ordinary git work.
    d.file("ws/.vscode/tasks.json");
    d.file("ws/.git/hooks/pre-commit");
    d.file("ws/AGENTS.md");
    d.file("ws/.git/objects/ab/cd");
    d.file("ws/.git/ORIG_HEAD");
    let notice = watch.sweep(&home);
    for planted in [".vscode", "hooks", "AGENTS.md"] {
        assert!(notice.contains(planted), "{planted} not named: {notice}");
    }
    assert!(!ws.join(".vscode").exists() && !ws.join(".git/hooks").exists());
    assert!(!ws.join("AGENTS.md").exists());
    assert!(ws.join(".git/objects/ab/cd").exists() && ws.join(".git/ORIG_HEAD").exists());
    // Kept, never deleted.
    let kept: Vec<_> = walk(&home.join("sandbox").join("displaced"));
    assert!(kept.iter().any(|p| p.ends_with("tasks.json")), "{kept:?}");
    assert!(kept.iter().any(|p| p.ends_with("pre-commit")), "{kept:?}");
}

#[test]
fn nothing_planted_means_nothing_to_say() {
    let d = Disk::new();
    let ws = d.folder("ws");
    d.file("ws/.git/HEAD");
    let (_, watch) = plan(
        slice::from_ref(&ws),
        &[],
        &[ws.join(".git"), ws.join(".vscode")],
    );
    d.file("ws/main.rs");
    d.file("ws/.git/index");
    assert_eq!(watch.sweep(&d.folder("regent")), "");
}

fn walk(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            out.extend(walk(&p));
        } else {
            out.push(p);
        }
    }
    out
}

//! Repositories that lie elsewhere, made as git makes them.

use super::git_folders;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

fn disk() -> (TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let real = dir.path().canonicalize().unwrap();
    (dir, real)
}

fn file(at: &Path, text: &str) {
    fs::create_dir_all(at.parent().unwrap()).unwrap();
    fs::write(at, text).unwrap();
}

/// `tree` is a worktree of `main`.
fn worktree(top: &Path) -> (PathBuf, PathBuf) {
    let (tree, git) = (top.join("tree"), top.join("main/.git"));
    let own = git.join("worktrees/tree");
    let (back, there) = (tree.join(".git"), own.display());
    file(&git.join("config"), "[core]\n");
    file(&own.join("gitdir"), &format!("{}\n", back.display()));
    file(&own.join("commondir"), "../..\n");
    file(&back, &format!("gitdir: {there}\n"));
    (tree, git)
}

#[test]
fn a_linked_worktree_has_two_folders_elsewhere() {
    let (_dir, top) = disk();
    let (tree, git) = worktree(&top);
    let both = [git.join("worktrees/tree"), git.clone()];
    assert_eq!(git_folders(&tree), both);
    // And so has a folder in it.
    fs::create_dir(tree.join("part")).unwrap();
    assert_eq!(git_folders(&tree.join("part")), both);
    assert!(git_folders(&top.join("main")).is_empty(), "its own");
}

#[test]
fn a_submodule_and_a_part_of_a_repository_have_one() {
    let (_dir, top) = disk();
    let own = top.join("main/.git/modules/sub");
    let sub = top.join("main/sub");
    file(&own.join("config"), "[core]\n\tworktree = ../../../sub\n");
    file(&sub.join(".git"), "gitdir: ../.git/modules/sub\n");
    assert_eq!(git_folders(&sub), [own]);
    let part = top.join("main/packages/a");
    fs::create_dir_all(&part).unwrap();
    assert_eq!(git_folders(&part), [top.join("main/.git")]);
}

/// A command can write a `.git` file where there was none, and the next one
/// would open what it names.
#[test]
fn a_folder_that_does_not_name_the_project_counts_for_nothing() {
    let (_dir, top) = disk();
    let (_, git) = worktree(&top);
    let thief = top.join("thief");
    for target in [git.join("worktrees/tree"), git.clone(), top.join("main")] {
        file(
            &thief.join(".git"),
            &format!("gitdir: {}\n", target.display()),
        );
        assert!(git_folders(&thief).is_empty(), "{}", target.display());
    }
    file(&thief.join(".git"), "no such thing");
    assert!(git_folders(&thief).is_empty());
}

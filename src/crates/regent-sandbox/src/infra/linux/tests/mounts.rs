//! What the disk says each command's mounts are, tested on every OS.

use super::*;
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
        resolve_root(self.dir.path()).join(rel)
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

fn mounts(writable: &PathBuf, denied: &[PathBuf], protected: &[PathBuf]) -> Vec<Mount> {
    let ground = Ground {
        writable: slice::from_ref(writable),
        denied,
        protected,
        git_homes: &[],
        sockets: &[],
    };
    plan(&ground).0
}

/// In any order.
fn same(got: &[Mount], want: &[Mount]) {
    let sorted = |all: &[Mount]| {
        let mut all: Vec<String> = all.iter().map(|m| format!("{m:?}")).collect();
        all.sort();
        all
    };
    assert_eq!(sorted(got), sorted(want));
}

#[test]
fn denied_paths_are_hidden_by_kind_and_missing_ones_skipped() {
    let d = Disk::new();
    let (ssh, netrc) = (d.folder("home/.ssh"), d.file("home/.netrc"));
    let ws = d.folder("ws");
    let denied = [ssh.clone(), netrc.clone(), d.at("home/.aws")];
    let want = [
        Mount::Writable(ws.clone()),
        Mount::HideDir(ssh),
        Mount::HideFile(netrc),
    ];
    assert_eq!(mounts(&ws, &denied, &[]), want);
}

#[test]
fn a_writable_root_that_does_not_exist_is_not_bound() {
    let d = Disk::new();
    assert!(mounts(&d.at("gone"), &[], &[]).is_empty());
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
        // The owner's own git is at work.
        "index.lock",
    ] {
        d.file(&format!("ws/.git/{rel}"));
    }
    let git = ws.join(".git");
    let protected = [git.clone(), vscode.clone(), ws.join("AGENTS.md")];
    // `.git` itself is a mount point, so it can't be moved aside either.
    let want = [
        Mount::Writable(ws.clone()),
        Mount::Fixed(git.clone()),
        Mount::ReadOnly(git.join("config")),
        Mount::ReadOnly(git.join("hooks")),
        Mount::ReadOnly(vscode),
    ];
    same(&mounts(&ws, &[], &protected), &want);
}

#[test]
fn a_git_file_is_read_only_whole() {
    let d = Disk::new();
    let (ws, git) = (d.folder("ws"), d.file("ws/.git"));
    let want = [Mount::Writable(ws.clone()), Mount::ReadOnly(git.clone())];
    assert_eq!(mounts(&ws, &[], &[git]), want);
}

#[test]
fn a_folder_with_guarded_names_in_it_cannot_be_moved_aside() {
    let d = Disk::new();
    let (ws, claude) = (d.folder("ws"), d.folder("ws/.claude"));
    let want = [Mount::Writable(ws.clone()), Mount::Fixed(claude.clone())];
    assert_eq!(mounts(&ws, &[], &[claude.join("hooks")]), want);
}

/// A commit in a submodule, or in a second worktree that lies in the project,
/// writes here. The settings beside that stay closed.
#[test]
fn git_folders_inside_a_git_folder_are_open_too() {
    let d = Disk::new();
    let ws = d.folder("ws");
    let git = d.folder("ws/.git");
    for rel in [
        "modules/a/b/HEAD",
        "modules/a/b/config",
        "worktrees/in/HEAD",
    ] {
        // Windows has only the time to tell two folders apart by (`id_of`).
        std::thread::sleep(std::time::Duration::from_millis(20));
        d.file(&format!("ws/.git/{rel}"));
    }
    let back = |name: &str, tree: PathBuf| {
        let at = d.file(&format!("ws/.git/worktrees/{name}/gitdir"));
        fs::write(at, format!("{}\n", tree.join(".git").display())).unwrap();
    };
    back("in", ws.join("tree"));
    back("out", d.at("elsewhere"));
    let (module, tree) = (git.join("modules/a/b"), git.join("worktrees/in"));
    let want = [
        Mount::Writable(ws.clone()),
        Mount::Fixed(git.clone()),
        Mount::ReadOnly(git.join("modules")),
        Mount::ReadOnly(git.join("worktrees")),
        Mount::Fixed(module.clone()),
        Mount::ReadOnly(module.join("config")),
        Mount::Fixed(tree.clone()),
        Mount::ReadOnly(tree.join("gitdir")),
    ];
    let got = mounts(&ws, &[], slice::from_ref(&git));
    let plain = |all: &[Mount]| -> Vec<Mount> {
        let plain = |p: &PathBuf| p.components().collect::<PathBuf>();
        let each = all.iter().map(|m| match m {
            Mount::Fixed(p) => Mount::Fixed(plain(p)),
            Mount::ReadOnly(p) => Mount::ReadOnly(plain(p)),
            other => other.clone(),
        });
        each.collect()
    };
    same(&plain(&got), &plain(&want));
}

#[test]
fn what_is_denied_inside_a_project_is_not_guarded_over() {
    let d = Disk::new();
    let (ws, secret) = (d.folder("ws"), d.folder("ws/secret"));
    d.file("ws/secret/.git");
    let want = [Mount::Writable(ws.clone()), Mount::HideDir(secret.clone())];
    let got = mounts(&ws, slice::from_ref(&secret), &[secret.join(".git")]);
    assert_eq!(got, want);
}

#[test]
fn the_owners_sockets_are_those_with_a_path() {
    let table = "Num       RefCount Protocol Flags    Type St Inode Path\n\
        0000000000000000: 00000002 00000000 00010000 0001 01 17131 /run/user/1000/bus\n\
        0000000000000000: 00000002 00000000 00010000 0001 01 17132 @/tmp/.X11-unix/X0\n\
        0000000000000000: 00000003 00000000 00000000 0001 03 17133\n\
        0000000000000000: 00000002 00000000 00010000 0005 01 17134 /p/my app/s.sock\n";
    let want = ["/run/user/1000/bus", "/p/my app/s.sock"].map(PathBuf::from);
    assert_eq!(sockets(table), want);
}

#[cfg(unix)]
mod links {
    use super::*;
    use std::os::unix::fs::symlink;

    /// The critic's first finding: the mount that protects `.idea` put the keys
    /// over their own cover, and a newer bwrap wouldn't start at all.
    #[test]
    fn nothing_is_mounted_through_a_link() {
        let d = Disk::new();
        let (ssh, ws) = (d.folder("home/.ssh"), d.folder("ws"));
        d.folder("ws/sub");
        symlink("../home/.ssh", ws.join(".idea")).unwrap();
        symlink("../../home/.ssh", ws.join("sub/.git")).unwrap();
        symlink("/not/there", ws.join("GEMINI.md")).unwrap();
        let protected = [".idea", "sub/.git", "GEMINI.md"].map(|name| ws.join(name));
        let want = [Mount::Writable(ws.clone()), Mount::HideDir(ssh.clone())];
        assert_eq!(mounts(&ws, &[ssh], &protected), want);
    }

    #[test]
    fn what_a_link_leads_to_inside_the_project_is_guarded_there() {
        let d = Disk::new();
        let ws = d.folder("ws");
        let (rules, hooks) = (d.file("ws/docs/rules.md"), d.folder("ws/.claude-x/hooks"));
        symlink("second.md", ws.join("CLAUDE.md")).unwrap();
        symlink("docs/rules.md", ws.join("second.md")).unwrap();
        symlink(".claude-x", ws.join(".claude")).unwrap();
        let protected = [ws.join("CLAUDE.md"), ws.join(".claude/hooks")];
        let want = [
            Mount::Writable(ws.clone()),
            Mount::Fixed(ws.join("docs")),
            Mount::ReadOnly(rules),
            Mount::Fixed(ws.join(".claude-x")),
            Mount::ReadOnly(hooks),
        ];
        assert_eq!(mounts(&ws, &[], &protected), want);
    }
}

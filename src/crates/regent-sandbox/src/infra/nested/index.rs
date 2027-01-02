//! A git index: what it notes, and taking something out of it. Split from
//! `nested.rs` (file-size rule).

use crate::domain::git_index::submodules;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// No real index is larger, and a command may have written this one.
const MAX_INDEX: u64 = 512 << 20;

fn git_of(repo: &Path) -> Option<PathBuf> {
    let git = repo.join(".git");
    if !git.is_file() {
        return Some(git);
    }
    // A submodule's own, or a second worktree's: it says where that is.
    let text = fs::read_to_string(&git).ok()?;
    Some(repo.join(text.strip_prefix("gitdir:")?.trim()))
}

pub(super) fn index_of(repo: &Path) -> Option<PathBuf> {
    git_of(repo).map(|git| git.join("index"))
}

/// The folders `repo`'s index notes as repositories: git's name for each, and
/// its path, or none where the name is none that this system has. `None`: the
/// index can't be read.
#[allow(clippy::type_complexity)]
pub(super) fn noted(repo: &Path) -> Option<Vec<(Vec<u8>, Option<PathBuf>)>> {
    let git = git_of(repo)?;
    let index = git.join("index");
    match fs::metadata(&index) {
        Err(_) => return Some(Vec::new()),
        Ok(meta) if meta.len() > MAX_INDEX => return None,
        Ok(_) => {}
    }
    let settings = fs::read_to_string(git.join("config")).unwrap_or_default();
    let hash = if settings.contains("sha256") { 32 } else { 20 };
    let names = submodules(&fs::read(index).ok()?, hash)?;
    // A name that leads elsewhere is none that git writes, and only looking at
    // one on another computer calls it.
    let inside = |name: &PathBuf| {
        (name.components()).all(|part| matches!(part, std::path::Component::Normal(_)))
    };
    let path = |name: Vec<u8>| {
        let folder = native(name.clone()).filter(inside);
        (name, folder.map(|folder| repo.join(folder)))
    };
    Some(names.into_iter().map(path).collect())
}

#[cfg(unix)]
#[allow(clippy::unnecessary_wraps)]
fn native(name: Vec<u8>) -> Option<PathBuf> {
    use std::os::unix::ffi::OsStringExt;
    Some(std::ffi::OsString::from_vec(name).into())
}

#[cfg(windows)]
fn native(name: Vec<u8>) -> Option<PathBuf> {
    String::from_utf8(name).ok().map(PathBuf::from)
}

/// The names git can write go first, so that a broken one spoils only itself.
pub(super) fn take_out(repo: &Path, new: &[(Vec<u8>, String)]) {
    let (plain, broken): (Vec<_>, Vec<_>) =
        (new.iter().map(|(name, _)| name)).partition(|name| std::str::from_utf8(name).is_ok());
    for names in std::iter::once(plain).chain(broken.into_iter().map(|name| vec![name])) {
        let names: Vec<u8> = (names.into_iter())
            .flat_map(|name| name.iter().copied().chain([0]))
            .collect();
        let ran = git(repo)
            .args(["update-index", "--force-remove", "-z", "--stdin"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .and_then(|mut child| {
                // Taken, so that git sees the end of it.
                let sent = child.stdin.take().map(|mut to| to.write_all(&names));
                child.wait()?;
                sent.unwrap_or(Ok(()))
            });
        if let Err(e) = ran {
            tracing::warn!(error = %e, "sandbox: git couldn't take an entry out of its index");
        }
    }
}

/// Keeps `repo`'s index under another name and makes one of the last commit.
/// The files stay as they are; what was added has to be added again. Returns
/// where the old one is.
pub(super) fn put_aside(repo: &Path) -> String {
    let Some(index) = index_of(repo) else {
        return repo.display().to_string();
    };
    let kept = index.with_file_name("index.put-aside");
    let _ = fs::remove_file(&kept);
    if fs::rename(&index, &kept).is_err() {
        let _ = fs::remove_file(&index);
    }
    let made = git(repo)
        .args(["read-tree", "HEAD"])
        .stdin(Stdio::null())
        .output();
    if let Err(e) = made {
        tracing::warn!(error = %e, "sandbox: git couldn't make a new index");
    }
    kept.display().to_string()
}

/// The computer's own git in `repo`, starting nothing that `repo` names.
pub(in crate::infra) fn git(repo: &Path) -> Command {
    #[cfg(windows)]
    let mut git = regent_kernel::helper::helper("git");
    #[cfg(unix)]
    let mut git =
        Command::new(crate::infra::posix::on_path("git").unwrap_or("/usr/bin/git".into()));
    let no_hooks = if cfg!(windows) { "NUL" } else { "/dev/null" };
    git.arg("-C").arg(repo).args(["-c", "core.fsmonitor=false"]);
    git.args(["-c", &format!("core.hooksPath={no_hooks}")]);
    for var in [
        "GIT_DIR",
        "GIT_COMMON_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_CONFIG_PARAMETERS",
    ] {
        git.env_remove(var);
    }
    // A repository can say that it has only part of its commits. Git then
    // fetches one that is missing, through the program its settings name
    // (critic, 2027-01-02).
    git.env("GIT_ALLOW_PROTOCOL", "none");
    git
}

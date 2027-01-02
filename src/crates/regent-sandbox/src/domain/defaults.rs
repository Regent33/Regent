//! The built-in path lists of the default policy (SPEC §H, "Default policy").
//! Paths are relative to the home folder or to a writable root, written with
//! `/`; a path that does not exist on this OS is harmless.

use super::policy::Roots;
use std::path::{Path, PathBuf};

/// Inside a writable root, what another program runs or reads as
/// instructions is not the sandbox's to change (sandbox critic C1, after
/// sandbox-runtime): git's whole folder but its data ([`git_data`]), editor
/// tasks, build-tool config, hook managers, agent instructions, shell rc
/// files. A folder covers everything in it. Names compare without case.
pub const PROTECTED_IN_WRITABLE: &[&str] = &[
    ".git",
    ".gitmodules",
    ".husky",
    ".pre-commit-config.yaml",
    "lefthook.yml",
    ".vscode",
    ".idea",
    ".cargo",
    ".npmrc",
    ".yarnrc",
    ".yarnrc.yml",
    ".envrc",
    "AGENTS.md",
    "CLAUDE.md",
    "CLAUDE.local.md",
    "GEMINI.md",
    "REGENT.md",
    ".mcp.json",
    ".cursor",
    ".cursorrules",
    ".windsurfrules",
    ".github",
    ".devcontainer",
    // With `objects` and `refs` beside it, git takes the folder itself for a
    // repository and runs what its `config` names.
    "HEAD",
    ".regent",
    ".bashrc",
    ".bash_profile",
    ".profile",
    ".zshrc",
    ".zprofile",
];

/// Claude Code's folder also holds whole worktrees, so where there is one only
/// what runs or instructs is protected.
const CLAUDE: &str = ".claude";
const CLAUDE_ACTS: &[&str] = &[
    "settings.json",
    "settings.local.json",
    "hooks",
    "commands",
    "agents",
    "skills",
];

/// [`PROTECTED_IN_WRITABLE`] in the writable root `root`.
///
/// ponytail: the top folder only, and the repositories right below it.
/// `sub/AGENTS.md` or `sub/.vscode` can change: watching every folder means a
/// walk before and after each command.
pub fn protected_in(root: &Path) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = PROTECTED_IN_WRITABLE.iter().map(|n| root.join(n)).collect();
    let claude = root.join(CLAUDE);
    match claude.is_dir() {
        true => paths.extend(CLAUDE_ACTS.iter().map(|n| claude.join(n))),
        false => paths.push(claude),
    }
    paths.extend(repositories_in(root).take(SIDE_BY_SIDE));
    paths
}

/// So many projects side by side are guarded: each costs a look per command.
const SIDE_BY_SIDE: usize = 20;
/// So many folders are looked into for one.
const LOOKED_IN: usize = 1000;

/// With `D:/projects` open, `shop/.git/config` could be changed by a command,
/// and the owner's next `git status` in `shop` ran it (blind test, 2026-12-29).
pub(crate) fn repositories_in(root: &Path) -> impl Iterator<Item = PathBuf> {
    let entries = std::fs::read_dir(root).into_iter().flatten().flatten();
    entries
        .take(LOOKED_IN)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| entry.path().join(".git"))
        .filter(|git| git.is_dir())
}

/// What in a `.git` folder is the repo's data, which a sandboxed `git` must
/// write and which never names a program (sandbox critic r2 CR1): the rest
/// (`config`, `hooks`, `info`, `commondir`, ...) is protected. `lfs` is
/// git-lfs's object cache. Compared without case, as NTFS does.
/// The macOS tier writes them into its profile.
///
/// The state of a merge, pick, rebase or bisect is data too: put back after each
/// command, none of them could be finished (testers, 2027-01-02). The list of a
/// rebase can hold `exec` lines, and only the one who continues it runs them.
pub(crate) const GIT_DATA: &[&str] = &[
    "objects",
    "refs",
    "logs",
    "index",
    "HEAD",
    "ORIG_HEAD",
    "FETCH_HEAD",
    "COMMIT_EDITMSG",
    "packed-refs",
    "packed-refs.new",
    "gc.pid",
    "gc.log",
    "lfs",
    "AUTO_MERGE",
    "CHERRY_PICK_HEAD",
    "REVERT_HEAD",
    "REBASE_HEAD",
    "SQUASH_MSG",
    "shallow",
    "rebase-merge",
    "rebase-apply",
    "sequencer",
    "reftable",
];

/// What the names of more data begin with.
pub(crate) const GIT_DATA_STARTS: &[&str] = &["MERGE_", "BISECT_", "next-index-", "index.stash."];

fn is_data(name: &str) -> bool {
    let starts = |with: &&str| {
        name.get(..with.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(with))
    };
    // The owner's own git may be at work, and without its lock its commit fails.
    let lock = Path::new(name)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("lock"));
    lock || GIT_DATA.iter().any(|d| d.eq_ignore_ascii_case(name))
        || GIT_DATA_STARTS.iter().any(starts)
}

/// Whether `rest` (a path under a `.git` folder) is data. Under `modules/`
/// and `worktrees/` (submodule and worktree git folders) a data name at any
/// depth is data.
///
/// ponytail: a submodule named `objects` hides its config under that rule;
/// a nested repo is "anything your own tools run" in the stated limits.
pub fn git_data(rest: &Path) -> bool {
    let mut names = rest.iter().map(|c| c.to_string_lossy());
    match names.next() {
        Some(first) if is_data(&first) => true,
        Some(first) if first.eq_ignore_ascii_case("modules") => names.any(|n| is_data(&n)),
        Some(first) if first.eq_ignore_ascii_case("worktrees") => names.any(|n| is_data(&n)),
        _ => false,
    }
}

/// The current Regent home, the default `~/.regent`, and the profile homes
/// (`.regent-profiles/<name>`), beside the current one and in the home.
/// Each is denied whole (sandbox critic I2, r2 CR4): its keys, settings,
/// state, logs, other sessions' folders and the loopback services' tokens,
/// and whatever is written in it later. The session's own folders inside
/// it are open because a writable root is deeper than the home (on
/// Windows, the root's own label replaces the one it would inherit).
pub fn regent_homes(roots: &Roots) -> Vec<PathBuf> {
    let mut bases = vec![roots.home.clone()];
    bases.extend(roots.regent_home.parent().map(PathBuf::from));
    let mut homes = vec![roots.regent_home.clone()];
    for base in bases {
        homes.push(base.join(".regent"));
        homes.push(base.join(".regent-profiles"));
    }
    homes
}

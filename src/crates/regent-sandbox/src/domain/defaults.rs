//! The built-in path lists of the default policy (SPEC §H, "Default policy").
//! Paths are relative to the home folder or to a writable root, written with
//! `/`; a path that does not exist on this OS is harmless.

use super::paths;
use super::policy::Roots;
use std::path::{Path, PathBuf};

/// What under the home folder holds credentials (sandbox critic I2 found
/// most of these readable).
const HOME_SECRETS: &[&str] = &[
    ".ssh",
    ".aws",
    ".gnupg",
    ".config/gcloud",
    "AppData/Roaming/gcloud",
    ".azure",
    ".kube",
    ".docker/config.json",
    ".npmrc",
    ".pypirc",
    ".netrc",
    "_netrc",
    ".git-credentials",
    ".config/gh",
    "AppData/Roaming/GitHub CLI",
    ".claude/.credentials.json",
    ".codex/auth.json",
    ".cargo/credentials",
    ".cargo/credentials.toml",
    // VS Code's state.vscdb holds extension tokens.
    "AppData/Roaming/Code/User/globalStorage",
    "Library/Application Support/Code/User/globalStorage",
    ".config/Code/User/globalStorage",
    // Windows Credential Manager's files.
    "AppData/Roaming/Microsoft/Credentials",
    "AppData/Local/Microsoft/Credentials",
    "AppData/Roaming/Microsoft/Vault",
    "AppData/Local/Microsoft/Vault",
];

/// Browser profiles: cookies, saved logins and session tokens.
const BROWSER_PROFILES: &[&str] = &[
    // Windows
    "AppData/Local/Google/Chrome",
    "AppData/Local/Chromium",
    "AppData/Local/Microsoft/Edge",
    "AppData/Local/BraveSoftware",
    "AppData/Roaming/Mozilla/Firefox",
    "AppData/Roaming/Opera Software",
    // macOS
    "Library/Application Support/Google/Chrome",
    "Library/Application Support/Chromium",
    "Library/Application Support/Microsoft Edge",
    "Library/Application Support/BraveSoftware",
    "Library/Application Support/Firefox",
    "Library/Safari",
    "Library/Cookies",
    // Linux
    ".config/google-chrome",
    ".config/chromium",
    ".config/microsoft-edge",
    ".config/BraveSoftware",
    ".mozilla",
];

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
    ".regent",
    ".bashrc",
    ".bash_profile",
    ".profile",
    ".zshrc",
    ".zprofile",
];

/// What in a `.git` folder is the repo's data, which a sandboxed `git` must
/// write and which never names a program (sandbox critic r2 CR1): the rest
/// (`config`, `hooks`, `info`, `commondir`, ...) is protected. `lfs` is
/// git-lfs's object cache. Compared without case, as NTFS does.
/// The macOS tier writes them into its profile.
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
    "lfs",
];

fn is_data(name: &str) -> bool {
    GIT_DATA.iter().any(|d| d.eq_ignore_ascii_case(name))
        || name
            .get(..6)
            .is_some_and(|p| p.eq_ignore_ascii_case("MERGE_"))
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

/// The home secrets and the browser profiles.
pub fn denied(roots: &Roots) -> Vec<PathBuf> {
    HOME_SECRETS
        .iter()
        .chain(BROWSER_PROFILES)
        .map(|rel| roots.home.join(rel))
        .collect()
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

/// The `homes` and each folder between one of them and an `open` root
/// inside it. A sandbox may list them (names only): tools that resolve a
/// path name by name (.NET expanding a short name, Node's `realpath`) list
/// each parent on the way in. What is in them stays unreadable.
pub fn ways_in(homes: &[PathBuf], open: &[PathBuf]) -> Vec<PathBuf> {
    let mut out = homes.to_vec();
    for o in open {
        for h in homes.iter().filter(|h| paths::within(o, h)) {
            let between = o.ancestors().skip(1).take_while(|a| paths::within(a, h));
            for a in between.map(Path::to_path_buf) {
                if !out.contains(&a) {
                    out.push(a);
                }
            }
        }
    }
    out
}

/// Folders no sandbox may write into, or over.
const SYSTEM: &[&str] = if cfg!(windows) {
    &[
        r"C:\Windows",
        r"C:\Program Files",
        r"C:\Program Files (x86)",
        r"C:\ProgramData",
    ]
} else {
    &[
        "/bin",
        "/sbin",
        "/usr",
        "/etc",
        "/lib",
        "/lib64",
        "/boot",
        "/System",
        "/Library",
        "/Applications",
    ]
};

/// Why a writable root is refused (sandbox critic I7): a drive or filesystem
/// root, the home or a folder holding it, a Regent home or a folder holding
/// one, or a system folder (inside or holding one). Granting any of them
/// would open the Startup folder, profile scripts or Regent's own state.
pub fn unsafe_root(w: &Path, home: &Path, homes: &[PathBuf]) -> Option<String> {
    let why = if w.parent().is_none() {
        "a drive root"
    } else if paths::within(home, w) {
        "the home folder or a folder holding it"
    } else if homes.iter().any(|h| paths::within(h, w)) {
        "a Regent home or a folder holding one"
    } else if SYSTEM
        .iter()
        .map(Path::new)
        .any(|s| paths::within(w, s) || paths::within(s, w))
    {
        "a system folder"
    } else {
        return None;
    };
    Some(format!(
        "The sandbox won't make {} writable: it is {why}. Pick a project folder.",
        w.display()
    ))
}

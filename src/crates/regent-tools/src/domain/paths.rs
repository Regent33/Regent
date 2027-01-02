//! Path rules behind `ToolContext::resolve`: the jail, and the files no tool
//! may touch whatever the jail. Pure apart from canonicalizing what exists.

use std::path::{Component, Path, PathBuf};

use super::entities::ToolContext;

impl ToolContext {
    /// The rule `resolve` applies after the jail, prepared once, for a tool
    /// that walks a folder and must skip each entry `resolve` would refuse.
    #[must_use]
    pub fn seal(&self) -> Option<Seal> {
        let area = self.artifacts_dir.as_deref();
        self.regent_home()
            .map(|home| Seal::new(home, self.is_untrusted(), area))
    }
}

/// Returns the canonical form of `candidate` iff it stays within `root`, else
/// `None`. `..` traversal is rejected outright (so it can't slip past via a
/// not-yet-existing tail); the longest existing prefix is canonicalized so
/// symlink escapes within it are caught, and the not-yet-created remainder is
/// re-appended (a write to a new file is still contained).
pub(crate) fn contained(root: &Path, candidate: &Path) -> Option<PathBuf> {
    if candidate.components().any(|c| c == Component::ParentDir) {
        return None;
    }
    let canon_root = root.canonicalize().ok()?;
    let mut prefix = candidate.to_path_buf();
    let mut tail: Vec<std::ffi::OsString> = Vec::new();
    let canon_prefix = loop {
        if let Ok(canon) = prefix.canonicalize() {
            break canon;
        }
        tail.push(prefix.file_name()?.to_os_string());
        if !prefix.pop() {
            return None;
        }
    };
    let mut full = canon_prefix;
    for name in tail.iter().rev() {
        full.push(name);
    }
    full.starts_with(&canon_root).then_some(full)
}

/// Why a jailed or untrusted session may not use `path`: a UNC or device
/// path (`\\server\share`, `//server/share`, `\\?\UNC\...`, `\\.\pipe\...`).
/// Canonicalizing one opens an SMB connection, which can hand the user's NTLM
/// hash to whoever runs the server, before the jail can refuse it (critic
/// M9). `\\?\C:\...` is a local drive and passes.
pub(crate) fn network_refusal(path: &str) -> Option<String> {
    regent_kernel::paths::on_another_computer(path).then(|| {
        format!(
            "'{path}' is a network or device path, which this session may not open. Copy the file \
             into the workspace first."
        )
    })
}

/// `$REGENT_HOME`, else `~/.regent`: the resolution the deacon, gateway and
/// CLI share. `None` only when no home directory is known at all.
pub(super) fn default_regent_home() -> Option<PathBuf> {
    if let Some(home) = std::env::var_os("REGENT_HOME") {
        return Some(PathBuf::from(home));
    }
    let base = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?;
    Some(PathBuf::from(base).join(".regent"))
}

/// The folders of a Regent home the owner's tools work in: what they make,
/// what the owner attaches, and the log. Everything else there is the
/// owner's: keys, settings, state, schedules, skills, pairings (critic round
/// 3 #3). A chat-platform session gets none of these, only its own area.
const OPEN: &[&str] = &["artifacts", "attachments", "logs"];

/// The paths no tool may touch whatever the jail, with the homes resolved
/// once: `resolve` asks it of one path, a folder walk of every entry it meets
/// (critic C1).
pub struct Seal {
    current: PathBuf,
    homes: Vec<PathBuf>,
    /// An untrusted session may use, in any Regent home, only `area`: its own
    /// artifacts folder (resolved, and as spelled), or nothing without one.
    untrusted: bool,
    area: Option<(PathBuf, PathBuf)>,
}

impl Seal {
    pub(super) fn new(home: &Path, untrusted: bool, area: Option<&Path>) -> Self {
        let current = resolved(home);
        Self {
            homes: homes(&current),
            area: area.map(|area| (resolved(area), area.to_path_buf())),
            untrusted,
            current,
        }
    }

    /// Why `candidate` (spelled `path` by the tool) is not a tool's to touch.
    pub(super) fn refusal(&self, candidate: &Path, path: &str) -> Option<String> {
        let candidate = resolved(candidate);
        if self.is_sealed(&candidate) {
            return Some(format!(
                "'{path}' is Regent's own settings, keys or state, which tools never read or write. Read settings with the `regent` tool (config.get, keys masked); changing them is the owner's job, in Settings or `regent config`."
            ));
        }
        let home = self.homes.iter().any(|r| within(&candidate, r));
        if !self.untrusted || !home || self.in_area(&candidate) {
            return None;
        }
        let instead = self.area.as_ref().map_or(String::new(), |(_, shown)| {
            format!(" Save under {} instead.", shown.display())
        });
        Some(format!(
            "'{path}' is the owner's own, which a chat-platform session never reads or writes.{instead}"
        ))
    }

    /// Whether `resolve` would refuse `candidate`.
    #[must_use]
    pub fn refuses(&self, candidate: &Path) -> bool {
        self.refusal(candidate, "").is_some()
    }

    /// Whether a walk may skip everything under `dir`: it is refused, and no
    /// folder a tool may use lies below it (`.regent` holds `artifacts`).
    #[must_use]
    pub fn seals_below(&self, dir: &Path) -> bool {
        let opens: Vec<PathBuf> = if self.untrusted {
            self.area.iter().map(|(area, _)| area.clone()).collect()
        } else {
            OPEN.iter().map(|d| self.current.join(d)).collect()
        };
        let dir = resolved(dir);
        self.refuses(&dir) && !opens.iter().any(|open| within(open, &dir))
    }

    /// Whether `candidate` lies in a Regent home outside its open folders. The
    /// homes are `current`, the default `.regent` and every profile under
    /// `.regent-profiles`, both found next to `current` and in the user's
    /// home: under `regent -p work`, the default home's settings are one write
    /// away. Paths are compared after `..` is folded and links are resolved.
    fn is_sealed(&self, candidate: &Path) -> bool {
        let Some(root) = self.homes.iter().find(|r| within(candidate, r)) else {
            return false;
        };
        let current = &self.current;
        !(root == current && OPEN.iter().any(|d| within(candidate, &current.join(d))))
    }

    /// Whether `candidate` lies in an untrusted session's own area. Nothing
    /// else of a Regent home is its to use: not the owner's artifacts (critic
    /// I1), not the log or what the owner attached, even from a jail at `~`.
    fn in_area(&self, candidate: &Path) -> bool {
        self.area
            .as_ref()
            .is_some_and(|(a, _)| within(candidate, a))
    }
}

/// Every Regent home `current` implies.
fn homes(current: &Path) -> Vec<PathBuf> {
    let mut bases: Vec<PathBuf> = current
        .parent()
        .into_iter()
        .map(Path::to_path_buf)
        .collect();
    // A profile home sits one level deeper: `<base>/.regent-profiles/<name>`.
    if let Some(profiles) = current.parent().filter(|p| p.ends_with(".regent-profiles")) {
        bases.extend(profiles.parent().map(Path::to_path_buf));
    }
    if let Some(user) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
        bases.push(resolved(Path::new(&user)));
    }
    let mut out = vec![current.to_path_buf()];
    for base in bases {
        out.push(base.join(".regent"));
        out.push(base.join(".regent-profiles"));
    }
    out
}

/// `..` folded, then the longest existing prefix canonicalized (links
/// resolved) with the not-yet-existing rest re-appended.
fn resolved(path: &Path) -> PathBuf {
    let path = lexical(path);
    let mut prefix = path.clone();
    let mut tail: Vec<std::ffi::OsString> = Vec::new();
    loop {
        if let Ok(canon) = prefix.canonicalize() {
            return tail.iter().rev().fold(canon, |full, name| full.join(name));
        }
        match prefix.file_name().map(std::ffi::OsStr::to_os_string) {
            Some(name) if prefix.pop() => tail.push(name),
            _ => return path,
        }
    }
}

/// `..` and `.` folded away without touching the disk.
fn lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other),
        }
    }
    out
}

/// `path` is `root` or inside it; case-blind on Windows.
fn within(path: &Path, root: &Path) -> bool {
    let fold = |p: &Path| -> Vec<String> {
        p.components()
            .map(|c| {
                let s = c.as_os_str().to_string_lossy().into_owned();
                if cfg!(windows) { s.to_lowercase() } else { s }
            })
            .collect()
    };
    let (path, root) = (fold(path), fold(root));
    path.len() >= root.len() && path[..root.len()] == root[..]
}

/// Where a command may be when it opens a file: `here`, and every folder it
/// names (`cd notes && type bill.txt`).
pub(crate) fn folders_named(command: &str, here: &Path) -> Vec<PathBuf> {
    let words = command.split(|c: char| c.is_whitespace() || "\"'`<>|;&()=,".contains(c));
    let named = words
        .filter(|word| !word.is_empty() && network_refusal(word).is_none())
        .take(200)
        .map(|word| here.join(word))
        .filter(|folder| folder.is_dir());
    std::iter::once(here.to_owned())
        .chain(named)
        .take(8)
        .collect()
}

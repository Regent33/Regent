//! Path matching for the policy. A denied path must stay denied however the
//! caller spells it, so paths are compared only after they are resolved:
//! `..` folded, links followed, Windows verbatim and UNC spellings reduced to
//! one form. Pure apart from reading what exists. This is the policy's own
//! check; the OS mechanisms still enforce it for real.

use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

/// Every way the OS could read `path`, resolved. There are two when a `..` is
/// present, because Unix resolves links before `..` while Win32 folds `..`
/// first; a path counts as denied if either reading is. `None` when the path
/// cannot be resolved safely (a dangling link, a loop, an unreadable
/// directory): callers must treat that as refused.
pub fn forms(path: &Path) -> Option<Vec<PathBuf>> {
    let abs = absolute(path);
    let mut out = vec![walk(&abs)?];
    let folded = lexical(&abs);
    if folded != abs {
        let second = walk(&folded)?;
        if !out.contains(&second) {
            out.push(second);
        }
    }
    Some(out)
}

/// Whether `path` is `root` or lies under it. Both must come from [`forms`] or
/// [`resolve_root`]. Windows and macOS compare names without regard to case.
pub fn within(path: &Path, root: &Path) -> bool {
    let mut under = path.components();
    // An empty root would contain everything: treat it as containing nothing.
    root.components().next().is_some()
        && root
            .components()
            .all(|r| under.next().is_some_and(|c| same_name(c, r)))
}

/// A policy root: resolved when possible, else folded as written, so a
/// denied entry is never dropped because it cannot be read.
pub fn resolve_root(path: &Path) -> PathBuf {
    forms(path)
        .and_then(|f| f.into_iter().next())
        .unwrap_or_else(|| PathBuf::from(normalize(&lexical(&absolute(path)).to_string_lossy())))
}

/// Whether `path` is a UNC or device path that [`normalize`] could not map
/// back to a local drive. Such a path cannot be matched against local roots,
/// so the policy refuses it unless it lies in a writable folder.
pub fn is_unc(path: &Path) -> bool {
    normalize(&path.to_string_lossy()).starts_with(r"\\")
}

/// `\\?\C:\x` and `\\.\C:\x` become `C:\x`; `\\?\UNC\h\s` becomes `\\h\s`; and
/// a UNC path into this machine's own admin share (`\\localhost\C$\x`,
/// `\\127.0.0.1\C$\x`) becomes `C:\x`. Anything else is returned unchanged.
pub fn normalize(path: &str) -> String {
    let plain = if let Some(rest) = path.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{rest}")
    } else if let Some(rest) = path
        .strip_prefix(r"\\?\")
        .or_else(|| path.strip_prefix(r"\\.\"))
        .filter(|r| r.as_bytes().get(1) == Some(&b':'))
    {
        rest.to_string()
    } else {
        path.to_string()
    };
    local_admin_share(&plain).unwrap_or(plain)
}

/// `\\localhost\C$\rest` as `C:\rest`.
fn local_admin_share(path: &str) -> Option<String> {
    let (host, rest) = path.strip_prefix(r"\\")?.split_once('\\')?;
    if !host.eq_ignore_ascii_case("localhost") && host != "127.0.0.1" {
        return None;
    }
    let (share, tail) = rest.split_once('\\').unwrap_or((rest, ""));
    let drive = share.strip_suffix('$').filter(|d| d.len() == 1)?;
    let drive = drive.chars().next()?.to_ascii_uppercase();
    drive
        .is_ascii_alphabetic()
        .then(|| format!(r"{drive}:\{tail}"))
}

fn absolute(path: &Path) -> PathBuf {
    if path.is_absolute() {
        return path.to_path_buf();
    }
    std::env::current_dir()
        .map(|cwd| cwd.join(path))
        .unwrap_or_else(|_| path.to_path_buf())
}

/// `.` and `..` folded without touching the disk.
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

/// Resolves the way a kernel does: component by component, following each
/// link that exists before the next `..` or name is applied. What does not
/// exist yet is kept as written (it cannot be a link).
fn walk(path: &Path) -> Option<PathBuf> {
    let plain = !path
        .components()
        .any(|c| matches!(c, Component::ParentDir | Component::CurDir));
    if plain {
        return walk_plain(path);
    }
    let mut cur = PathBuf::new();
    for part in path.components() {
        match part {
            Component::Prefix(_) | Component::RootDir => cur.push(part),
            Component::CurDir => {}
            Component::ParentDir => {
                cur.pop();
            }
            Component::Normal(name) => {
                cur.push(name);
                match cur.symlink_metadata() {
                    // A link that exists but cannot be followed is dangling;
                    // writing through it would create its target.
                    Ok(_) => cur = cur.canonicalize().ok()?,
                    Err(e) if e.kind() == ErrorKind::NotFound => {}
                    Err(_) => return None,
                }
            }
        }
    }
    Some(PathBuf::from(normalize(&cur.to_string_lossy())))
}

/// [`walk`] for a path with no `.` or `..`: resolving its longest existing
/// prefix once follows the same links as resolving it name by name, at one
/// canonicalize instead of one per name (a sandbox build resolves dozens of
/// denied paths). A link that exists but can't be followed still refuses.
fn walk_plain(path: &Path) -> Option<PathBuf> {
    let mut prefix = path.to_path_buf();
    let mut rest = Vec::new();
    loop {
        match prefix.symlink_metadata() {
            Ok(_) => break,
            Err(e) if e.kind() == ErrorKind::NotFound => {
                rest.push(prefix.file_name()?.to_os_string());
                prefix.pop();
            }
            Err(_) => return None,
        }
    }
    let mut out = prefix.canonicalize().ok()?;
    out.extend(rest.iter().rev());
    Some(PathBuf::from(normalize(&out.to_string_lossy())))
}

fn same_name(a: Component<'_>, b: Component<'_>) -> bool {
    if cfg!(any(windows, target_os = "macos")) {
        let fold = |c: Component<'_>| c.as_os_str().to_string_lossy().to_lowercase();
        fold(a) == fold(b)
    } else {
        a == b
    }
}

#[cfg(test)]
#[path = "tests/paths.rs"]
mod tests;

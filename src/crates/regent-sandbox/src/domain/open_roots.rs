//! Which folders a sandbox may open: the ways into one, and those no writable
//! root may be.

use super::paths;
use std::path::{Path, PathBuf};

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

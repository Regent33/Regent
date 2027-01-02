//! Keys that are saved anew while a command runs. A cover lies on the file
//! that was there when the command started. `docker login` and `npm login` put
//! another file in its place, and the kernel then takes the cover off in every
//! namespace: the new key was open (critic, 2027-01-02). The same goes for a
//! key file that there was none of yet.
//!
//! So the bridge has the kernel's Landlock allow reading file by file what lies
//! beside the way to a closed path, and nothing that appears there later. To
//! cover the folders and bind the rest of them back in would do it too, at a
//! hundred mounts and more for each command; this takes some 2 ms.
//!
//! shortcut: Linux 5.19 and later. Before, or switched off, the covers are all
//! there is.

use std::fs;
use std::path::{Path, PathBuf};

/// Everything below `top` that stays readable: what lies beside the way to one
/// of `closed`, and the `open` folders, whole.
pub fn beside(top: &Path, closed: &[PathBuf], open: &[PathBuf]) -> Vec<PathBuf> {
    let (mut found, mut todo) = (open.to_vec(), vec![top.to_path_buf()]);
    while let Some(dir) = todo.pop() {
        // One that can't be listed can't be told apart either: nothing may
        // stop working for it.
        let Ok(entries) = fs::read_dir(&dir) else {
            found.push(dir);
            continue;
        };
        for entry in entries.flatten() {
            let at = entry.path();
            // A link opens nothing: what it leads to has a place of its own.
            if entry.file_type().is_ok_and(|kind| kind.is_symlink())
                || closed.contains(&at)
                || open.contains(&at)
            {
                continue;
            }
            match closed.iter().any(|c| c.starts_with(&at)) && at.is_dir() {
                true => todo.push(at),
                false => found.push(at),
            }
        }
    }
    found
}

/// Lets the calling thread, and all it starts from now on, read only what
/// [`beside`] finds. Returns whether the kernel does.
#[cfg(target_os = "linux")]
pub fn keep_closed(closed: &[PathBuf], open: &[PathBuf]) -> bool {
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};

    /// `LANDLOCK_ACCESS_FS_READ_FILE`, and `_REFER`: a rename from one folder
    /// to another, which Landlock refuses unless it is allowed.
    const READ: u64 = 1 << 2;
    const MOVE: u64 = 1 << 13;
    /// `struct landlock_path_beneath_attr`.
    #[repr(C, packed)]
    struct Beneath {
        allowed: u64,
        parent: i32,
    }
    let call = |number, a: usize, b: usize, c: usize, d: usize| {
        // SAFETY: each address below is of a live value with the length given.
        unsafe { libc::syscall(number, a, b, c, d) }
    };
    // The version, asked for with a flag. The first one can't allow `MOVE`.
    if call(libc::SYS_landlock_create_ruleset, 0, 0, 1, 0) < 2 {
        return false;
    }
    let held = READ | MOVE;
    let (at, size) = (&raw const held as usize, size_of::<u64>());
    let rules = match call(libc::SYS_landlock_create_ruleset, at, size, 0, 0) {
        // SAFETY: a new descriptor that nothing else owns.
        fd @ 0.. => unsafe { OwnedFd::from_raw_fd(fd as i32) },
        _ => return false,
    };
    let number = rules.as_raw_fd() as usize;
    for path in beside(Path::new("/"), closed, open) {
        let Ok(file) = super::handle(&path, 0) else {
            continue;
        };
        let folder = file.metadata().is_ok_and(|m| m.is_dir());
        let rule = Beneath {
            allowed: if folder { held } else { READ },
            parent: file.as_raw_fd(),
        };
        let at = &raw const rule as usize;
        // Without this one a program might miss something: then rather none.
        if call(libc::SYS_landlock_add_rule, number, 1, at, 0) != 0 {
            return false;
        }
    }
    call(libc::SYS_landlock_restrict_self, number, 0, 0, 0) == 0
}

#[cfg(test)]
#[path = "tests/landlock.rs"]
mod tests;

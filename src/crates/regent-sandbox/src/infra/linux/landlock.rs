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
//! Writing goes the same way: a disk that is plugged in while a command runs
//! reaches the sandbox as it is, and bwrap made only those read-only that were
//! there before. So only what a command may write is allowed.
//!
//! shortcut: Linux 5.19 and later. Before, or switched off, the covers are all
//! there is. And on such a disk the rights and times of a file can still be
//! changed: Landlock has no rule for those.

use std::ffi::c_long;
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

/// What the kernel's `version` of Landlock knows of changing files: to write
/// one (bit 1), to make and take away all kinds of them (4 to 12), to move one
/// from folder to folder (13, which Landlock refuses unless it is allowed), to
/// cut one short (14), and a device's own commands (15).
fn change(version: c_long) -> u64 {
    let known = match version {
        ..3 => 14,
        3..5 => 15,
        5.. => 16,
    };
    ((1 << known) - 1) & !0b1101
}

/// Lets the calling thread, and all it starts from now on, read only what
/// [`beside`] finds, and change only what is in `open` and its own. Returns
/// whether the kernel does.
#[cfg(target_os = "linux")]
pub fn keep_closed(closed: &[PathBuf], open: &[PathBuf]) -> bool {
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};

    /// What each command gets new, and programs write in: shared memory,
    /// terminals, and the settings of their own processes.
    const OWN: [&str; 3] = ["/dev", "/proc", "/tmp"];
    /// `LANDLOCK_ACCESS_FS_READ_FILE`.
    const READ: u64 = 1 << 2;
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
    // The version, asked for with a flag. The first one can't allow a move.
    let version = call(libc::SYS_landlock_create_ruleset, 0, 0, 1, 0);
    if version < 2 {
        return false;
    }
    let all = READ | change(version);
    let (at, size) = (&raw const all as usize, size_of::<u64>());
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
        let own = open.contains(&path) || OWN.iter().any(|own| path == Path::new(own));
        let rule = Beneath {
            allowed: if own { all } else { READ },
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

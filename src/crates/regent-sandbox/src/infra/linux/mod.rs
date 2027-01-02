//! The Linux native tier (SPEC §H, Task 3): each command runs under
//! bubblewrap.
//!
//! - **Files:** the host's root is bound read-only and the workspace
//!   read-write; the turn temp dir is the sandbox's `/tmp`; each denied path is
//!   hidden (an empty tmpfs, or `/dev/null` over a file), and one that is saved
//!   anew meanwhile stays closed (`landlock.rs`); protected paths in the
//!   workspace are bound read-only (`mounts.rs`), and what a command plants
//!   where one was missing is moved away after it (`watch.rs`, `away.rs`).
//! - **Network:** a new network namespace has only loopback. The bridge
//!   (`src/bin/regent-sandbox-bridge.rs`, Regent's own) listens there on the
//!   proxy's port and pipes each connection to a Unix socket bound in from
//!   the host (`host_end.rs`), which Regent pipes to the allow-only proxy. A
//!   seccomp filter on the command (`seccomp.rs`) lets it reach no other Unix
//!   socket than its own (`connects.rs`).
//! - **Process lifetime:** new PID namespace with the bridge as PID 1: when
//!   it ends (the command ended, the stdin pipe from Regent closed on
//!   timeout, drop or Regent's death, or bwrap was killed) the kernel kills
//!   everything in the namespace, daemons included. What a killed Regent
//!   leaves is finished by the next one (`leftovers.rs`).
//!
//! What compiles everywhere does, so every OS tests it.

pub mod argv;
#[cfg(any(test, target_os = "linux"))]
pub mod landlock;
pub mod places;
pub mod seccomp;

#[cfg(any(test, target_os = "linux"))]
mod away;
#[cfg(target_os = "linux")]
mod bubblewrap;
#[cfg(target_os = "linux")]
pub mod connects;
#[cfg(target_os = "linux")]
pub mod door;
#[cfg(any(test, target_os = "linux"))]
mod helper;
#[cfg(target_os = "linux")]
mod host_end;
#[cfg(any(test, target_os = "linux"))]
mod leftovers;
#[cfg(any(test, target_os = "linux"))]
mod mounts;
#[cfg(target_os = "linux")]
mod setup;
#[cfg(any(test, target_os = "linux"))]
mod watch;

/// A handle on what lies at `path` that opens nothing: a socket, a file that
/// can't be read. Not `File::options`: with musl, its custom flags lose
/// `O_PATH`.
#[cfg(target_os = "linux")]
fn handle(path: &std::path::Path, flags: i32) -> std::io::Result<std::fs::File> {
    use std::os::{fd::FromRawFd, unix::ffi::OsStrExt};
    let path = std::ffi::CString::new(path.as_os_str().as_bytes())?;
    let flags = flags | libc::O_PATH | libc::O_CLOEXEC;
    // SAFETY: a live string, and a new descriptor that nothing else owns.
    unsafe {
        match libc::open(path.as_ptr(), flags) {
            -1 => Err(std::io::Error::last_os_error()),
            fd => Ok(std::fs::File::from_raw_fd(fd)),
        }
    }
}

#[cfg(target_os = "linux")]
pub use {bubblewrap::Bubblewrap, leftovers::sweep, setup::BRIDGE};

//! The Linux native tier (SPEC §H, Task 3): each command runs under
//! bubblewrap.
//!
//! - **Files:** the host's root is bound read-only; the workspace and the
//!   turn temp dir are bound read-write; each denied path is hidden (an
//!   empty tmpfs, or `/dev/null` over a file); protected paths in the
//!   workspace are bound read-only, and what a command plants where one was
//!   missing is moved away after it (`mounts.rs`).
//! - **Network:** a new network namespace has only loopback. The bridge
//!   (`src/bin/regent-sandbox-bridge.rs`, Regent's own) listens there on the
//!   proxy's port and pipes each connection to a Unix socket bound in from
//!   the host, which Regent pipes to the allow-only proxy. A seccomp filter
//!   on the command refuses every other Unix socket (`seccomp.rs`).
//! - **Process lifetime:** new PID namespace with the bridge as PID 1: when
//!   it ends (the command ended, the stdin pipe from Regent closed on
//!   timeout, drop or Regent's death, or bwrap was killed) the kernel kills
//!   everything in the namespace, daemons included.
//!
//! [`argv`], [`mounts`] and [`seccomp`] compile everywhere, so every OS
//! tests them.

pub mod argv;
pub mod mounts;
pub mod seccomp;

#[cfg(target_os = "linux")]
mod bubblewrap;

#[cfg(target_os = "linux")]
pub use bubblewrap::{BRIDGE, Bubblewrap};

#[cfg(any(test, target_os = "linux"))]
mod helper;

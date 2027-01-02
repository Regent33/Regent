//! The macOS native tier (SPEC §H, Task 2): each command runs under
//! `sandbox-exec` with a Seatbelt profile made for it.
//!
//! - **Files:** writes only in the workspace and the session's temp folder,
//!   never to a protected path there (existing or not: Seatbelt rules are
//!   paths), and no folder on the way to one can be moved; reads everywhere
//!   but the denied paths. A `.git` that a command makes stays when it can't
//!   start anything (`repositories.rs`).
//! - **Network:** outbound only to the proxy's port on loopback, or to all of
//!   this computer when the owner said so; Unix sockets in the temp folder.
//! - **Process lifetime:** the command leads its own process group, killed when
//!   it ends, times out or is dropped (`posix.rs`), and when Regent dies
//!   ([`start`]). Programs that left the group are ended by the sandbox they
//!   are in (`inside.rs`). What a killed Regent left is cleared up by `sweep`.
//!
//! [`profile`] and [`start`] compile everywhere, so every OS tests them.

mod limits;
pub mod profile;
mod rules;
pub mod start;

#[cfg(target_os = "macos")]
mod inside;
#[cfg(any(test, target_os = "macos"))]
mod leftovers;
#[cfg(any(test, target_os = "macos"))]
mod repositories;
#[cfg(target_os = "macos")]
mod seatbelt;

#[cfg(target_os = "macos")]
pub use seatbelt::{Seatbelt, sweep};

//! The macOS native tier (SPEC §H, Task 2): each command runs under
//! `sandbox-exec` with a Seatbelt profile made for its session.
//!
//! - **Files:** writes only in the workspace and the turn temp dir, never to
//!   a protected path there (existing or not: Seatbelt rules are paths);
//!   reads everywhere but the denied paths.
//! - **Network:** outbound only to the proxy's port on loopback; every
//!   other address, and every Unix socket, is denied.
//! - **Process lifetime:** the command leads its own process group, killed
//!   when it ends, times out or is dropped (`posix.rs`).
//!
//! [`profile`] compiles everywhere, so every OS tests it.

pub mod profile;

#[cfg(target_os = "macos")]
mod seatbelt;

#[cfg(target_os = "macos")]
pub use seatbelt::Seatbelt;

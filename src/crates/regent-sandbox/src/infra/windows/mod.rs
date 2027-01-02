//! The Windows default tier: no admin, works on Home (SPEC §H, Task 4).
//!
//! - **Files:** each command runs under a copy of Regent's own token that is
//!   write-restricted to a fresh synthetic SID (plus `Everyone`, as in
//!   OpenAI's public Codex design, without its logon SID). Only the
//!   workspace and the turn temp dir grant that SID, so a write anywhere else
//!   is refused. Privileges are dropped and the Administrators and Hyper-V
//!   Administrators groups are deny-only.
//! - **Screen:** commands run on a desktop of their own in another window
//!   station (`desktop.rs`), never the owner's.
//! - **Process lifetime:** each command gets its own Job Object (kill on
//!   close, memory and process caps); the tree dies when the command ends,
//!   times out, or its future is dropped, and when Regent dies.
//! - **Network:** not enforced. See [`spec::NETWORK_CEILING`]; the proxy is
//!   forced only through environment variables.
//!
//! - **VM tier** (`vm_*.rs`): a Host Compute Service utility VM per session,
//!   no admin, no network card; see [`vm_doc`] and `vm_hcs.rs`.
//!
//! Only [`spec`] and [`vm_doc`] (the pure builders) compile off Windows, so
//! every OS tests them.

pub mod spec;
pub mod vm_doc;

#[cfg(windows)]
mod acl;
#[cfg(windows)]
mod apart;
#[cfg(windows)]
mod desktop;
#[cfg(windows)]
mod guard;
#[cfg(windows)]
mod job;
#[cfg(windows)]
mod jobserver;
#[cfg(windows)]
mod journal;
#[cfg(windows)]
mod lockfile;
#[cfg(windows)]
mod own_rights;
#[cfg(windows)]
mod program_files;
#[cfg(windows)]
mod program_parts;
#[cfg(windows)]
mod programs;
#[cfg(windows)]
mod protect;
#[cfg(windows)]
mod restore;
#[cfg(windows)]
mod restore_git;
#[cfg(windows)]
mod restricted;
#[cfg(windows)]
mod screens;
#[cfg(windows)]
mod security;
#[cfg(windows)]
mod spawn;
#[cfg(windows)]
mod store;
#[cfg(windows)]
mod sys;
#[cfg(windows)]
mod token;
#[cfg(windows)]
mod tree;
#[cfg(windows)]
mod vm_api;
#[cfg(windows)]
mod vm_bridge;
#[cfg(windows)]
mod vm_disk;
#[cfg(windows)]
mod vm_grants;
#[cfg(windows)]
mod vm_hcs;
#[cfg(windows)]
mod vm_image;
#[cfg(windows)]
mod vm_install;
#[cfg(windows)]
mod vm_remove;
#[cfg(windows)]
mod vm_session;
#[cfg(windows)]
mod vm_socket;
#[cfg(windows)]
mod vm_vhd;
#[cfg(windows)]
mod walk;
#[cfg(windows)]
mod watch;

#[cfg(windows)]
pub use restricted::Restricted;
#[cfg(windows)]
pub use tree::KillTree;
#[cfg(windows)]
pub use vm_hcs::HcsHost;
#[cfg(windows)]
pub use vm_image::{BOOT_FILES, BootFile};
#[cfg(windows)]
pub use vm_session::HcsSession;

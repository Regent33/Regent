//! Part H: the sandbox every command runs in. This crate holds the rules that
//! do not depend on an operating system: the policy read from `config.yaml`,
//! the choice between the VM tier, the native tier and a refusal, the shape of
//! the VM tier, and the allow-only proxy that all network traffic goes through.
//!
//! The platform implementations share the same policy and command interface.

pub mod domain;
pub mod infra;

pub use domain::allowlist::Allowlist;
pub use domain::defaults::PROTECTED_IN_WRITABLE;
pub use domain::policy::{Policy, Resolved, Roots};
pub use domain::run::{CommandOutput, SandboxError, Wrap};
pub use domain::tier::{NativeStatus, OwnerSetting, Refusal, SessionTrust, Tier, pick};
pub use domain::vm::{Frame, RemoveReport, Stream, VmHost, VmSession, VmSpec, VmStatus};
#[cfg(target_os = "linux")]
pub use infra::linux::Bubblewrap;
pub use infra::linux::argv::LINUX_LIMITS;
#[cfg(target_os = "linux")]
pub use infra::linux::argv::LINUX_LIMITS as NATIVE_LIMITS;
#[cfg(target_os = "macos")]
pub use infra::macos::Seatbelt;
pub use infra::macos::profile::MACOS_LIMITS;
#[cfg(target_os = "macos")]
pub use infra::macos::profile::MACOS_LIMITS as NATIVE_LIMITS;
pub use infra::proxy::{BlockedRequest, Proxy};
pub use infra::serving::serving;
pub use infra::windows::spec::JobLimits;
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub use infra::windows::spec::{NATIVE_LIMITS, NETWORK_CEILING};
#[cfg(target_os = "linux")]
pub const NETWORK_CEILING: &str =
    "Bubblewrap isolates the network. The bridge connects only to Regent's allow-only proxy.";
#[cfg(target_os = "macos")]
pub const NETWORK_CEILING: &str =
    "Seatbelt limits outbound connections to Regent's local allow-only proxy.";
#[cfg(unix)]
pub use infra::posix::KillTree;
#[cfg(windows)]
pub use infra::windows::{BOOT_FILES, BootFile, HcsHost, HcsSession, KillTree, Restricted};

//! Select the platform sandbox. If it cannot start, refuse the command.

#[cfg(target_os = "linux")]
use regent_sandbox::Bubblewrap as SystemSandbox;
#[cfg(target_os = "macos")]
use regent_sandbox::Seatbelt as SystemSandbox;
use regent_sandbox::{NativeStatus, Resolved, SandboxError, Wrap};
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

/// One OS's native sandbox. Every method but `status` blocks: call them on a
/// blocking thread.
pub trait NativeTier: Sync {
    /// Ready, or missing with the install hint (no `bwrap`, no `sandbox-exec`).
    fn status(&self) -> NativeStatus;
    /// A sandbox over `resolved`, its network pointed at `proxy`.
    fn wrap(&self, resolved: &Resolved, proxy: SocketAddr) -> Result<Arc<dyn Wrap>, SandboxError>;
    /// Clears what sandboxes that died without dropping left behind; how many.
    fn sweep(&self, _regent_home: &Path) -> Result<usize, SandboxError> {
        Ok(0)
    }
    /// Takes the "no read from sandboxes" labels off the denied paths.
    fn unlabel(&self, _resolved: &Resolved) -> Result<(), SandboxError> {
        Ok(())
    }
    /// Whether any denied path wears that label; `None`: this tier has none.
    fn labelled(&self, _resolved: &Resolved) -> Option<bool> {
        None
    }
}

/// This OS's native tier, if this build has one.
#[must_use]
pub fn native_tier() -> Option<&'static dyn NativeTier> {
    #[cfg(windows)]
    return Some(&Windows);
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    return Some(&Posix);
    #[allow(unreachable_code)]
    None
}

/// What [`native_tier`] reports, or why there is none.
#[must_use]
pub fn native_here() -> NativeStatus {
    native_tier().map_or_else(
        || {
            NativeStatus::Missing(
                "this build has no native sandbox for this OS. The owner can turn the sandbox off for their own \
                 sessions in Settings, Safety, or with `regent config set sandbox.enabled false`."
                    .to_owned(),
            )
        },
        NativeTier::status,
    )
}

/// The no-admin Windows tier: a restricted token, a Job Object, folder grants.
#[cfg(windows)]
struct Windows;

#[cfg(windows)]
impl NativeTier for Windows {
    fn status(&self) -> NativeStatus {
        NativeStatus::Ready
    }

    fn wrap(&self, resolved: &Resolved, proxy: SocketAddr) -> Result<Arc<dyn Wrap>, SandboxError> {
        let env = std::env::vars();
        Ok(Arc::new(regent_sandbox::Restricted::new(
            resolved, proxy, env,
        )?))
    }

    fn sweep(&self, regent_home: &Path) -> Result<usize, SandboxError> {
        regent_sandbox::Restricted::sweep(regent_home)
    }

    fn unlabel(&self, resolved: &Resolved) -> Result<(), SandboxError> {
        regent_sandbox::Restricted::unlabel(resolved)
    }

    fn labelled(&self, resolved: &Resolved) -> Option<bool> {
        let paths = [
            resolved.denied_reads(),
            resolved.listable(),
            resolved.once_closed(),
        ]
        .concat();
        Some(super::labels::any_labelled(&paths))
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
struct Posix;

#[cfg(any(target_os = "linux", target_os = "macos"))]
impl NativeTier for Posix {
    fn status(&self) -> NativeStatus {
        SystemSandbox::status()
    }

    fn wrap(&self, resolved: &Resolved, proxy: SocketAddr) -> Result<Arc<dyn Wrap>, SandboxError> {
        Ok(Arc::new(SystemSandbox::new(
            resolved,
            proxy,
            std::env::vars(),
        )?))
    }

    fn sweep(&self, regent_home: &Path) -> Result<usize, SandboxError> {
        #[cfg(target_os = "linux")]
        use regent_sandbox::infra::linux::sweep;
        #[cfg(target_os = "macos")]
        use regent_sandbox::infra::macos::sweep;
        Ok(sweep(regent_home))
    }
}

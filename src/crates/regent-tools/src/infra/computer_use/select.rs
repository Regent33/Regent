//! Which backend `computer_use` drives.

use super::{ComputerBackend, CuaBackend, PowerShellBackend, cua};
use std::sync::Arc;

/// The configured backend. **CUA by default** (drives the cross-platform
/// `cua-driver`, the same driver Hermes uses); `REGENT_COMPUTER_USE_BACKEND=powershell`
/// selects the native-Windows fallback. With no explicit choice, a Windows
/// host without `cua-driver` on PATH falls back to PowerShell automatically —
/// a screenshot should never fail just because an optional driver is absent.
#[must_use]
pub fn default_backend() -> Arc<dyn ComputerBackend> {
    match std::env::var("REGENT_COMPUTER_USE_BACKEND").as_deref() {
        Ok("powershell") => Arc::new(PowerShellBackend::default()),
        Ok(_) => Arc::new(CuaBackend),
        Err(_) if cfg!(windows) && !on_path(&cua::driver_cmd()) => {
            Arc::new(PowerShellBackend::default())
        }
        Err(_) => Arc::new(CuaBackend),
    }
}

/// Whether `cmd`, a full path or a name, is there to start.
pub(super) fn on_path(cmd: &str) -> bool {
    regent_kernel::helper::find(cmd).is_some()
}

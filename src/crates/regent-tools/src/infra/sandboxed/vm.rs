//! Production VM routing. Only an explicitly installed image may become
//! ready. Never use a bare directory or an unverified boot file as a signal.
use super::{SandboxHost, VmStatus};
#[cfg(windows)]
use regent_sandbox::HcsHost;
use regent_sandbox::{Policy, Roots, domain::paths};

impl SandboxHost {
    #[must_use]
    pub fn vm_status(&self) -> VmStatus {
        if let Some(host) = &self.vm {
            return host.status();
        }
        #[cfg(windows)]
        if self.regent_home.join("sandbox/vm").exists() {
            return HcsHost::inspect(&self.regent_home);
        }
        VmStatus::NotSetUp
    }

    pub async fn vm_status_async(&self) -> VmStatus {
        #[cfg(windows)]
        if self.vm.is_none() && self.regent_home.join("sandbox/vm").exists() {
            let home = self.regent_home.clone();
            return tokio::task::spawn_blocking(move || HcsHost::inspect(&home))
                .await
                .unwrap_or_else(|e| VmStatus::Unavailable(e.to_string()));
        }
        self.vm
            .as_ref()
            .map_or(VmStatus::NotSetUp, |vm| vm.status())
    }

    #[cfg(windows)]
    #[must_use]
    pub fn vm_installed(&self) -> bool {
        HcsHost::installed(&self.regent_home)
    }

    #[cfg(windows)]
    pub async fn setup_vm(&self, source: std::path::PathBuf) -> Result<(), String> {
        let home = self.regent_home.clone();
        tokio::task::spawn_blocking(move || HcsHost::setup(&home, &source))
            .await
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())?;
        self.invalidate_vm();
        Ok(())
    }

    #[cfg(windows)]
    pub async fn remove_vm(&self) -> Result<Vec<String>, String> {
        let home = self.regent_home.clone();
        let result = tokio::task::spawn_blocking(move || HcsHost::uninstall(&home))
            .await
            .map_err(|e| e.to_string())?;
        self.invalidate_vm();
        result.map(|r| r.removed).map_err(|e| e.to_string())
    }

    #[cfg(windows)]
    fn invalidate_vm(&self) {
        super::lock(&self.state).generation += 1;
        super::lock(&self.slots).clear();
    }
}

/// A Plan 9 share exposes a whole tree. Refuse overlaps with additional
/// owner exclusions even when the excluded file does not exist yet.
pub(super) fn validate(policy: &Policy, roots: &Roots) -> Result<(), String> {
    let share = paths::resolve_root(&roots.workspace);
    for entry in &policy.deny_read {
        let path = entry
            .strip_prefix("~")
            .map_or_else(|_| entry.clone(), |p| roots.home.join(p));
        let denied = paths::forms(&path).ok_or("a denied path could not be resolved safely")?;
        if denied
            .iter()
            .any(|d| paths::within(&share, d) || paths::within(d, &share))
        {
            return Err("a VM share overlaps a denied path".into());
        }
    }
    Ok(())
}

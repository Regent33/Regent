//! Each session's sandbox: picked, built, reused, rebuilt and let go.

use super::{Sandbox, SandboxHost, lock, sandbox};
use regent_sandbox::{Allowlist, Policy, Proxy, Roots, SessionTrust, Tier, VmStatus, pick};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// One session's sandbox, built under its own lock so two parallel commands
/// of a session never build two.
#[derive(Default)]
pub(super) struct Slot {
    current: tokio::sync::Mutex<Option<Arc<Sandbox>>>,
    used: Mutex<Option<Instant>>,
}

impl SandboxHost {
    /// Session `key`'s sandbox for `workspace`, built if it has none or the
    /// one it has is stale. `Ok(None)`: run on the host (only the owner's
    /// own sessions, with the sandbox switched off). `Err`: refused, with why.
    pub async fn sandbox(
        &self,
        key: &str,
        trust: SessionTrust,
        workspace: &Path,
    ) -> Result<Option<Arc<Sandbox>>, String> {
        let (policy, generation) = {
            let state = lock(&self.state);
            (state.policy.clone(), state.generation)
        };
        let owner = policy.owner_setting();
        let vm_status = self.vm_status_async().await;
        let tier = pick(trust, &vm_status, &self.native, owner).map_err(|r| r.0)?;
        if tier == Tier::Host {
            return Ok(None);
        }
        let slot = Arc::clone(lock(&self.slots).entry(key.to_owned()).or_default());
        *lock(&slot.used) = Some(Instant::now());
        let mut current = slot.current.lock().await;
        if let Some(held) = current.as_ref()
            && held.serves(tier, generation, workspace)
        {
            return Ok(Some(Arc::clone(held)));
        }
        let roots = self.roots(workspace);
        if let Some(why) = policy.resolve(&roots).refusal() {
            return Err(why);
        }
        if tier == Tier::Vm {
            super::vm::validate(&policy, &roots)?;
        }
        let built = match tier {
            Tier::Vm => match self.start_vm(roots.clone(), generation).await {
                Ok(vm) => vm,
                // A broken VM tier goes down a tier, never to the host.
                Err(broken) => {
                    match pick(trust, &VmStatus::Unavailable(broken), &self.native, owner) {
                        Ok(Tier::Native) => self.start_native(policy, roots, generation).await?,
                        Ok(_) => return Err("the VM sandbox failed to start".to_owned()),
                        Err(refusal) => return Err(refusal.0),
                    }
                }
            },
            _ => self.start_native(policy, roots, generation).await?,
        };
        if lock(&self.state).generation != generation {
            return Err("sandbox settings changed during startup, retry the command".into());
        }
        // Held before the old one drops, so the workspace grant never lapses.
        let built = Arc::new(built);
        drop(current.replace(Arc::clone(&built)));
        Ok(Some(built))
    }

    /// Lets go of session `key`'s sandbox (a VM that died mid-session): the
    /// next command picks a tier again.
    pub fn forget(&self, key: &str) {
        lock(&self.slots).remove(key);
    }

    /// Drops the sandboxes of sessions unused for that long or longer. One that
    /// runs a command is in use: the time counts from the command's end.
    pub fn release_idle(&self, native: Duration, vm: Duration) {
        let in_use = |slot: &Arc<Slot>| {
            // Locked, it is being built.
            let Ok(current) = slot.current.try_lock() else {
                return true;
            };
            let idle = match current.as_ref().map(|s| s.tier()) {
                Some(Tier::Vm) => vm,
                _ => native,
            };
            let mut used = lock(&slot.used);
            if current.as_ref().is_some_and(|s| Arc::strong_count(s) > 1) {
                *used = Some(Instant::now());
            }
            used.is_some_and(|t| t.elapsed() < idle)
        };
        lock(&self.slots).retain(|_, slot| in_use(slot));
    }

    async fn proxy(&self) -> Result<Arc<Proxy>, String> {
        let (existing, allow) = {
            let state = lock(&self.state);
            (state.proxy.clone(), state.policy.allow_domains.clone())
        };
        if let Some(proxy) = existing {
            return Ok(proxy);
        }
        let started = Proxy::start(Allowlist::new(&allow))
            .await
            .map_err(|e| format!("the sandbox's network proxy could not start: {e}"))?;
        let mut state = lock(&self.state);
        if state.policy.allow_domains != allow {
            // The allowlist moved while it started: the next command retries.
            return Ok(Arc::new(started));
        }
        Ok(Arc::clone(state.proxy.get_or_insert(Arc::new(started))))
    }

    async fn start_native(
        &self,
        policy: Policy,
        roots: Roots,
        generation: u64,
    ) -> Result<Sandbox, String> {
        let proxy = self.proxy().await?;
        sandbox::native(policy, roots, proxy, generation).await
    }

    async fn start_vm(&self, roots: Roots, generation: u64) -> Result<Sandbox, String> {
        let proxy = self.proxy().await?;
        if let Some(vm) = &self.vm {
            return sandbox::vm(vm.as_ref(), proxy, roots, generation).await;
        }
        #[cfg(windows)]
        {
            let host = regent_sandbox::HcsHost::new(&self.regent_home, proxy.addr());
            sandbox::vm(&host, proxy, roots, generation).await
        }
        #[cfg(not(windows))]
        Err("the VM sandbox is not set up".into())
    }
}

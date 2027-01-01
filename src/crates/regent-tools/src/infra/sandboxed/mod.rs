//! Part H Task 6: the terminal runs in the sandbox by default (SPEC §H).
//!
//! One [`SandboxHost`] per deacon holds the owner's policy (config.yaml
//! `sandbox:`), the allow-only network proxy every sandbox is pointed at, and
//! each session's sandbox. A session's tier is `regent_sandbox::pick`'s, read
//! fresh before every command: the VM tier, then the native one, then a
//! refusal; the bare host only for the owner's own sessions when they switched
//! the sandbox off. A chat-platform session is never run on the host.
//!
//! A session's sandbox is built on its first command, on a blocking thread,
//! and kept: later commands reuse its token and folder grants. It is rebuilt
//! when the policy, the tier or the workspace changes (the new one is held
//! before the old one goes, so the workspace's grant never lapses), and let go
//! once the session sits idle for [`IDLE_RELEASE`]; the drop runs on a
//! blocking thread too.

mod backend;
mod builds;
#[cfg(windows)]
mod labels;
mod native;
mod sandbox;
mod sessions;
mod vm;

pub use backend::SandboxedBackend;
pub use native::{NativeTier, native_here, native_tier};
pub use sandbox::Sandbox;

use regent_sandbox::{
    BlockedRequest, NativeStatus, Policy, Proxy, Refusal, Roots, SessionTrust, Tier, VmHost,
    VmStatus, pick,
};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Duration;

/// How long a session's sandbox is kept after its last command. On Windows a
/// program in the folder starts with the sandbox's low rights while it is held,
/// also when the owner starts it, and then it can't save its settings
/// (measured 2027-01-01; it was half an hour). Taking the folder again costs
/// about 0.1 ms a file.
pub const IDLE_RELEASE: Duration = Duration::from_secs(60);
/// A virtual machine touches nothing of the owner's and takes longer to start.
pub const IDLE_RELEASE_VM: Duration = Duration::from_secs(30 * 60);

pub struct SandboxHost {
    home: PathBuf,
    regent_home: PathBuf,
    native: NativeStatus,
    vm: Option<Arc<dyn VmHost>>,
    state: Mutex<State>,
    slots: Mutex<HashMap<String, Arc<sessions::Slot>>>,
    /// Writes a project down that may build outside (`builds.rs`).
    keep: OnceLock<builds::Keep>,
}

struct State {
    policy: Policy,
    /// Bumped on every policy change: a sandbox built before is rebuilt.
    generation: u64,
    /// Started on first use; replaced when the allowlist changes.
    proxy: Option<Arc<Proxy>>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl SandboxHost {
    /// `home` and `regent_home` are the owner's: the denied paths and the
    /// labels are read from them.
    #[must_use]
    pub fn new(home: PathBuf, regent_home: PathBuf, policy: Policy) -> Self {
        Self {
            home,
            regent_home,
            native: native_here(),
            vm: None,
            state: Mutex::new(State {
                policy,
                generation: 0,
                proxy: None,
            }),
            slots: Mutex::default(),
            keep: OnceLock::new(),
        }
    }

    #[must_use]
    pub fn with_native(mut self, native: NativeStatus) -> Self {
        self.native = native;
        self
    }

    #[must_use]
    pub fn with_vm(mut self, vm: Arc<dyn VmHost>) -> Self {
        self.vm = Some(vm);
        self
    }

    /// The owner's policy changed (config.yaml saved): every session's
    /// sandbox is rebuilt before its next command, and a new allowlist gets a
    /// new proxy.
    pub fn apply(&self, policy: &Policy) {
        let mut state = lock(&self.state);
        if state.policy == *policy {
            return;
        }
        if state.policy.allow_domains != policy.allow_domains {
            state.proxy = None;
        }
        state.policy = policy.clone();
        state.generation += 1;
    }

    #[must_use]
    pub fn policy(&self) -> Policy {
        lock(&self.state).policy.clone()
    }

    #[must_use]
    pub fn native(&self) -> &NativeStatus {
        &self.native
    }

    /// The tier a new command of this kind of session would take now.
    pub fn tier(&self, trust: SessionTrust) -> Result<Tier, Refusal> {
        let owner = lock(&self.state).policy.owner_setting();
        pick(trust, &self.vm_status(), &self.native, owner)
    }

    /// Whether a command of the owner's own chats reaches only the addresses
    /// they allowed.
    #[must_use]
    pub fn holds_the_network(&self) -> bool {
        match self.tier(SessionTrust::Local) {
            Ok(Tier::Vm) => true,
            Ok(Tier::Native) => !cfg!(windows),
            Ok(Tier::Host) | Err(_) => false,
        }
    }

    fn is_regents_own(&self, folder: &Path) -> bool {
        let real = |path: &Path| std::fs::canonicalize(path).ok();
        let own = real(&self.regent_home);
        own.is_none_or(|own| real(folder).is_none_or(|folder| folder.starts_with(own)))
    }

    /// The requests the current proxy refused, oldest first.
    #[must_use]
    pub fn blocked(&self) -> Vec<BlockedRequest> {
        let proxy = lock(&self.state).proxy.clone();
        proxy.map(|p| p.blocked()).unwrap_or_default()
    }

    /// The owner's folders, for `Restricted::sweep` and `unlabel`.
    #[must_use]
    pub fn roots(&self, workspace: &Path) -> Roots {
        Roots {
            home: self.home.clone(),
            regent_home: self.regent_home.clone(),
            workspace: workspace.to_path_buf(),
            turn_tmp: fresh_tmp(),
        }
    }

    /// Clears what sandboxes that died without dropping left (grants,
    /// protected-path snapshots), from every process on this Regent home:
    /// run once at deacon start. How many, or why it couldn't.
    pub async fn sweep(&self) -> Result<usize, String> {
        let Some(tier) = native_tier() else {
            return Ok(0);
        };
        let home = self.regent_home.clone();
        let swept = tokio::task::spawn_blocking(move || {
            let count = tier.sweep(&home)?;
            #[cfg(windows)]
            let count = count + regent_sandbox::HcsHost::sweep(&home)?;
            Ok::<_, regent_sandbox::SandboxError>(count)
        })
        .await;
        swept.map_err(|e| e.to_string())?.map_err(|e| e.to_string())
    }

    /// Takes the "no read from sandboxes" labels off the denied paths (the
    /// owner's button). They come back when a sandbox next starts.
    pub async fn unlabel(&self) -> Result<(), String> {
        let Some(tier) = native_tier() else {
            return Ok(());
        };
        let resolved = self.policy().resolve(&self.roots(&self.home));
        let done = tokio::task::spawn_blocking(move || tier.unlabel(&resolved)).await;
        done.map_err(|e| e.to_string())?.map_err(|e| e.to_string())
    }

    /// Whether the denied paths wear the "no read from sandboxes" label now;
    /// `None` where this OS's tier has no labels.
    pub async fn labelled(&self) -> Option<bool> {
        let tier = native_tier()?;
        let resolved = self.policy().resolve(&self.roots(&self.home));
        let read = tokio::task::spawn_blocking(move || tier.labelled(&resolved)).await;
        read.ok().flatten()
    }
}

/// A new, empty folder for one session's temp files (its `TEMP` and home).
fn fresh_tmp() -> PathBuf {
    let name = uuid::Uuid::new_v4().to_string();
    std::env::temp_dir().join("regent-sandbox").join(name)
}

/// The session a backend serves: its id once the session has one.
fn session_key(cell: &OnceLock<String>, own: &str) -> String {
    cell.get().map_or_else(|| own.to_owned(), Clone::clone)
}

#[cfg(test)]
#[path = "../tests/sandboxed.rs"]
mod tests;

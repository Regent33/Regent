//! One session's sandbox: the native tier's restricted token or a VM, its
//! temp folder, and what each command's result tells the model about it.

use async_trait::async_trait;
use regent_sandbox::{
    CommandOutput, NATIVE_LIMITS, NETWORK_CEILING, NativeStatus, Policy, Proxy, Roots,
    SandboxError, Tier, VmHost, VmSession, VmSpec, Wrap,
};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime};

/// Said with every VM-tier result, as `NATIVE_LIMITS` is for the native tier.
const VM_NOTE: &str = "This command ran in Regent's Linux VM sandbox: only the workspace (at \
    /work, read-only) is shared. Its private /tmp is disposable. It reaches the network only through the \
    allow-only proxy. Windows and macOS programs don't run there.";

/// ponytail: one size for every session's VM; a setting when a build needs more.
const VM_MEMORY_MB: u32 = 2048;
const VM_CPUS: u8 = 2;

pub struct Sandbox {
    tier: Tier,
    generation: u64,
    workspace: PathBuf,
    tmp: PathBuf,
    /// `None` only while dropping.
    wrap: Option<Arc<dyn Wrap>>,
    /// The proxy its commands are pointed at, for the blocked log.
    proxy: Option<Arc<Proxy>>,
    /// Whether the network ceiling was said in this session yet.
    told: AtomicBool,
}

impl Sandbox {
    #[must_use]
    pub fn tier(&self) -> Tier {
        self.tier
    }

    pub(super) fn serves(&self, tier: Tier, generation: u64, workspace: &Path) -> bool {
        self.tier == tier && self.generation == generation && self.workspace == workspace
    }

    /// The names the proxy refused since then.
    pub(super) fn refused(&self, since: SystemTime) -> Vec<String> {
        let all = self.proxy.iter().flat_map(|p| p.blocked());
        all.filter(|b| b.at >= since).map(|b| b.host).collect()
    }

    /// What the model is told with a result: how the command was sandboxed,
    /// the network ceiling (the first time, and whenever something was
    /// refused) and what the proxy refused since `since`.
    pub fn note(&self, since: SystemTime) -> String {
        let blocked = self.refused(since);
        let mut note = match self.tier {
            Tier::Vm => VM_NOTE.to_owned(),
            _ => NATIVE_LIMITS.to_owned(),
        };
        let first = !self.told.swap(true, Ordering::Relaxed);
        if self.tier == Tier::Native && (first || !blocked.is_empty()) {
            note = format!("{note}\n\n{NETWORK_CEILING}");
        }
        if !blocked.is_empty() {
            note += &format!(
                "\n\nThe network proxy refused {}: only the domains the owner allows in \
                 Settings, Safety are reachable.",
                blocked.join(", ")
            );
        }
        note
    }
}

#[async_trait]
impl Wrap for Sandbox {
    async fn run(
        &self,
        cmd: &str,
        cwd: &Path,
        timeout: Duration,
    ) -> Result<CommandOutput, SandboxError> {
        let wrap = self.wrap.as_ref().ok_or_else(|| {
            SandboxError::Unavailable("the session's sandbox was let go".to_owned())
        })?;
        wrap.run(cmd, cwd, timeout).await
    }
}

impl Drop for Sandbox {
    /// Revoking the grants walks the workspace: on a blocking thread, then
    /// the temp folder goes.
    fn drop(&mut self) {
        let wrap = self.wrap.take();
        let tmp = std::mem::take(&mut self.tmp);
        let release = move || {
            drop(wrap);
            if !tmp.as_os_str().is_empty() {
                super::temp::remove(&tmp);
            }
        };
        match tokio::runtime::Handle::try_current() {
            Ok(runtime) => drop(runtime.spawn_blocking(release)),
            Err(_) => release(),
        }
    }
}

fn made(
    tier: Tier,
    roots: Roots,
    generation: u64,
    wrap: Arc<dyn Wrap>,
    proxy: Option<Arc<Proxy>>,
) -> Sandbox {
    Sandbox {
        tier,
        generation,
        workspace: roots.workspace,
        tmp: if tier == Tier::Vm {
            PathBuf::new()
        } else {
            roots.turn_tmp
        },
        wrap: Some(wrap),
        proxy,
        told: AtomicBool::new(false),
    }
}

/// The native tier, built on a blocking thread (a first grant walks the
/// whole workspace).
pub(super) async fn native(
    policy: Policy,
    roots: Roots,
    proxy: Arc<Proxy>,
    generation: u64,
) -> Result<Sandbox, String> {
    let addr = proxy.addr();
    let build = move || {
        super::temp::make_private(&roots.turn_tmp)
            .map_err(|e| format!("the sandbox's temp folder could not be made: {e}"))?;
        super::backend::hand_over_identity(&roots.home, &roots.turn_tmp);
        let Some(tier) = super::native_tier() else {
            return Err(match super::native_here() {
                NativeStatus::Missing(hint) => hint,
                NativeStatus::Ready => "no native sandbox in this build".to_owned(),
            });
        };
        let wrap = (tier.wrap(&policy.resolve(&roots), addr)).map_err(|e| e.to_string())?;
        Ok::<_, String>((roots, wrap))
    };
    let (roots, wrap) = tokio::task::spawn_blocking(build)
        .await
        .map_err(|e| format!("the sandbox build thread failed: {e}"))??;
    Ok(made(Tier::Native, roots, generation, wrap, Some(proxy)))
}

/// A VM of the session's own, sharing the workspace and its temp folder.
pub(super) async fn vm(
    host: &dyn VmHost,
    proxy: Arc<Proxy>,
    roots: Roots,
    generation: u64,
) -> Result<Sandbox, String> {
    let spec = VmSpec {
        workspace: roots.workspace.clone(),
        memory_mb: VM_MEMORY_MB,
        cpus: VM_CPUS,
        workspace_read_only: true,
    };
    let session = host.start(&spec).await.map_err(|e| e.to_string())?;
    let wrap = Arc::new(InVm {
        session,
        workspace: roots.workspace.clone(),
    });
    Ok(made(Tier::Vm, roots, generation, wrap, Some(proxy)))
}

/// A VM session behind [`Wrap`]: a host folder in the workspace becomes the
/// same folder under the guest's `/work`.
struct InVm {
    session: Box<dyn VmSession>,
    workspace: PathBuf,
}

#[async_trait]
impl Wrap for InVm {
    async fn run(
        &self,
        cmd: &str,
        cwd: &Path,
        timeout: Duration,
    ) -> Result<CommandOutput, SandboxError> {
        self.session
            .run(cmd, &guest_dir(&self.workspace, cwd), timeout)
            .await
    }
}

/// `cwd` under the guest's `/work`, or `/work` itself when it lies outside.
pub(super) fn guest_dir(workspace: &Path, cwd: &Path) -> String {
    let rel = cwd.strip_prefix(workspace).unwrap_or(Path::new(""));
    let parts: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    if parts.is_empty() {
        "/work".to_owned()
    } else {
        format!("/work/{}", parts.join("/"))
    }
}

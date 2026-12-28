//! `Bubblewrap`: the Linux native tier behind [`Wrap`]. Build one per turn
//! (it finds bwrap and the bridge, and checks once per process that bwrap
//! can make a sandbox here); each `run` reads the mounts from the disk,
//! opens the host end of the bridge and starts bwrap.

use super::argv::{self, INSTALL_HINT, ISOLATION};
use super::mounts::{Watch, plan};
use super::seccomp::NATIVE;
use crate::domain::policy::Resolved;
use crate::domain::run::{CommandOutput, SandboxError, Wrap};
use crate::domain::tier::NativeStatus;
use crate::infra::{env::posix_env, posix};
use async_trait::async_trait;
use std::ffi::OsStr;
use std::fs::DirBuilder;
use std::net::SocketAddr;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tokio::net::{TcpStream, UnixListener};
use tokio::process::Command;
use tokio::task::{JoinHandle, JoinSet};

/// The bridge's file name, beside Regent's own binaries.
pub const BRIDGE: &str = "regent-sandbox-bridge";

pub struct Bubblewrap {
    bwrap: PathBuf,
    bridge: PathBuf,
    env: Vec<(String, String)>,
    proxy: SocketAddr,
    writable: Vec<PathBuf>,
    denied: Vec<PathBuf>,
    protected: Vec<PathBuf>,
    regent_home: PathBuf,
}

impl Bubblewrap {
    /// Ready, or missing with the reason and the fix: what `new` checks
    /// before it builds anything. Blocking, as `new` is.
    pub fn status() -> NativeStatus {
        tools(&[]).map_or_else(NativeStatus::Missing, |_| NativeStatus::Ready)
    }

    /// Refuses, with the reason and the fix, when the policy's folders are
    /// unsafe, the CPU has no seccomp filter here, bwrap is missing or can't
    /// make a sandbox, or the bridge isn't installed. Only allowlisted names
    /// of `env` reach a command ([`posix_env`]).
    ///
    /// Blocking: the first build in a process runs bwrap once. Call it on a
    /// blocking thread (`spawn_blocking`).
    pub fn new(
        policy: &Resolved,
        proxy: SocketAddr,
        env: impl IntoIterator<Item = (String, String)>,
    ) -> Result<Self, SandboxError> {
        if let Some(why) = policy.refusal() {
            return Err(SandboxError::Refused(why));
        }
        let (bwrap, bridge) = tools(policy.writable()).map_err(SandboxError::Unavailable)?;
        Ok(Self {
            bwrap,
            bridge,
            env: posix_env(env, proxy, policy.turn_tmp()),
            proxy,
            writable: policy.writable().to_vec(),
            denied: policy.denied_reads().to_vec(),
            protected: policy.protected().to_vec(),
            regent_home: policy.regent_home().to_path_buf(),
        })
    }
}

/// bwrap and the bridge, once bwrap is known to make a sandbox here.
fn tools(writable: &[PathBuf]) -> Result<(PathBuf, PathBuf), String> {
    if NATIVE.is_none() {
        return Err(
            "the Linux sandbox blocks Unix sockets with a seccomp filter written for \
                    x86-64 and ARM64 only, so it won't run on this CPU. Switch the sandbox off \
                    for your own sessions in Settings, Safety, \
                    or with `regent config set sandbox.enabled false`."
                .into(),
        );
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    let bwrap = find(&path, "bwrap").ok_or(INSTALL_HINT)?;
    let bwrap = super::helper::resolve(&bwrap, writable)?;
    let bridge = super::helper::resolve(&bridge()?, writable)?;
    probe(&bwrap)?;
    Ok((bwrap, bridge))
}

/// `name` in an absolute folder on `path`: a relative entry would be looked
/// up from wherever Regent happens to run.
fn find(path: &OsStr, name: &str) -> Option<PathBuf> {
    let dirs = std::env::split_paths(path).filter(|d| d.is_absolute());
    dirs.map(|d| d.join(name)).find(|p| p.is_file())
}

/// Beside Regent's binary; or where cargo keeps binaries when Regent is a
/// test, in `target/*/deps` or (newer cargo) `target/*/build/*/*/out`.
fn bridge() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = exe.parent().unwrap_or(Path::new("/"));
    let built = dir.ancestors().nth(3).filter(|_| dir.ends_with("out"));
    let dev = match built.filter(|d| d.ends_with("build")) {
        Some(build) => build.parent(),
        None => dir.parent().filter(|_| dir.ends_with("deps")),
    };
    let found = [Some(dir), dev].into_iter().flatten();
    found.map(|d| d.join(BRIDGE)).find(|p| p.is_file()).ok_or_else(|| {
        format!(
            "Regent's sandbox network helper ({BRIDGE}) is missing beside {}. Reinstall Regent, \
             or switch the sandbox off for your own sessions in Settings, Safety, \
             or with `regent config set sandbox.enabled false`.",
            exe.display()
        )
    })
}

/// Runs bwrap once with the real isolation: user namespaces can be off, or
/// held back (AppArmor on Ubuntu 23.10 and later), and that shows only here.
fn probe(bwrap: &Path) -> Result<(), String> {
    static RESULT: OnceLock<Result<(), String>> = OnceLock::new();
    let run = || {
        let out = std::process::Command::new(bwrap)
            .args(ISOLATION)
            .args(["/bin/sh", "-c", ":"])
            .env_clear()
            .stdin(Stdio::null())
            .output();
        match out {
            Ok(o) if o.status.success() => Ok(()),
            Ok(o) => Err(String::from_utf8_lossy(&o.stderr).trim().to_string()),
            Err(e) => Err(e.to_string()),
        }
    };
    let why = |e: &String| {
        format!(
            "bubblewrap is installed ({}) but can't make a sandbox here: {e}. It needs \
             unprivileged user namespaces: the kernel must allow them \
             (kernel.unprivileged_userns_clone, user.max_user_namespaces), and on Ubuntu 23.10 \
             and later AppArmor must let bwrap use them \
             (kernel.apparmor_restrict_unprivileged_userns). Or switch the sandbox off for your \
             own sessions in Settings, Safety, \
             or with `regent config set sandbox.enabled false`.",
            bwrap.display()
        )
    };
    RESULT.get_or_init(run).as_ref().map(|_| ()).map_err(why)
}

/// The host end of the bridge for one command: a Unix socket in
/// `$REGENT_HOME/sandbox` (a folder only the owner can open), each
/// connection to it piped to the proxy. Closed and removed on drop.
struct HostEnd {
    path: PathBuf,
    task: JoinHandle<()>,
}

impl HostEnd {
    fn open(regent_home: &Path, proxy: SocketAddr) -> std::io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = regent_home.join("sandbox");
        DirBuilder::new().recursive(true).mode(0o700).create(&dir)?;
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = dir.join(format!("net-{}-{n}.sock", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let listener = UnixListener::bind(&path)?;
        let task = tokio::spawn(async move {
            // Dropped with the task, which aborts every open pipe.
            let mut pipes = JoinSet::new();
            while let Ok((mut inside, _)) = listener.accept().await {
                pipes.spawn(async move {
                    if let Ok(mut proxy) = TcpStream::connect(proxy).await {
                        let _ = tokio::io::copy_bidirectional(&mut inside, &mut proxy).await;
                    }
                });
                while pipes.try_join_next().is_some() {}
            }
        });
        Ok(Self { path, task })
    }
}

impl Drop for HostEnd {
    fn drop(&mut self) {
        self.task.abort();
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Moves away what the command planted, also when its future is dropped.
struct Sweep<'a> {
    watch: Option<Watch>,
    regent_home: &'a Path,
}

impl Sweep<'_> {
    fn finish(&mut self) -> String {
        let watch = self.watch.take();
        watch.map(|w| w.sweep(self.regent_home)).unwrap_or_default()
    }
}

impl Drop for Sweep<'_> {
    fn drop(&mut self) {
        self.finish();
    }
}

#[async_trait]
impl Wrap for Bubblewrap {
    async fn run(
        &self,
        cmd: &str,
        cwd: &Path,
        timeout: Duration,
    ) -> Result<CommandOutput, SandboxError> {
        let (mounts, watch) = plan(&self.writable, &self.denied, &self.protected);
        // Declared before the command, so it drops after its tree is dead.
        let mut sweep = Sweep {
            watch: Some(watch),
            regent_home: &self.regent_home,
        };
        let host = HostEnd::open(&self.regent_home, self.proxy).map_err(|e| {
            SandboxError::Unavailable(format!(
                "the Linux sandbox could not open its network bridge: {e}"
            ))
        })?;
        let port = self.proxy.port();
        let args = argv::args(&mounts, &self.bridge, &host.path, port, cwd, cmd);
        let mut bwrap = Command::new(&self.bwrap);
        // stdin: the bridge ends the sandbox when this pipe closes, so the
        // tree dies with Regent too.
        (bwrap.args(args).env_clear().envs(self.env.iter().cloned())).stdin(Stdio::piped());
        let mut out = posix::run(bwrap, timeout).await?;
        drop(host);
        out.stderr.extend(sweep.finish().bytes());
        Ok(out)
    }
}

//! One session's VM: commands go out as `Run` frames and come back as
//! `Output`/`Exit`. A timeout or a dropped command sends `Kill`, which ends
//! the command's whole process tree in the guest.
//!
//! The session holds one VM id and its file grants from start to `release`
//! (or drop). `stop` (60 s idle, the owner's call) ends the VM but keeps the
//! grants, and the next `run` starts the same id again without a walk; a VM
//! that died on its own is started again the same way.

#[path = "vm_lifecycle.rs"]
mod vm_lifecycle;

use self::vm_lifecycle::{Activity, Lifecycle};
use super::vm_api::System;
use super::vm_bridge::Bridge;
use super::vm_doc::guest_env;
use super::vm_hcs::{boot_vm, revoke_session};
use super::vm_socket::HvSocket;
use crate::domain::run::{CommandOutput, SandboxError};
use crate::domain::vm::{Frame, Stream, VmSession, VmSpec};
use async_trait::async_trait;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tokio::runtime::Handle;
use tokio::time::{Instant, sleep_until};

/// How long a killed command has to report its exit before `run` returns.
const KILL_GRACE: Duration = Duration::from_secs(5);

const IDLE_STOP: Duration = Duration::from_secs(60);

pub struct HcsSession(Arc<Inner>);

struct Running {
    system: System,
    bridge: Arc<Bridge>,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.bridge.close();
        if let Err(e) = self.system.terminate() {
            tracing::warn!("VM termination failed, closing the handle: {e}");
        }
    }
}

struct Inner {
    id: String,
    home: PathBuf,
    spec: VmSpec,
    proxy: SocketAddr,
    rt: Handle,
    vm: Arc<Lifecycle<Running>>,
    next: AtomicU64,
}

impl HcsSession {
    pub(super) fn new(
        id: String,
        home: PathBuf,
        spec: VmSpec,
        system: System,
        channel: HvSocket,
        proxy: SocketAddr,
        rt: Handle,
    ) -> Self {
        let bridge = Arc::new(Bridge::start(channel, proxy, rt.clone()));
        Self(Arc::new(Inner {
            id,
            home,
            spec,
            proxy,
            vm: Lifecycle::new(Running { system, bridge }, &rt, IDLE_STOP),
            rt,
            next: AtomicU64::new(1),
        }))
    }

    /// The VM's compute-system id (also its `RuntimeId`), the same across
    /// every restart of this session.
    pub fn id(&self) -> &str {
        &self.0.id
    }
}

impl Inner {
    /// The state lock stays on the blocking thread until the VM is installed,
    /// even if the requesting command is cancelled mid-boot.
    fn ensure(&self) -> Result<(Arc<Bridge>, Activity), SandboxError> {
        self.vm.acquire(|running| {
            if let Some(vm) = running.as_ref().filter(|r| !r.bridge.closed()) {
                return Ok(vm.bridge.clone());
            }
            *running = None;
            let (system, channel) = boot_vm(&self.home, &self.id, &self.spec)?;
            let bridge = Arc::new(Bridge::start(channel, self.proxy, self.rt.clone()));
            *running = Some(Running {
                system,
                bridge: bridge.clone(),
            });
            Ok(bridge)
        })
    }

    fn release_now(&self) {
        self.vm.release(|| revoke_session(&self.home, &self.id));
    }
}

/// Sends `Kill` if the command's future is dropped before its exit.
struct KillOnDrop<'a> {
    bridge: &'a Bridge,
    id: u64,
    armed: bool,
}

impl Drop for KillOnDrop<'_> {
    fn drop(&mut self) {
        if self.armed {
            self.bridge.send(&Frame::Kill { id: self.id });
        }
        self.bridge.unsubscribe(self.id);
    }
}

#[async_trait]
impl VmSession for HcsSession {
    async fn run(
        &self,
        cmd: &str,
        cwd: &str,
        timeout: Duration,
    ) -> Result<CommandOutput, SandboxError> {
        let inner = self.0.clone();
        let (bridge, _activity) = tokio::task::spawn_blocking(move || inner.ensure())
            .await
            .map_err(|e| SandboxError::Channel(e.to_string()))??;
        let id = self.0.next.fetch_add(1, Ordering::Relaxed);
        let gone = || SandboxError::Channel("the VM's guest went away".into());
        let mut frames = bridge.subscribe(id).ok_or_else(gone)?;
        let mut guard = KillOnDrop {
            bridge: &bridge,
            id,
            armed: true,
        };
        bridge.send(&Frame::Run {
            id,
            cmd: cmd.to_string(),
            cwd: cwd.to_string(),
            env: guest_env(),
            timeout_ms: timeout.as_millis() as u64,
        });
        let mut out = CommandOutput::default();
        let mut deadline = Instant::now() + timeout;
        loop {
            tokio::select! {
                frame = frames.recv() => match frame {
                    Some(Frame::Output { stream: Stream::Stdout, bytes, .. }) => out.stdout.extend(bytes),
                    Some(Frame::Output { stream: Stream::Stderr, bytes, .. }) => out.stderr.extend(bytes),
                    Some(Frame::Exit { code, .. }) => {
                        out.code = (!out.timed_out).then_some(code);
                        break;
                    }
                    Some(_) => {}
                    None => return Err(gone()),
                },
                _ = sleep_until(deadline) => {
                    if out.timed_out {
                        break;
                    }
                    out.timed_out = true;
                    bridge.send(&Frame::Kill { id });
                    deadline = Instant::now() + KILL_GRACE;
                }
            }
        }
        guard.armed = false;
        Ok(out)
    }

    async fn stop(&self) {
        let inner = self.0.clone();
        let _ = tokio::task::spawn_blocking(move || inner.vm.stop()).await;
    }

    async fn release(&self) {
        let inner = self.0.clone();
        let _ = tokio::task::spawn_blocking(move || inner.release_now()).await;
    }
}

impl Drop for HcsSession {
    /// Session end. Blocks while the grants are revoked: call `release` first
    /// where that matters.
    fn drop(&mut self) {
        self.0.release_now();
    }
}

//! The shape every VM tier shares (the Windows, macOS and Linux routes each
//! implement `VmHost`). Types and traits only: no OS code lives here.
//! Plan: `docs/superpowers/plans/2026-11-17-part-h-vm-tier.md`.

use super::run::{CommandOutput, SandboxError};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

/// Maximum virtual size of a private, dynamically growing Windows scratch disk.
pub const SCRATCH_BYTES: u64 = 512 * 1024 * 1024;

/// What a session's VM may see: the workspace. Scratch storage belongs to the VM.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VmSpec {
    pub workspace: PathBuf,
    pub memory_mb: u32,
    pub cpus: u8,
    /// Host-enforced, even when the guest requests a writable mount.
    pub workspace_read_only: bool,
}

/// Whether a route can start a VM right now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VmStatus {
    Ready,
    /// The route works but its image is not downloaded yet.
    NotSetUp,
    /// This machine cannot run it; the text says why (for example "no /dev/kvm").
    Unavailable(String),
}

/// Everything `VmHost::remove` deleted or unregistered, one line each (a path,
/// or a named resource such as a WSL distro), so the owner can see the list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RemoveReport {
    pub removed: Vec<String>,
}

/// One impl per OS route.
#[async_trait]
pub trait VmHost: Send + Sync {
    fn status(&self) -> VmStatus;
    async fn start(&self, spec: &VmSpec) -> Result<Box<dyn VmSession>, SandboxError>;
    /// Removes everything Regent created for this tier.
    async fn remove(&self) -> Result<RemoveReport, SandboxError>;
}

#[async_trait]
pub trait VmSession: Send + Sync {
    async fn run(
        &self,
        cmd: &str,
        cwd: &str,
        timeout: Duration,
    ) -> Result<CommandOutput, SandboxError>;
    /// Stops the VM immediately, retaining the session's grants for restart.
    /// Windows also stops it automatically after 60 seconds without a command.
    async fn stop(&self);
    /// Session end: ends the VM and gives back everything the session holds.
    /// Also done on drop.
    async fn release(&self) {
        self.stop().await
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stream {
    Stdout,
    Stderr,
}

/// The guest protocol: length-prefixed JSON frames on one channel. The
/// `regent-guest` binary (task V5) writes the codec; these are its messages.
/// `bytes` travel as JSON number arrays for now; V5 may switch them to base64.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Frame {
    Run {
        id: u64,
        cmd: String,
        cwd: String,
        env: BTreeMap<String, String>,
        timeout_ms: u64,
    },
    Output {
        id: u64,
        stream: Stream,
        bytes: Vec<u8>,
    },
    Exit {
        id: u64,
        code: i32,
    },
    Kill {
        id: u64,
    },
    /// The guest opens a connection to the host proxy; `ProxyData` carries it.
    ProxyOpen {
        conn: u64,
    },
    ProxyData {
        conn: u64,
        bytes: Vec<u8>,
    },
}

/// What the host and `regent-guest` agree on. The guest mounts the 9p share
/// named [`WORK_SHARE`] at `/work` and its private disk at `/tmp`, dials the
/// host on vsock [`CHANNEL_PORT`], and serves the proxy on guest loopback
/// [`GUEST_PROXY_PORT`], carrying each connection as `ProxyOpen`/`ProxyData`.
/// An empty `ProxyData` closes its side of that connection.
pub const CHANNEL_PORT: u32 = 5000;
pub const WORK_SHARE: &str = "work";
pub const GUEST_PROXY_PORT: u16 = 3128;

/// The largest frame either side accepts.
pub const MAX_FRAME: u32 = 1 << 20;

/// One frame on the wire: a 4-byte little-endian length, then the JSON.
pub fn encode(frame: &Frame) -> Vec<u8> {
    let json = serde_json::to_vec(frame).expect("a Frame always serializes");
    let mut out = (json.len() as u32).to_le_bytes().to_vec();
    out.extend(json);
    out
}

/// The next frame, or `None` when the channel closed (between frames or in a
/// length). A length over [`MAX_FRAME`] or bad JSON is `InvalidData`.
pub fn read_frame(r: &mut impl std::io::Read) -> std::io::Result<Option<Frame>> {
    use std::io::{Error, ErrorKind};
    let mut len = [0u8; 4];
    match r.read_exact(&mut len) {
        Err(e) if e.kind() == ErrorKind::UnexpectedEof => return Ok(None),
        other => other?,
    }
    let len = u32::from_le_bytes(len);
    if len > MAX_FRAME {
        return Err(Error::new(ErrorKind::InvalidData, "frame too large"));
    }
    let mut body = vec![0; len as usize];
    r.read_exact(&mut body)?;
    serde_json::from_slice(&body)
        .map(Some)
        .map_err(|e| Error::new(ErrorKind::InvalidData, e))
}

#[cfg(test)]
#[path = "tests/vm.rs"]
mod tests;

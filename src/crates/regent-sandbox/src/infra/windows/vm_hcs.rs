//! The Windows VM tier (SPEC §H, plan task V2): one Host Compute Service
//! utility VM per session, started as the normal user with no admin and no
//! HKLM write (the route the V1 spike proved). Its document is `vm_doc.rs`:
//! no network adapter, one shared workspace and a private VHDX. The
//! guest dials the host on an hvsocket (`vm_socket.rs`), which carries the
//! command frames and the proxy (`vm_bridge.rs`). Grants are revoked on
//! every path out (`vm_grants.rs`).

#[path = "vm_shares.rs"]
mod vm_shares;

use super::sys::{Sid, check};
use super::token::user_sid;
use super::vm_api::{System, api};
use super::vm_doc::{Boot, image, system_doc, vsock_service};
use super::vm_grants;
use super::vm_image;
use super::vm_remove;
use super::vm_session::HcsSession;
use super::vm_socket::{HvSocket, guid};
use crate::domain::run::SandboxError;
use crate::domain::vm::{CHANNEL_PORT, RemoveReport, VmHost, VmSession, VmSpec, VmStatus};
use async_trait::async_trait;
use std::io;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::ptr::null_mut;
use std::time::Duration;
use windows_sys::Win32::Security::CheckTokenMembership;
use windows_sys::Win32::System::Com::CoCreateGuid;

/// How long a booting guest has to dial in (the spike booted in ~0.6 s).
const BOOT_WAIT: Duration = Duration::from_secs(15);

/// The VM tier on this machine. `proxy` is Regent's allow-only proxy, the
/// guest's only way out.
pub struct HcsHost {
    home: PathBuf,
    proxy: SocketAddr,
}

impl HcsHost {
    pub fn new(regent_home: &Path, proxy: SocketAddr) -> Self {
        Self {
            home: regent_home.to_path_buf(),
            proxy,
        }
    }

    pub fn inspect(home: &Path) -> VmStatus {
        match Self::platform() {
            VmStatus::Ready => vm_image::status(home),
            status => status,
        }
    }

    pub(super) fn platform() -> VmStatus {
        let api = match api() {
            Ok(api) => api,
            Err(e) => {
                return VmStatus::Unavailable(format!(
                    "Windows' Virtual Machine Platform is off ({e}). Turning it on takes one \
                     UAC prompt and a restart; Regent never does that by itself."
                ));
            }
        };
        if !in_group("S-1-5-32-578") && !in_group("S-1-5-32-544") {
            return VmStatus::Unavailable(
                "this Windows user is not in the Hyper-V Administrators group, which the VM \
                 sandbox needs (an administrator can add it)."
                    .into(),
            );
        }
        if let Err(e) = api.list() {
            return VmStatus::Unavailable(format!("the Host Compute Service did not answer: {e}"));
        }
        VmStatus::Ready
    }

    /// `start`, keeping the concrete session (its id names the VM).
    pub async fn start_vm(&self, spec: &VmSpec) -> Result<HcsSession, SandboxError> {
        let (home, spec, proxy) = (self.home.clone(), spec.clone(), self.proxy);
        let rt = tokio::runtime::Handle::current();
        // Built on the blocking thread: if this future is dropped mid-boot,
        // the session is dropped there too, which gives everything back.
        tokio::task::spawn_blocking(move || {
            if let VmStatus::Unavailable(why) = Self::platform() {
                return Err(SandboxError::Unavailable(why));
            }
            let _image =
                vm_image::verify(&home).map_err(|e| SandboxError::Unavailable(e.to_string()))?;
            let _work = super::vm_install::local_dir(&spec.workspace)?;
            let spec = vm_shares::resolve(&home, &spec)?;
            if spec.workspace_read_only {
                vm_shares::check_tree(&spec.workspace)?;
            }
            let id = grant_session(&home, &spec)?;
            match boot_verified(&home, &id, &spec, true) {
                Ok((system, channel)) => {
                    Ok(HcsSession::new(id, home, spec, system, channel, proxy, rt))
                }
                Err(e) => {
                    revoke_session(&home, &id);
                    Err(SandboxError::from(e))
                }
            }
        })
        .await
        .map_err(|e| SandboxError::Channel(e.to_string()))?
    }
}

#[async_trait]
impl VmHost for HcsHost {
    fn status(&self) -> VmStatus {
        Self::inspect(&self.home)
    }

    async fn start(&self, spec: &VmSpec) -> Result<Box<dyn VmSession>, SandboxError> {
        Ok(Box::new(self.start_vm(spec).await?))
    }

    async fn remove(&self) -> Result<RemoveReport, SandboxError> {
        let home = self.home.clone();
        tokio::task::spawn_blocking(move || vm_remove::remove(&home))
            .await
            .map_err(|e| SandboxError::Channel(e.to_string()))?
    }
}

/// Sweeps the grants of sessions whose Regent died, then grants a new VM id
/// the image, workspace and disk, once for the whole session: every restart
/// after an idle stop reuses the id, so it walks nothing.
fn grant_session(home: &Path, spec: &VmSpec) -> io::Result<String> {
    let api = api().map_err(io::Error::other)?;
    for g in vm_grants::sweep(api, home)? {
        tracing::info!(vm = %g.vm, path = %g.path.display(), "revoked a dead session's VM access");
    }
    let id = new_id()?;
    let (kernel, initrd) = image(home);
    let paths = [kernel, initrd, spec.workspace.clone()];
    if let Err(e) = vm_grants::grant(api, home, &id, &paths) {
        revoke_session(home, &id);
        return Err(e);
    }
    Ok(id)
}

/// Revokes a session's grants; a failure is logged and swept later.
pub(super) fn revoke_session(home: &Path, id: &str) {
    let revoked = api()
        .map_err(io::Error::other)
        .and_then(|api| vm_grants::revoke(api, home, id));
    if let Err(e) = revoked {
        tracing::warn!(vm = %id, "VM access not revoked (swept later): {e}");
    }
}

/// Creates VM `id` (its access already granted), starts it and waits for the
/// guest to dial in. On failure the VM is closed.
pub(super) fn boot_vm(home: &Path, id: &str, spec: &VmSpec) -> io::Result<(System, HvSocket)> {
    let _image = vm_image::verify(home)?;
    let _work = super::vm_install::local_dir(&spec.workspace)?;
    boot_verified(home, id, spec, false)
}

fn boot_verified(
    home: &Path,
    id: &str,
    spec: &VmSpec,
    initialize: bool,
) -> io::Result<(System, HvSocket)> {
    let api = api().map_err(io::Error::other)?;
    let (kernel, initrd) = image(home);
    let (pipe, sid) = (format!(r"\\.\pipe\regent-vm-{id}"), user_sid()?);
    let scratch = super::vm_disk::path(&super::vm_doc::vm_dir(home), id)?;
    let boot = Boot {
        scratch: &scratch,
        initialize,
        kernel: &kernel,
        initrd: &initrd,
        console_pipe: &pipe,
        user_sid: &sid,
    };
    // Removal also holds this lock while enumerating and terminating VMs.
    // A session removed while idle cannot restart after a reinstall.
    let locked = vm_grants::open(home)?;
    if vm_shares::resolve(home, spec)? != *spec {
        return Err(io::Error::other(
            "the VM share paths changed during the session",
        ));
    }
    let disk = locked
        .grants()
        .iter()
        .find(|g| g.vm == id && g.path == scratch)
        .and_then(|g| g.disk.as_ref())
        .ok_or_else(|| io::Error::other("missing VM disk grant"))?;
    let _guard = disk.pin(&scratch, false)?;
    if ![&kernel, &initrd, &spec.workspace].iter().all(|path| {
        locked
            .grants()
            .iter()
            .any(|g| g.vm == id && g.path == **path)
    }) {
        return Err(io::Error::other("this VM session no longer has its grants"));
    }
    let system = api.create(id, &system_doc(spec, &boot).to_string())?;
    drop(locked);
    let vm = guid(&system.runtime_id()?)?;
    let listener = HvSocket::listen(vm, guid(&vsock_service(CHANNEL_PORT))?)?;
    system.start()?;
    let channel = listener.accept(BOOT_WAIT)?;
    Ok((system, channel))
}

/// A fresh GUID: the VM's id, which HCS also takes as its `RuntimeId`.
pub(super) fn new_id() -> io::Result<String> {
    // SAFETY: a plain out-struct.
    let mut g = unsafe { std::mem::zeroed::<windows_sys::core::GUID>() };
    // SAFETY: as above.
    let hr = unsafe { CoCreateGuid(&mut g) };
    if hr < 0 {
        return Err(io::Error::other(format!("CoCreateGuid {hr:#x}")));
    }
    let tail: String = g.data4[2..].iter().map(|b| format!("{b:02x}")).collect();
    Ok(format!(
        "{:08x}-{:04x}-{:04x}-{:02x}{:02x}-{tail}",
        g.data1, g.data2, g.data3, g.data4[0], g.data4[1]
    ))
}

/// Whether this process's token has `sid` as an enabled group.
fn in_group(sid: &str) -> bool {
    let Ok(sid) = Sid::parse(sid) else {
        return false;
    };
    let mut member = 0;
    // SAFETY: null means this thread's (or process's) token.
    check(unsafe { CheckTokenMembership(null_mut(), sid.as_psid(), &mut member) }).is_ok()
        && member != 0
}

#[cfg(test)]
#[path = "tests/vm_hcs.rs"]
mod tests;

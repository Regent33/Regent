//! The Windows VM tier's pure parts: the Host Compute Service document for a
//! session's utility VM (schema 2.1, the shape the V1 spike booted as the
//! normal user, `docs/superpowers/plans/2026-11-18-part-h-spike-results.md`),
//! the guest's environment and where the tier keeps its state. Every OS
//! tests them.
//!
//! The VM has no network adapter. HCS attaches a private scratch disk and
//! one workspace share. The guest dials the command channel on vsock 5000.

use crate::domain::vm::{CHANNEL_PORT, GUEST_PROXY_PORT, VmSpec, WORK_SHARE};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The `Owner` of every compute system the tier creates: how `remove` finds
/// them.
pub const OWNER: &str = "regent-sandbox";
pub const KERNEL_CMDLINE: &str = "console=ttyS0,115200 panic=-1 quiet regent.guest=1";
/// The vsock port Hyper-V's Plan 9 server listens on in the guest.
pub const PLAN9_PORT: u32 = 564;

/// The boot files and the per-VM names the document needs.
pub struct Boot<'a> {
    pub scratch: &'a Path,
    pub initialize: bool,
    pub kernel: &'a Path,
    pub initrd: &'a Path,
    /// The named pipe the guest's first serial port (its console) is served on.
    pub console_pipe: &'a str,
    /// The owner's SID: only it and SYSTEM may bind or dial the channel.
    pub user_sid: &'a str,
}

/// vsock port `port` as the hvsocket service id Hyper-V maps it to.
pub fn vsock_service(port: u32) -> String {
    format!("{port:08x}-facb-11e6-bd58-64006a7986d3")
}

pub fn system_doc(spec: &VmSpec, boot: &Boot) -> Value {
    let sd = format!("D:P(A;;FA;;;SY)(A;;FA;;;{})", boot.user_sid);
    let cmdline = if boot.initialize {
        format!("{KERNEL_CMDLINE} regent.scratch=new")
    } else {
        KERNEL_CMDLINE.to_owned()
    };
    json!({
        "Owner": OWNER,
        "SchemaVersion": {"Major": 2, "Minor": 1},
        "ShouldTerminateOnLastHandleClosed": true,
        "VirtualMachine": {
            "StopOnReset": true,
            "Chipset": {"LinuxKernelDirect": {
                "KernelFilePath": boot.kernel.display().to_string(),
                "InitRdPath": boot.initrd.display().to_string(),
                "KernelCmdLine": cmdline,
            }},
            "ComputeTopology": {
                "Memory": {"SizeInMB": spec.memory_mb, "AllowOvercommit": true},
                "Processor": {"Count": spec.cpus},
            },
            "Devices": {
                "ComPorts": {"0": {"NamedPipe": boot.console_pipe}},
                "HvSocket": {"HvSocketConfig": {"ServiceTable": {
                    vsock_service(CHANNEL_PORT): {
                        "BindSecurityDescriptor": sd,
                        "ConnectSecurityDescriptor": sd,
                        "AllowWildcardBinds": false,
                    }
                }}},
                "Scsi": {"RegentScratch": {"Attachments": {"0": {
                    "Type": "VirtualDisk", "Path": boot.scratch, "ReadOnly": false
                }}}},
                "Plan9": {"Shares": [{
                    "Name": WORK_SHARE, "AccessName": WORK_SHARE,
                    "Path": spec.workspace, "Port": PLAN9_PORT,
                    "Flags": u32::from(spec.workspace_read_only)
                }]},
            },
        },
    })
}

/// Everything a guest command sees in its environment: `PATH`, `HOME`,
/// `TERM` and the proxy (the guest's loopback end of the bridge). `NO_PROXY`
/// is never set, as on the native tier.
pub fn guest_env() -> BTreeMap<String, String> {
    let http = format!("http://127.0.0.1:{GUEST_PROXY_PORT}");
    let socks = format!("socks5h://127.0.0.1:{GUEST_PROXY_PORT}");
    let mut env = BTreeMap::new();
    for (k, v) in [
        (
            "PATH",
            "/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin",
        ),
        ("HOME", "/work"),
        ("TERM", "dumb"),
        ("HTTP_PROXY", &http),
        ("HTTPS_PROXY", &http),
        ("ALL_PROXY", &socks),
        ("http_proxy", &http),
        ("https_proxy", &http),
        ("all_proxy", &socks),
    ] {
        env.insert(k.to_string(), v.to_string());
    }
    env
}

/// `$REGENT_HOME/sandbox/vm`: everything the tier keeps.
pub fn vm_dir(regent_home: &Path) -> PathBuf {
    regent_home.join("sandbox").join("vm")
}

/// The guest image V5 installs: the kernel and the initrd.
pub fn image(regent_home: &Path) -> (PathBuf, PathBuf) {
    let dir = vm_dir(regent_home).join("image");
    (dir.join("kernel"), dir.join("initrd.img"))
}

pub const INSTALLED: &str = "installed-x64";

/// Every path the tier may create (the image is V5's), for the record of
/// what `remove` must take away.
pub fn created_paths(regent_home: &Path) -> Vec<PathBuf> {
    let vm = vm_dir(regent_home);
    let (kernel, initrd) = image(regent_home);
    vec![
        kernel,
        initrd,
        vm.join("image").join(INSTALLED),
        vm.join("image"),
        vm.join("grants.json"),
        vm.join("grants.json.tmp"),
        vm.join("grants.lock"),
        vm,
    ]
}

#[cfg(test)]
#[path = "tests/vm_doc.rs"]
mod tests;

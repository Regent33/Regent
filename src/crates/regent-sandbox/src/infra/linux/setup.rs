//! Finding bwrap and the bridge, and whether bwrap can make a sandbox on this
//! computer: what has to be right before any command runs.

use super::argv::ISOLATION;
use super::seccomp::NATIVE;
use crate::infra::posix;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::OnceLock;

/// The bridge's file name, beside Regent's own binaries.
pub const BRIDGE: &str = "regent-sandbox-bridge";

/// Why the tier refuses when bwrap is missing, and the fix.
const INSTALL_HINT: &str = "bubblewrap (bwrap) isn't installed, and on Linux Regent runs \
    every command inside it. Install it (Debian and Ubuntu: sudo apt install bubblewrap; \
    Fedora: sudo dnf install bubblewrap; Arch: sudo pacman -S bubblewrap; Alpine: sudo apk add \
    bubblewrap), or switch the sandbox off for your own sessions in Settings, Safety, \
    or with `regent config set sandbox.enabled false`.";

/// Ubuntu 23.10 and later keep user namespaces from every program without a
/// profile that allows them. Ubuntu has one for bwrap, switched off.
const UBUNTU: &str = "Ubuntu's AppArmor doesn't let it. Ubuntu has the rule that allows it, and \
    this switches it on: sudo apt install apparmor-profiles && sudo ln -sf \
    /usr/share/apparmor/extra-profiles/bwrap-userns-restrict /etc/apparmor.d/ && sudo \
    apparmor_parser -r /etc/apparmor.d/bwrap-userns-restrict";
const KERNEL: &str = "It needs unprivileged user namespaces, and the kernel must allow them \
    (kernel.unprivileged_userns_clone, user.max_user_namespaces)";

/// bwrap and the bridge, once bwrap is known to make a sandbox here.
pub(super) fn tools(writable: &[PathBuf]) -> Result<(PathBuf, PathBuf), String> {
    if NATIVE.is_none() {
        return Err(
            "the Linux sandbox blocks Unix sockets with a seccomp filter written for \
                    x86-64 and ARM64 only, so it won't run on this CPU. Switch the sandbox off \
                    for your own sessions in Settings, Safety, \
                    or with `regent config set sandbox.enabled false`."
                .into(),
        );
    }
    let bwrap = posix::on_path("bwrap").ok_or(INSTALL_HINT)?;
    let bwrap = super::helper::resolve(&bwrap, writable)?;
    let bridge = super::helper::resolve(&bridge()?, writable)?;
    probe(&bwrap)?;
    Ok((bwrap, bridge))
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
        let limit = "/proc/sys/kernel/apparmor_restrict_unprivileged_userns";
        let held = std::fs::read_to_string(limit).is_ok_and(|on| on.trim() == "1");
        format!(
            "bubblewrap is installed ({}) but can't make a sandbox here: {e}. {}. Then start Regent \
             again. Or switch the sandbox off for your own sessions in Settings, Safety, or with \
             `regent config set sandbox.enabled false`.",
            bwrap.display(),
            if held { UBUNTU } else { KERNEL },
        )
    };
    RESULT.get_or_init(run).as_ref().map(|_| ()).map_err(why)
}

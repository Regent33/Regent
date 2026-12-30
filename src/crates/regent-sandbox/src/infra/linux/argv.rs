//! The pure half of the Linux tier: the bwrap command line for one command,
//! built from its mounts without touching bwrap, so every OS tests it.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// What this tier blocks and what it doesn't, for the UI and the model.
pub const LINUX_LIMITS: &str = "This command ran in the Linux sandbox (bubblewrap). It can't \
    write outside the workspace and its temp folder, read the protected paths (keys, browser \
    profiles, Regent's own folders), reach the network except through Regent's allow-only \
    proxy (Regent's own local services included), connect to a Unix socket (the session bus, \
    ssh-agent, Docker), or see other processes, and its whole process tree ends with it, also \
    if Regent stops. Git config and hooks, editor and tool config and AGENTS.md in the \
    workspace are read-only; one that didn't exist yet is moved away after the command, but \
    exists while it runs. It runs as your own user, so it can read everything else your user \
    can, and nothing caps its memory or process count.";

/// Why the tier refuses when bwrap is missing, and the fix.
pub const INSTALL_HINT: &str = "bubblewrap (bwrap) isn't installed, and on Linux Regent runs \
    every command inside it. Install it (Debian and Ubuntu: sudo apt install bubblewrap; \
    Fedora: sudo dnf install bubblewrap; Arch: sudo pacman -S bubblewrap; Alpine: sudo apk add \
    bubblewrap), or switch the sandbox off for your own sessions in Settings, Safety, \
    or with `regent config set sandbox.enabled false`.";

/// Where the bridge and the proxy's socket appear inside the sandbox: a
/// tmpfs of its own, sealed read-only. Lying in the writable `/tmp`, the
/// folder could be renamed and a link put in its place, and the bridge, which
/// no filter holds, then opened any socket of the owner's for the command: the
/// session bus started programs outside (blind audit 2026-12-28).
pub const INSIDE: &str = "/tmp/.regent-sandbox";
pub const BRIDGE_INSIDE: &str = "/tmp/.regent-sandbox/bridge";
pub const SOCKET_INSIDE: &str = "/tmp/.regent-sandbox/proxy.sock";

/// The isolation every command gets, and the probe at start-up checks:
/// the host's root read-only, a fresh `/dev`, `/proc` and `/tmp`, every
/// namespace new (so no network but loopback, and no host process in
/// sight), the tree killed when bwrap dies, no controlling terminal
/// (`TIOCSTI`), and the bridge as PID 1, so nothing in the sandbox but the
/// bridge is free of its seccomp filter.
pub const ISOLATION: &[&str] = &[
    "--ro-bind",
    "/",
    "/",
    "--dev",
    "/dev",
    "--proc",
    "/proc",
    "--tmpfs",
    "/tmp",
    "--unshare-all",
    "--die-with-parent",
    "--new-session",
    "--as-pid-1",
];

/// One mount over the read-only root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mount {
    /// A writable root: the workspace, the turn temp dir.
    Writable(PathBuf),
    /// A protected path inside a writable root, bound read-only over itself.
    ReadOnly(PathBuf),
    /// A denied folder: an empty tmpfs, sealed read-only at the end.
    HideDir(PathBuf),
    /// A denied file: `/dev/null` over it.
    HideFile(PathBuf),
}

impl Mount {
    fn path(&self) -> &Path {
        match self {
            Self::Writable(p) | Self::ReadOnly(p) | Self::HideDir(p) | Self::HideFile(p) => p,
        }
    }

    /// At one path, a later mount covers an earlier one: denial wins, as
    /// in the policy.
    fn rank(&self) -> u8 {
        match self {
            Self::Writable(_) => 0,
            Self::ReadOnly(_) => 1,
            Self::HideDir(_) | Self::HideFile(_) => 2,
        }
    }
}

/// `bwrap` arguments that run `cmd` with `/bin/sh -c` in `cwd`, under the
/// bridge, which serves the proxy on `127.0.0.1:<port>` inside through
/// `socket`. Mounts go shallow to deep, so the deepest decides, as in the
/// policy: a session folder inside a hidden Regent home is open, a denied
/// path inside a writable root is not.
pub fn args(
    mounts: &[Mount],
    bridge: &Path,
    socket: &Path,
    port: u16,
    cwd: &Path,
    cmd: &str,
) -> Vec<OsString> {
    let mut sorted: Vec<&Mount> = mounts.iter().collect();
    sorted.sort_by_key(|m| (m.path().components().count(), m.rank()));
    let mut out: Vec<OsString> = ISOLATION.iter().map(OsString::from).collect();
    let mut push = |parts: &[&dyn AsRef<std::ffi::OsStr>]| {
        out.extend(parts.iter().map(|p| p.as_ref().to_os_string()));
    };
    for m in &sorted {
        let p = m.path();
        match m {
            Mount::Writable(_) => push(&[&"--bind", &p, &p]),
            Mount::ReadOnly(_) => push(&[&"--ro-bind", &p, &p]),
            Mount::HideDir(_) => push(&[&"--tmpfs", &p]),
            Mount::HideFile(_) => push(&[&"--ro-bind", &"/dev/null", &p]),
        }
    }
    push(&[&"--tmpfs", &INSIDE]);
    push(&[&"--ro-bind", &bridge, &BRIDGE_INSIDE]);
    push(&[&"--ro-bind", &socket, &SOCKET_INSIDE]);
    push(&[&"--remount-ro", &INSIDE]);
    // Sealed last: bwrap made the mount points for what lies under them.
    for m in sorted.iter().filter(|m| matches!(m, Mount::HideDir(_))) {
        push(&[&"--remount-ro", &m.path()]);
    }
    let port = port.to_string();
    push(&[&"--chdir", &cwd, &BRIDGE_INSIDE, &SOCKET_INSIDE, &port]);
    push(&[&"/bin/sh", &"-c", &cmd]);
    out
}

#[cfg(test)]
#[path = "tests/argv.rs"]
mod tests;

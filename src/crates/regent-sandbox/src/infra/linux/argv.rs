//! The pure half of the Linux tier: the bwrap command line for one command,
//! built from its mounts without touching bwrap, so every OS tests it.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

/// What this tier blocks and what it doesn't, for the UI and the model.
pub const LINUX_LIMITS: &str = "This command ran in the Linux sandbox (bubblewrap). It can't \
    write outside the workspace and its temp folder, read the protected paths (keys, browser \
    profiles, Regent's own folders), reach the network except through Regent's allow-only \
    proxy (Regent's own local services included), connect to a Unix socket that it didn't make \
    (the session bus, ssh-agent, Docker), or see other processes, and its whole process tree \
    ends with it, also if Regent stops. Its /tmp is its own: this session's next command finds \
    what is in it, Regent's file tools and other programs don't. Git config and hooks, editor \
    and tool config and AGENTS.md in the workspace are read-only; one that didn't exist yet is \
    moved away after the command, but exists while it runs (a new repository stays, without \
    hooks and settings that start a program). It runs as your own user, so it can read everything else your user \
    can, and nothing caps its memory or process count.";

/// Where the bridge and the proxy's socket appear inside the sandbox: a tmpfs
/// of its own, sealed read-only, in the `/dev` that each command gets new.
/// Lying in the writable `/tmp`, the folder could be renamed and a link put in
/// its place, and the bridge, which no filter holds, then opened any socket of
/// the owner's for the command: the session bus started programs outside
/// (blind audit 2026-12-28).
pub const INSIDE: &str = "/dev/.regent-sandbox";
pub const BRIDGE_INSIDE: &str = "/dev/.regent-sandbox/bridge";
pub const SOCKET_INSIDE: &str = "/dev/.regent-sandbox/proxy.sock";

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
    /// A writable root: the workspace.
    Writable(PathBuf),
    /// A folder bound over itself, `.git` for one: writable, and no command
    /// can put another in its place.
    Fixed(PathBuf),
    /// A protected path inside a writable one, bound read-only over itself.
    ReadOnly(PathBuf),
    /// A denied folder: an empty tmpfs, sealed read-only at the end.
    HideDir(PathBuf),
    /// A denied file: `/dev/null` over it.
    HideFile(PathBuf),
}

impl Mount {
    fn path(&self) -> &Path {
        match self {
            Self::Writable(p)
            | Self::Fixed(p)
            | Self::ReadOnly(p)
            | Self::HideDir(p)
            | Self::HideFile(p) => p,
        }
    }
}

/// What one command runs in.
pub struct Cage<'a> {
    pub mounts: &'a [Mount],
    /// The sandbox's temp folder, and the path it has inside.
    pub temp: (&'a Path, &'a Path),
    pub bridge: &'a Path,
    /// The host end of the bridge.
    pub socket: &'a Path,
    /// The proxy's, served on the sandbox's own `127.0.0.1`.
    pub port: u16,
    /// What nobody may read, and the folders a command may write, which stay open
    /// inside of it.
    pub closed: &'a [PathBuf],
    pub open: &'a [PathBuf],
    /// A port to let callers in at, and the number of its open file.
    pub door: Option<(u16, i32)>,
}

/// `bwrap` arguments that run `cmd` with `/bin/sh -c` in `cwd`, under the
/// bridge.
///
/// Writable folders, and hidden ones that hold one, go first, shallow to deep,
/// so the deepest decides, as in the policy: a session folder inside a hidden
/// Regent home is open. What is guarded in them comes next, and what hides a
/// path last: nothing lies on top of it.
pub fn args(cage: &Cage<'_>, cwd: &Path, cmd: &str) -> Vec<OsString> {
    let holds_one = |hidden: &Path| {
        let writable =
            |m: &Mount| matches!(m, Mount::Writable(w) if *w != hidden && w.starts_with(hidden));
        cage.mounts.iter().any(writable)
    };
    let rank = |m: &Mount| match m {
        Mount::HideDir(p) if holds_one(p) => 0,
        Mount::Writable(_) => 0,
        Mount::Fixed(_) | Mount::ReadOnly(_) => 1,
        Mount::HideDir(_) | Mount::HideFile(_) => 2,
    };
    let mut sorted: Vec<&Mount> = cage.mounts.iter().collect();
    sorted.sort_by_key(|m| (rank(m), m.path().components().count()));
    let mut out: Vec<OsString> = ISOLATION.iter().map(OsString::from).collect();
    let mut push = |parts: &[&dyn AsRef<OsStr>]| {
        out.extend(parts.iter().map(|p| p.as_ref().to_os_string()));
    };
    push(&[&"--bind", &cage.temp.0, &cage.temp.1]);
    for m in &sorted {
        let p = m.path();
        match m {
            Mount::Writable(_) => push(&[&"--bind", &p, &p]),
            // `-try`: the owner's own git may take a file away meanwhile.
            Mount::Fixed(_) => push(&[&"--bind-try", &p, &p]),
            Mount::ReadOnly(_) => push(&[&"--ro-bind-try", &p, &p]),
            Mount::HideDir(_) => push(&[&"--tmpfs", &p]),
            Mount::HideFile(_) => push(&[&"--ro-bind", &"/dev/null", &p]),
        }
    }
    push(&[&"--tmpfs", &INSIDE]);
    push(&[&"--ro-bind", &cage.bridge, &BRIDGE_INSIDE]);
    push(&[&"--ro-bind", &cage.socket, &SOCKET_INSIDE]);
    push(&[&"--remount-ro", &INSIDE]);
    // Sealed last: bwrap made the mount points for what lies under them.
    for m in sorted.iter().filter(|m| matches!(m, Mount::HideDir(_))) {
        push(&[&"--remount-ro", &m.path()]);
    }
    let port = cage.port.to_string();
    push(&[&"--chdir", &cwd, &BRIDGE_INSIDE, &SOCKET_INSIDE, &port]);
    for (name, paths) in [("--closed", cage.closed), ("--open", cage.open)] {
        paths.iter().for_each(|path| push(&[&name, path]));
    }
    if let Some((port, file)) = cage.door {
        push(&[&"--door", &port.to_string(), &file.to_string()]);
    }
    for m in sorted.iter().filter(|m| rank(m) == 1) {
        push(&[&"--guarded", &m.path()]);
    }
    push(&[&"--", &"/bin/sh", &"-c", &cmd]);
    out
}

#[cfg(test)]
#[path = "tests/argv.rs"]
mod tests;

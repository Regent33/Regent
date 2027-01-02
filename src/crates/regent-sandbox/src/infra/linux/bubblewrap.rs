//! `Bubblewrap`: the Linux native tier behind [`Wrap`]. Build one per turn
//! (it finds bwrap and the bridge, and checks once per process that bwrap
//! can make a sandbox here); each `run` reads the mounts from the disk,
//! opens the host end of the bridge and starts bwrap.

use super::argv::{self, Cage, Mount};
use super::door;
use super::host_end::{HostEnd, Tree};
use super::leftovers::{Left, Record, sweep};
use super::mounts::{Ground, plan, sockets};
use super::setup::tools;
use super::watch::repositories;
use crate::domain::policy::Resolved;
use crate::domain::run::{CommandOutput, SandboxError, Wrap};
use crate::domain::tier::NativeStatus;
use crate::infra::{env::posix_env, git_home::git_folders, nested::Nested, posix};
use async_trait::async_trait;
use std::fs::{self, DirBuilder};
use std::net::SocketAddr;
use std::os::fd::AsRawFd;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::process::Command;

/// How often a running command's record is touched (`leftovers.rs`).
const BEAT: Duration = Duration::from_secs(5);
/// So many projects side by side are guarded: each costs some mounts.
const SIDE_BY_SIDE: usize = 20;
/// A sandbox that couldn't be made is made again so often. With a program that
/// swaps a name without pause every second try fails, and ten in a row did on
/// GitHub, once in 600 commands.
const TRIES: u8 = 20;

pub struct Bubblewrap {
    bwrap: PathBuf,
    bridge: PathBuf,
    env: Vec<(String, String)>,
    proxy: SocketAddr,
    /// Without the temp folder.
    writable: Vec<PathBuf>,
    denied: Vec<PathBuf>,
    protected: Vec<PathBuf>,
    regent_home: PathBuf,
    /// The temp folder, and where a command finds it.
    temp: (PathBuf, PathBuf),
    /// Says that the temp folder is in use.
    _in_use: Record,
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
    /// of `env` reach a command ([`posix_env`]). Finishes first what a killed
    /// Regent left ([`sweep`]).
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
        let (temp, regent_home) = (policy.turn_tmp(), policy.regent_home());
        let state = regent_home.join("sandbox");
        (DirBuilder::new().recursive(true).mode(0o700).create(state))?;
        fs::create_dir_all(temp)?;
        sweep(regent_home);
        let left = Left {
            temp: Some(temp.to_path_buf()),
            ..Left::default()
        };
        let mut writable = policy.writable().to_vec();
        writable.retain(|w| w != temp);
        // It is `/tmp` itself: agents write there in one command and read in
        // the next. Not when the project lies in the computer's `/tmp`: a
        // command could then put a link where the way to it starts.
        let in_tmp = |p: &&PathBuf| p.starts_with("/tmp");
        let inside = match writable.iter().find(in_tmp) {
            None => "/tmp",
            Some(_) => "/tmp/.regent-temp",
        };
        // No command sees the computer's own `/tmp`.
        let within = |d: &PathBuf| writable.iter().any(|w| d.starts_with(w));
        let denied = (policy.denied_reads().iter()).filter(|d| !in_tmp(d) || within(d));
        Ok(Self {
            bwrap,
            bridge,
            env: posix_env(env, proxy, Path::new(inside)),
            proxy,
            denied: denied.cloned().collect(),
            protected: policy.protected().to_vec(),
            writable,
            regent_home: regent_home.to_path_buf(),
            temp: (temp.to_path_buf(), inside.into()),
            _in_use: Record::write(regent_home, "temp", &left)?,
        })
    }

    /// Runs `cmd` in a new sandbox. Also says whether that stood: if not, the
    /// command never started.
    async fn once(
        &self,
        cmd: &str,
        cwd: &Path,
        timeout: Duration,
    ) -> Result<(CommandOutput, bool), SandboxError> {
        let homes = |root: &PathBuf| {
            let folders = git_folders(root).into_iter();
            folders.map(|git| (root.clone(), git)).collect::<Vec<_>>()
        };
        let git_homes: Vec<_> = self.writable.iter().flat_map(homes).collect();
        let mut protected = self.protected.clone();
        // The policy knows the repositories that were there when it was made; an
        // earlier command may have made one since.
        let since = |root: &PathBuf| repositories(root).into_iter().take(SIDE_BY_SIDE);
        protected.extend(self.writable.iter().flat_map(since));
        // A project inside a repository has its index up there.
        let above = git_homes.iter().map(|(_, git)| git.clone());
        let nested = Nested::now(&[protected.clone(), above.collect()].concat());
        protected.extend(nested.units());
        let theirs = fs::read_to_string("/proc/net/unix").unwrap_or_default();
        let (mounts, watch) = plan(&Ground {
            writable: &self.writable,
            denied: &self.denied,
            protected: &protected,
            git_homes: &git_homes,
            sockets: &sockets(&theirs),
        });
        let cant = |e| {
            let why = format!("the Linux sandbox could not open its network bridge: {e}");
            SandboxError::Unavailable(why)
        };
        let left = Left {
            watch,
            nested,
            temp: None,
        };
        let record = Record::write(&self.regent_home, "net", &left).map_err(cant)?;
        let host = HostEnd::open(record.socket(), self.proxy).map_err(cant)?;
        let mut after = After {
            regent_home: &self.regent_home,
            left: Some((left, record)),
            tree: host.tree(),
        };
        // Windows' disks are slow to list, and its programs save into files
        // that a mount stays on.
        let closed = self.denied.iter().filter(|d| !d.starts_with("/mnt"));
        // And the git folders that lie elsewhere, where a commit writes.
        let elsewhere = git_homes.iter().map(|(_, git)| git.clone());
        let elsewhere = elsewhere.filter(|git| mounts.contains(&Mount::Fixed(git.clone())));
        let open = self.writable.iter().cloned().chain(elsewhere);
        let door = door::taken();
        let args = argv::args(
            &Cage {
                mounts: &mounts,
                temp: (&self.temp.0, &self.temp.1),
                bridge: &self.bridge,
                socket: host.path(),
                port: self.proxy.port(),
                closed: &closed.cloned().collect::<Vec<_>>(),
                open: &open.collect::<Vec<_>>(),
                door: door.as_ref().map(|(port, at)| (*port, at.as_raw_fd())),
            },
            cwd,
            cmd,
        );
        let mut bwrap = Command::new(&self.bwrap);
        // stdin: the bridge ends the sandbox when this pipe closes, so the
        // tree dies with Regent too.
        (bwrap.args(args).env_clear().envs(self.env.iter().cloned())).stdin(Stdio::piped());
        if let Some((_, door)) = &door {
            door::hand_on(&mut bwrap, door);
        }
        let running = posix::run(bwrap, timeout);
        tokio::pin!(running);
        let mut out = loop {
            tokio::select! {
                out = &mut running => break out?,
                () = tokio::time::sleep(BEAT) => after.beat(),
            }
        };
        out.stderr.extend(after.finish().bytes());
        Ok((out, after.tree.stood()))
    }
}

/// Looks after what the command did ([`Left`]), also when its future is
/// dropped.
struct After<'a> {
    regent_home: &'a Path,
    left: Option<(Left, Record)>,
    tree: Tree,
}

impl After<'_> {
    fn beat(&self) {
        self.left.iter().for_each(|(_, record)| record.beat());
    }

    fn finish(&mut self) -> String {
        let Some((left, _record)) = self.left.take() else {
            return String::new();
        };
        self.tree.wait();
        left.watch.finish(self.regent_home, None) + &left.nested.put_back()
    }
}

impl Drop for After<'_> {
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
        let mut tries = 1;
        loop {
            let (out, stood) = self.once(cmd, cwd, timeout).await?;
            // bwrap gives up when a file comes or goes while it is at work: the
            // owner's git, their shell saving its history. No command has run.
            if stood || out.timed_out || tries == TRIES {
                return Ok(out);
            }
            tries += 1;
        }
    }
}

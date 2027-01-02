//! The host end of the bridge for one command: a Unix socket in
//! `$REGENT_HOME/sandbox` (a folder only the owner can open), each connection
//! to it piped to the proxy. The first one is the bridge itself: the sandbox
//! stands, and it waits for an answer before it starts the command.

use std::net::SocketAddr;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};
use tokio::net::{TcpStream, UnixListener, UnixStream};
use tokio::task::{JoinHandle, JoinSet};

/// Closed and removed on drop.
pub(super) struct HostEnd {
    path: PathBuf,
    task: JoinHandle<()>,
    tree: Tree,
}

/// The sandbox's first process, once it has called.
#[derive(Clone, Default)]
pub(super) struct Tree(Arc<OnceLock<Option<OwnedFd>>>);

impl HostEnd {
    pub fn open(path: PathBuf, proxy: SocketAddr) -> std::io::Result<Self> {
        let _ = std::fs::remove_file(&path);
        let listener = UnixListener::bind(&path)?;
        let tree = Tree::default();
        let first = tree.clone();
        let task = tokio::spawn(async move {
            if let Ok((bridge, _)) = listener.accept().await {
                first.0.get_or_init(|| handle(&bridge));
            }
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
        Ok(Self { path, task, tree })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn tree(&self) -> Tree {
        self.tree.clone()
    }
}

impl Drop for HostEnd {
    fn drop(&mut self) {
        self.task.abort();
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Holds on to the process that called. It waits for the answer, so its number
/// can't be another's by now.
fn handle(bridge: &UnixStream) -> Option<OwnedFd> {
    let pid = bridge.peer_cred().ok()?.pid()?;
    // SAFETY: a plain syscall with integers; what it returns is ours alone.
    unsafe {
        let none = 0 as libc::c_long;
        let fd = libc::syscall(libc::SYS_pidfd_open, libc::c_long::from(pid), none);
        (fd >= 0).then(|| OwnedFd::from_raw_fd(fd as i32))
    }
}

impl Tree {
    /// Whether the command was started at all.
    pub fn stood(&self) -> bool {
        self.0.get().is_some()
    }

    /// Waits until the whole tree is dead, some milliseconds after bwrap was
    /// killed: the kernel ends the first process only when all others are
    /// gone. Until then one of them could plant anew what was just moved away.
    pub fn wait(&self) {
        let Some(Some(first)) = self.0.get() else {
            return;
        };
        let mut poll = libc::pollfd {
            fd: first.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        let end = Instant::now() + Duration::from_secs(2);
        // SAFETY: one live entry, as the count says.
        while unsafe { libc::poll(&mut poll, 1, 100) } != 1 && Instant::now() < end {
            // That bwrap is dead interrupts it: its tree isn't yet.
        }
    }
}

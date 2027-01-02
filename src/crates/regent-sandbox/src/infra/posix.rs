//! Running one wrapped command on macOS and Linux: a session of its own, so
//! that `/dev/tty` isn't the terminal Regent was started in, its output collected while it runs, and the group killed when it
//! ends, on timeout, and when the future is dropped.

use crate::domain::run::CommandOutput;
use crate::infra::output::Kept;
use std::io;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::process::{Child, Command};
use tokio::sync::watch;
use tokio::time::{sleep, timeout};

/// How long a timed-out command with a stdin pipe gets to end in order
/// once the pipe closes (the Linux bridge ends the sandbox on it), and how
/// long output may still arrive after the command ended: whatever still
/// holds the pipes past that (a daemon that left the group, on macOS) is
/// not waited for.
const LINGER: Duration = Duration::from_millis(500);

/// `name` in an absolute folder on PATH: a relative entry would be looked up
/// from wherever Regent happens to run.
pub(super) fn on_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut dirs = std::env::split_paths(&path).filter(|d| d.is_absolute());
    dirs.find_map(|d| Some(d.join(name)).filter(|p| p.is_file()))
}

/// The command's process group: killed when it ends, and when dropped.
struct Group(i32);

impl Group {
    fn kill(&self) {
        // SAFETY: a plain syscall; a negative pid names the process group
        // this command leads (`setsid`).
        unsafe { libc::kill(-self.0, libc::SIGKILL) };
    }
}

impl Drop for Group {
    fn drop(&mut self) {
        self.kill();
    }
}

/// A command outside the sandbox that leads a group (`process_group(0)`), and
/// what it starts. Dropped, it ends them all; `kill_on_drop` ends only the
/// command itself, and a server its shell had started went on.
pub struct KillTree(Option<Group>);

impl KillTree {
    #[must_use]
    pub fn of(child: &Child) -> Self {
        Self(child.id().map(|pid| Group(pid as i32)))
    }

    /// It ended by itself: what it opened on purpose, an app or a page, stays.
    pub fn leave(mut self) {
        std::mem::forget(self.0.take());
    }
}

/// Spawns `cmd` (program, arguments, environment and stdin already set)
/// leading a new session and process group and waits up to `limit`. On timeout a stdin
/// pipe is closed first and the command gets [`LINGER`] to end by itself;
/// then the group is killed.
pub async fn run(mut cmd: Command, limit: Duration) -> io::Result<CommandOutput> {
    // SAFETY: `setsid` is safe to call between fork and exec, and the closure
    // touches nothing else.
    unsafe {
        cmd.pre_exec(|| match libc::setsid() {
            -1 => Err(io::Error::last_os_error()),
            _ => Ok(()),
        });
    }
    cmd.kill_on_drop(true)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn()?;
    let pid = child
        .id()
        .ok_or_else(|| io::Error::other("the command ended at once"))?;
    let group = Group(pid as i32);
    let stdin = child.stdin.take();
    // Dropping `stop` (the future dropped) or sending on it ends both reads.
    let (stop, rx) = watch::channel(false);
    let out = tokio::spawn(drain(child.stdout.take(), rx.clone()));
    let err = tokio::spawn(drain(child.stderr.take(), rx));
    let (code, timed_out) = match timeout(limit, child.wait()).await {
        Ok(status) => (status?.code(), false),
        Err(_) => {
            let ended = match stdin {
                Some(pipe) => {
                    drop(pipe);
                    timeout(LINGER, child.wait()).await.is_ok()
                }
                None => false,
            };
            group.kill();
            if !ended {
                child.kill().await?;
            }
            (None, true)
        }
    };
    // What it left running in its group dies with it.
    group.kill();
    let reads = async { (out.await, err.await) };
    tokio::pin!(reads);
    let (out, err) = tokio::select! {
        r = &mut reads => r,
        () = sleep(LINGER) => {
            let _ = stop.send(true);
            reads.await
        }
    };
    Ok(CommandOutput {
        code,
        stdout: out.unwrap_or_default(),
        stderr: err.unwrap_or_default(),
        timed_out,
    })
}

async fn drain(pipe: Option<impl AsyncRead + Unpin>, mut stop: watch::Receiver<bool>) -> Vec<u8> {
    let (mut kept, mut chunk) = (Kept::default(), vec![0u8; 64 * 1024]);
    let Some(mut pipe) = pipe else {
        return Vec::new();
    };
    loop {
        tokio::select! {
            n = pipe.read(&mut chunk) => match n {
                Ok(n @ 1..) => kept.add(&chunk[..n]),
                _ => break,
            },
            _ = stop.wait_for(|s| *s) => break,
        }
    }
    kept.all()
}

#[cfg(test)]
#[path = "tests/posix.rs"]
mod tests;

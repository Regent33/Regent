//! Running one wrapped command on macOS and Linux: a process group of its
//! own, its output collected while it runs, and the group killed when it
//! ends, on timeout, and when the future is dropped.

use crate::domain::run::CommandOutput;
use std::io;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::process::Command;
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
        // this command leads (`process_group(0)`).
        unsafe { libc::kill(-self.0, libc::SIGKILL) };
    }
}

impl Drop for Group {
    fn drop(&mut self) {
        self.kill();
    }
}

/// Spawns `cmd` (program, arguments, environment and stdin already set)
/// leading a new process group and waits up to `limit`. On timeout a stdin
/// pipe is closed first and the command gets [`LINGER`] to end by itself;
/// then the group is killed.
pub async fn run(mut cmd: Command, limit: Duration) -> io::Result<CommandOutput> {
    cmd.process_group(0)
        .kill_on_drop(true)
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
    let (mut buf, mut chunk) = (Vec::new(), vec![0u8; 16 * 1024]);
    let Some(mut pipe) = pipe else {
        return buf;
    };
    loop {
        tokio::select! {
            n = pipe.read(&mut chunk) => match n {
                Ok(n @ 1..) => buf.extend_from_slice(&chunk[..n]),
                _ => break,
            },
            _ = stop.wait_for(|s| *s) => break,
        }
    }
    buf
}

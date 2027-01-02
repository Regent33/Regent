//! A door into the sandbox's own network, for one port (`infra/serving.rs`).
//! Regent takes the port outside and gives the bridge its file, not open yet.
//! The bridge opens it once a server in the sandbox answers on the same port, so
//! until then a caller is refused, and brings every caller to that server.
//! Nothing gets out that way: only who is outside can call.

use std::io;
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::thread;
use std::time::Duration;
use tokio::net::TcpSocket;
use tokio::process::Command;

/// The port that is asked for, taken on this computer. `None` too where it
/// can't be taken, and then nobody answers there.
pub(super) fn taken() -> Option<(u16, TcpSocket)> {
    let port = crate::infra::serving::port()?;
    let door = TcpSocket::new_v4().ok()?;
    door.set_reuseaddr(true).ok()?;
    door.bind((Ipv4Addr::LOCALHOST, port).into()).ok()?;
    Some((port, door))
}

/// Has the door stay open in `cmd`, under the same number. It has to live until
/// `cmd` was started.
pub(super) fn hand_on(cmd: &mut Command, door: &TcpSocket) {
    let file = door.as_raw_fd();
    // SAFETY: one plain system call between fork and exec.
    unsafe {
        cmd.pre_exec(move || match libc::fcntl(file, libc::F_SETFD, 0) {
            -1 => Err(io::Error::last_os_error()),
            _ => Ok(()),
        });
    }
}

/// The bridge's side: the door, moved to the first number after the usual three,
/// so that all later ones can be closed. The command doesn't get it.
///
/// # Safety
/// Nothing may have opened a file yet: 3 is the door itself or nobody's.
pub unsafe fn received(file: i32) -> io::Result<OwnedFd> {
    // SAFETY: plain system calls; 3 is ours alone from here on, as promised.
    unsafe {
        if libc::dup2(file, 3) != 3 || libc::fcntl(3, libc::F_SETFD, libc::FD_CLOEXEC) != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(OwnedFd::from_raw_fd(3))
    }
}

/// Waits for the server, opens the door, and has `pipe` join each caller to it.
pub fn let_in(door: OwnedFd, port: u16, pipe: fn(TcpStream, OwnedFd)) {
    let server = || {
        let hosts = ["127.0.0.1", "::1"].into_iter();
        hosts
            .filter_map(|host| TcpStream::connect((host, port)).ok())
            .next()
    };
    while server().is_none() {
        thread::sleep(Duration::from_millis(100));
    }
    // SAFETY: a plain system call on a socket that is ours.
    if unsafe { libc::listen(door.as_raw_fd(), 128) } != 0 {
        return;
    }
    for caller in TcpListener::from(door).incoming().flatten() {
        if let Some(server) = server() {
            thread::spawn(move || pipe(caller, server.into()));
        }
    }
}

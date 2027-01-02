//! A command's `connect`, made for it by the bridge. Python's process pools,
//! `tsx` and Postgres talk over Unix sockets that lie in a folder, and so do
//! the owner's session bus, ssh-agent and Docker: a mount can't hide one that
//! is made later, and a read-only one doesn't stop a `connect`. So the filter
//! hands each call over here (`seccomp.rs`). The bridge looks up where it
//! leads, refuses a socket in a place the command may not write (what it made
//! itself lies where it may), and connects its copy of the same socket to
//! exactly what it looked at. Nothing the command changes meanwhile counts.

use libc::{c_int, c_long, c_ulong, c_void};
use std::ffi::OsString;
use std::fs::{File, read_to_string};
use std::io::{Error, Result};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::FileTypeExt;
use std::sync::Arc;
use std::thread;

/// The largest address there is (`struct sockaddr_storage`).
const LONGEST: usize = 128;

/// Whether this kernel lets the bridge do it: Linux 5.6, and no rule that
/// keeps a program from looking into the ones it started.
pub fn possible() -> bool {
    let none: c_long = -1;
    // SAFETY: a plain syscall without a valid descriptor: it only says whether
    // it exists.
    unsafe { libc::syscall(libc::SYS_pidfd_getfd, none, none, 0 as c_long) };
    let known = Error::last_os_error().raw_os_error() != Some(libc::ENOSYS);
    let scope = read_to_string("/proc/sys/kernel/yama/ptrace_scope").unwrap_or_default();
    known && !matches!(scope.trim(), "2" | "3")
}

/// Answers every `connect` that arrives at `listener`, each on a thread of its
/// own: one may take a while.
pub fn answer(listener: OwnedFd) {
    let listener = Arc::new(listener);
    loop {
        // SAFETY: plain numbers, for which the kernel wants zeros.
        let mut call: libc::seccomp_notif = unsafe { std::mem::zeroed() };
        // SAFETY: a live descriptor and a struct of the size the request names.
        let got = unsafe {
            let fd = listener.as_raw_fd();
            libc::ioctl(fd, libc::SECCOMP_IOCTL_NOTIF_RECV, &mut call)
        };
        if got != 0 {
            match Error::last_os_error().raw_os_error() {
                // The one who asked is gone.
                Some(libc::EINTR | libc::ENOENT) => continue,
                _ => return,
            }
        }
        let (to, id) = (listener.clone(), call.id);
        let asked = thread::Builder::new()
            .stack_size(128 << 10)
            .spawn(move || say(&to, call.id, connect(&to, &call)));
        if let Err(full) = asked {
            say(&listener, id, Err(full));
        }
    }
}

fn say(listener: &OwnedFd, id: u64, outcome: Result<()>) {
    let error = match outcome {
        Ok(()) => 0,
        Err(e) => -e.raw_os_error().unwrap_or(libc::EPERM),
    };
    let mut said = libc::seccomp_notif_resp {
        id,
        val: 0,
        error,
        flags: 0,
    };
    // SAFETY: as above. It fails when the one who asked is gone.
    unsafe {
        let fd = listener.as_raw_fd();
        libc::ioctl(fd, libc::SECCOMP_IOCTL_NOTIF_SEND, &mut said)
    };
}

fn connect(listener: &OwnedFd, call: &libc::seccomp_notif) -> Result<()> {
    let [fd, at, len, ..] = call.data.args;
    let len = len as u32 as usize;
    if len > LONGEST {
        return Err(Error::from_raw_os_error(libc::EINVAL));
    }
    let process = owned(unsafe {
        // SAFETY: a plain syscall with integers.
        libc::syscall(libc::SYS_pidfd_open, whole(call.pid)?, 0 as c_long)
    })?;
    let socket = owned(unsafe {
        // SAFETY: a live descriptor of the process, and its number there.
        let (process, fd) = (c_long::from(process.as_raw_fd()), fd as c_int);
        libc::syscall(
            libc::SYS_pidfd_getfd,
            process,
            c_long::from(fd),
            0 as c_long,
        )
    })?;
    let mut address = read(call.pid, at, len)?;
    let place = match path_in(&address) {
        Some(path) => Some(own_socket(call.pid, path)?),
        None => None,
    };
    // Still waiting: so all of this was its own, and not that of a later
    // process with its number.
    let mut id = call.id;
    // SAFETY: a live descriptor and the number the request names.
    let waits = unsafe {
        let fd = listener.as_raw_fd();
        libc::ioctl(fd, libc::SECCOMP_IOCTL_NOTIF_ID_VALID, &mut id)
    };
    if waits != 0 {
        return Err(Error::last_os_error());
    }
    if let Some(place) = &place {
        address.truncate(2);
        address.extend(format!("/proc/self/fd/{}\0", place.as_raw_fd()).bytes());
    }
    // SAFETY: a live socket and an address of that length.
    let done = unsafe {
        let (at, len) = (address.as_ptr().cast(), address.len() as libc::socklen_t);
        libc::connect(socket.as_raw_fd(), at, len)
    };
    match done {
        0 => Ok(()),
        _ => Err(Error::last_os_error()),
    }
}

fn owned(fd: c_long) -> Result<OwnedFd> {
    match fd {
        // SAFETY: a new descriptor that nothing else owns.
        0.. => Ok(unsafe { OwnedFd::from_raw_fd(fd as c_int) }),
        _ => Err(Error::last_os_error()),
    }
}

/// The process the thread `thread` belongs to.
fn whole(thread: u32) -> Result<c_long> {
    let status = read_to_string(format!("/proc/{thread}/status"))?;
    let line = status.lines().find_map(|line| line.strip_prefix("Tgid:"));
    let id = line.and_then(|id| id.trim().parse().ok());
    id.ok_or_else(|| Error::from_raw_os_error(libc::ESRCH))
}

/// `len` bytes of its memory.
fn read(thread: u32, at: u64, len: usize) -> Result<Vec<u8>> {
    let mut bytes = vec![0u8; len];
    let here = libc::iovec {
        iov_base: bytes.as_mut_ptr().cast(),
        iov_len: len,
    };
    let there = libc::iovec {
        iov_base: at as *mut c_void,
        iov_len: len,
    };
    // SAFETY: writes at most `len` bytes into `bytes`; the other address is
    // only the kernel's to follow.
    let got = unsafe {
        let thread = thread as libc::pid_t;
        libc::process_vm_readv(thread, &here, 1, &there, 1, 0 as c_ulong)
    };
    match got {
        -1 => Err(Error::last_os_error()),
        got if got as usize == len => Ok(bytes),
        _ => Err(Error::from_raw_os_error(libc::EFAULT)),
    }
}

/// The path a Unix address names; none in an abstract one, which only this
/// sandbox has, or in another kind.
fn path_in(address: &[u8]) -> Option<&[u8]> {
    let (kind, path) = address.split_first_chunk::<2>()?;
    let unix = c_int::from(u16::from_ne_bytes(*kind)) == libc::AF_UNIX;
    let end = path.iter().position(|b| *b == 0).unwrap_or(path.len());
    (unix && end > 0).then(|| &path[..end])
}

/// The socket at `path`, as the thread sees it, if it lies where a command may
/// write.
fn own_socket(thread: u32, path: &[u8]) -> Result<File> {
    let from = if path.starts_with(b"/") {
        "root"
    } else {
        "cwd/"
    };
    let mut at = OsString::from(format!("/proc/{thread}/{from}")).into_vec();
    at.extend(path);
    let at = OsString::from_vec(at);
    let socket = super::handle(at.as_ref(), 0)?;
    if !socket.metadata()?.file_type().is_socket() {
        return Err(Error::from_raw_os_error(libc::ECONNREFUSED));
    }
    // SAFETY: plain numbers; the call fills them in for a live descriptor.
    let (got, place) = unsafe {
        let mut place: libc::statvfs = std::mem::zeroed();
        (libc::fstatvfs(socket.as_raw_fd(), &mut place), place)
    };
    match got == 0 && place.f_flag & libc::ST_RDONLY == 0 {
        true => Ok(socket),
        false => Err(Error::from_raw_os_error(libc::EACCES)),
    }
}

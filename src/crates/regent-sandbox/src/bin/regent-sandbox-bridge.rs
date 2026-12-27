//! The bridge inside the Linux sandbox (Part H, Task 3): Regent's own code,
//! no `socat`. bwrap starts it as PID 1 of the sandbox:
//!
//! `regent-sandbox-bridge <socket> <port> <program> [args...]`
//!
//! - It listens on `127.0.0.1:<port>` in the sandbox's network namespace
//!   (loopback only) and pipes each connection to `<socket>`, bound in from
//!   the host, where Regent pipes it on to the allow-only proxy.
//! - It starts `<program>` under the seccomp filter
//!   (`infra/linux/seccomp.rs`): the command can't open a Unix socket of
//!   its own. The bridge itself stays unfiltered to reach `<socket>`, so it
//!   makes itself non-dumpable: the command can't trace it or read its
//!   memory to borrow that.
//! - It reaps orphans, and exits with the program's status, or when its
//!   stdin (a pipe Regent holds) closes. As PID 1, its exit ends every
//!   process in the sandbox.

#[cfg(target_os = "linux")]
fn main() {
    linux::main()
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("regent-sandbox-bridge runs only inside Regent's Linux sandbox");
    std::process::exit(2);
}

#[cfg(target_os = "linux")]
mod linux {
    use regent_sandbox::infra::linux::seccomp::CommandFilter;
    use std::ffi::OsString;
    use std::fmt::Display;
    use std::io::{self, Read};
    use std::net::{Ipv4Addr, Shutdown, TcpListener, TcpStream};
    use std::os::unix::net::UnixStream;
    use std::os::unix::process::CommandExt;
    use std::path::PathBuf;
    use std::process::{Command, Stdio, exit};
    use std::thread;

    fn die(what: impl Display) -> ! {
        eprintln!("[regent sandbox] {what}; the command did not run");
        exit(126)
    }

    pub fn main() {
        let args: Vec<OsString> = std::env::args_os().skip(1).collect();
        let [socket, port, prog, rest @ ..] = &args[..] else {
            die("usage: regent-sandbox-bridge <socket> <port> <program> [args...]")
        };
        let port: u16 = (port.to_str().and_then(|p| p.parse().ok()))
            .unwrap_or_else(|| die("the bridge was given a bad port"));
        let filter = CommandFilter::new().unwrap_or_else(|e| die(e));
        // SAFETY: prctl with integer arguments, widened as the kernel reads them.
        if unsafe { libc::prctl(libc::PR_SET_DUMPABLE, 0 as libc::c_ulong, 0, 0, 0) } != 0 {
            die(format!(
                "the bridge can't hide itself: {}",
                io::Error::last_os_error()
            ))
        }
        let listener = (TcpListener::bind((Ipv4Addr::LOCALHOST, port)))
            .unwrap_or_else(|e| die(format!("the bridge can't listen on port {port}: {e}")));
        let socket = PathBuf::from(socket);
        thread::spawn(move || serve(listener, socket));
        // Regent closes this pipe on timeout, on cancel, and by dying.
        thread::spawn(|| {
            let _ = io::stdin().read(&mut [0u8; 1]);
            exit(137)
        });
        let mut cmd = Command::new(prog);
        cmd.args(rest).stdin(Stdio::null());
        // SAFETY: between fork and exec the closure makes only prctl
        // syscalls, on memory built before the fork.
        unsafe { cmd.pre_exec(move || filter.install()) };
        // Reaped below with every orphan, by `waitpid(-1)`.
        #[allow(clippy::zombie_processes)]
        let child = (cmd.spawn()).unwrap_or_else(|e| die(format!("couldn't start it: {e}")));
        reap(child.id() as libc::pid_t)
    }

    /// As PID 1, reaps every orphan until the command itself ends.
    fn reap(main: libc::pid_t) -> ! {
        loop {
            let mut status = 0;
            // SAFETY: a plain syscall with a valid out-pointer.
            let pid = unsafe { libc::waitpid(-1, &mut status, 0) };
            if pid == main {
                exit(match libc::WIFEXITED(status) {
                    true => libc::WEXITSTATUS(status),
                    false => 128 + libc::WTERMSIG(status),
                })
            }
            if pid < 0 && io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
                exit(125)
            }
        }
    }

    fn serve(listener: TcpListener, socket: PathBuf) {
        for inside in listener.incoming().flatten() {
            let socket = socket.clone();
            thread::spawn(move || {
                if let Ok(host) = UnixStream::connect(&socket) {
                    pipe(inside, host);
                }
            });
        }
    }

    fn pipe(tcp: TcpStream, unix: UnixStream) {
        let (Ok(mut tcp_in), Ok(mut unix_out)) = (tcp.try_clone(), unix.try_clone()) else {
            return;
        };
        let up = thread::spawn(move || {
            let _ = io::copy(&mut tcp_in, &mut unix_out);
            let _ = unix_out.shutdown(Shutdown::Write);
        });
        let (mut tcp, mut unix) = (tcp, unix);
        let _ = io::copy(&mut unix, &mut tcp);
        let _ = tcp.shutdown(Shutdown::Write);
        let _ = up.join();
    }
}

//! The bridge inside the Linux sandbox (Part H, Task 3): Regent's own code,
//! no `socat`. bwrap starts it as PID 1 of the sandbox:
//!
//! `regent-sandbox-bridge <socket> <port> [--closed <path>]... [--open <path>]...
//! [--door <port> <file>] [--guarded <path>]... -- <program> [args...]`
//!
//! - It looks whether the guarded paths are what they should be
//!   (`infra/linux/places.rs`), and tells Regent that the sandbox stands.
//! - It listens on `127.0.0.1:<port>` in the sandbox's network namespace
//!   (loopback only) and pipes each connection to `<socket>`, bound in from
//!   the host, where Regent pipes it on to the allow-only proxy.
//! - A door is a port that Regent took outside. It opens once a server in here
//!   answers on the same port, and takes its callers in (`infra/linux/door.rs`).
//! - It starts `<program>` under the seccomp filter
//!   (`infra/linux/seccomp.rs`), and under Landlock, which keeps the closed
//!   paths closed (`infra/linux/landlock.rs`). The bridge's other threads stay
//!   free of both, to reach `<socket>` and to make the command's connections
//!   (`infra/linux/connects.rs`), so it makes itself non-dumpable: the command
//!   can't trace it or read its memory to borrow that.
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
    use regent_sandbox::infra::linux::{connects, door, landlock, places};
    use std::ffi::OsString;
    use std::fmt::Display;
    use std::io::{self, Read};
    use std::net::{Ipv4Addr, Shutdown, TcpListener, TcpStream};
    use std::os::fd::OwnedFd;
    use std::os::unix::net::UnixStream;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio, exit};
    use std::sync::mpsc;
    use std::thread;

    fn die(what: impl Display) -> ! {
        eprintln!("[regent sandbox] {what}; the command did not run");
        exit(126)
    }

    struct Args {
        socket: PathBuf,
        port: u16,
        closed: Vec<PathBuf>,
        open: Vec<PathBuf>,
        guarded: Vec<PathBuf>,
        door: Option<(u16, i32)>,
        command: Vec<OsString>,
    }

    fn args() -> Option<Args> {
        let mut words = std::env::args_os().skip(1);
        let (socket, port) = (words.next()?.into(), words.next()?);
        let port = port.to_str()?.parse().ok()?;
        let (mut closed, mut open, mut guarded) = (Vec::new(), Vec::new(), Vec::new());
        let mut door = None;
        loop {
            match words.next()?.to_str()? {
                "--closed" => closed.push(words.next()?.into()),
                "--open" => open.push(words.next()?.into()),
                "--guarded" => guarded.push(words.next()?.into()),
                "--door" => {
                    let mut number = || words.next()?.to_str()?.parse::<i32>().ok();
                    door = Some((number()?.try_into().ok()?, number()?));
                }
                "--" => break,
                _ => return None,
            }
        }
        Some(Args {
            socket,
            port,
            closed,
            open,
            guarded,
            door,
            command: words.collect(),
        })
    }

    pub fn main() {
        let Some(args) = args().filter(|args| !args.command.is_empty()) else {
            die("the bridge was started in a wrong way")
        };
        // SAFETY: nothing here has opened a file yet.
        let received = |file| unsafe { door::received(file) };
        let cant = |e| die(format!("the bridge can't take the door: {e}"));
        let door = (args.door).map(|(port, file)| (port, received(file).unwrap_or_else(cant)));
        alone(if door.is_some() { 4 } else { 3 });
        // SAFETY: prctl with integer arguments, widened as the kernel reads them.
        if unsafe { libc::prctl(libc::PR_SET_DUMPABLE, 0 as libc::c_ulong, 0, 0, 0) } != 0 {
            die(format!(
                "the bridge can't hide itself: {}",
                io::Error::last_os_error()
            ))
        }
        let port = args.port;
        let listener = (TcpListener::bind((Ipv4Addr::LOCALHOST, port)))
            .unwrap_or_else(|e| die(format!("the bridge can't listen on port {port}: {e}")));
        // Regent closes this pipe on timeout, on cancel, and by dying.
        thread::spawn(|| {
            let _ = io::stdin().read(&mut [0u8; 1]);
            exit(137)
        });
        let table = std::fs::read("/proc/self/mountinfo").unwrap_or_default();
        let is_there = |path: &Path| std::fs::symlink_metadata(path).is_ok();
        let table = String::from_utf8_lossy(&table);
        if let Some(path) = places::misplaced(&table, &args.guarded, is_there) {
            // Regent makes the sandbox again.
            let path = path.display();
            die(format!("{path} changed while the sandbox was made"))
        }
        // The first call says that the sandbox stands. Regent hangs up when it
        // knows, and only then does the command start.
        let told = UnixStream::connect(&args.socket).and_then(|mut up| up.read(&mut [0u8; 1]));
        if let Err(e) = told {
            die(format!("Regent doesn't answer: {e}"))
        }
        let socket = args.socket;
        thread::spawn(move || serve(listener, socket));
        if let Some((port, door)) = door {
            thread::spawn(move || door::let_in(door, port, pipe));
        }
        landlock::keep_closed(&args.closed, &args.open);
        let sockets = filter();
        let [program, rest @ ..] = &args.command[..] else {
            exit(126)
        };
        let mut cmd = Command::new(program);
        cmd.args(rest).stdin(Stdio::null());
        // Reaped below with every orphan, by `waitpid(-1)`.
        #[allow(clippy::zombie_processes)]
        let child = (cmd.spawn()).unwrap_or_else(|e| die(format!("couldn't start it: {e}")));
        let code = reap(child.id() as libc::pid_t);
        if code != 0 && !sockets {
            eprintln!(
                "[regent sandbox] on this computer a command can't make Unix sockets (it takes \
                 Linux 5.6, and a kernel.yama.ptrace_scope below 2). Python's process pools, tsx \
                 and Postgres need them."
            );
        }
        exit(code)
    }

    /// Nothing the bridge was started with reaches the command: a file that
    /// Regent had open for writing was still open in it. And when memory runs
    /// out, Linux ends this tree first, not the owner's programs.
    fn alone(first: i32) {
        let (from, last) = (libc::c_long::from(first), libc::c_long::from(u32::MAX));
        // SAFETY: nothing here has opened a file yet, but for the door before them.
        if unsafe { libc::syscall(libc::SYS_close_range, from, last, 0 as libc::c_long) } != 0 {
            // Linux before 5.9.
            let open = std::fs::read_dir("/proc/self/fd").into_iter().flatten();
            let open = open
                .flatten()
                .filter_map(|e| e.file_name().to_str()?.parse().ok());
            let open: Vec<i32> = open.filter(|fd| *fd >= first).collect();
            // SAFETY: as above; the listing itself is closed by now.
            open.into_iter().for_each(|fd| unsafe {
                libc::close(fd);
            });
        }
        // Before the bridge hides itself: then this file is root's.
        let _ = std::fs::write("/proc/self/oom_score_adj", "1000");
    }

    /// Puts the filter on this thread, and so on the command. Returns whether
    /// the command can make Unix sockets.
    fn filter() -> bool {
        if connects::possible() {
            let (tell, told) = mpsc::channel();
            // Before the filter: this thread is free of it.
            thread::spawn(move || told.recv().map(connects::answer));
            if let Ok(calls) = CommandFilter::install_asking() {
                let _ = tell.send(calls);
                return true;
            }
        }
        let closed = CommandFilter::new().and_then(|filter| filter.install());
        closed.unwrap_or_else(|e| die(e));
        false
    }

    /// As PID 1, reaps every orphan until the command itself ends.
    fn reap(main: libc::pid_t) -> i32 {
        loop {
            let mut status = 0;
            // SAFETY: a plain syscall with a valid out-pointer.
            let pid = unsafe { libc::waitpid(-1, &mut status, 0) };
            if pid == main {
                return match libc::WIFEXITED(status) {
                    true => libc::WEXITSTATUS(status),
                    false => 128 + libc::WTERMSIG(status),
                };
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
                    pipe(inside, host.into());
                }
            });
        }
    }

    /// Any stream's file does as a `UnixStream`: to the system they are alike.
    fn pipe(tcp: TcpStream, other: OwnedFd) {
        let unix = UnixStream::from(other);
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

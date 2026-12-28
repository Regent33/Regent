//! Every command gets an unprivileged shell and a private cgroup. Killing
//! the group catches detached descendants, including children using setsid.
use crate::boot::GROUPS;
use crate::policy::{self, Budget};
use crate::runtime::Wire;
use regent_sandbox::infra::linux::seccomp::CommandFilter;
use regent_sandbox::infra::windows::vm_doc::guest_env;
use regent_sandbox::{Frame, Stream};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Read};
use std::os::fd::AsRawFd;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

struct Group(PathBuf);
impl Group {
    fn kill(&self) -> io::Result<()> {
        fs::write(self.0.join("cgroup.kill"), b"1")
    }
}

impl Drop for Group {
    fn drop(&mut self) {
        let _ = self.kill();
        let _ = fs::remove_dir(&self.0);
    }
}

pub struct Running {
    pub pid: libc::pid_t,
    group: Group,
    deadline: Option<Instant>,
    budget: Arc<Budget>,
    readers: [JoinHandle<io::Result<()>>; 2],
}

impl Running {
    // The unique PID 1 wait loop in runtime.rs collects this child.
    #[allow(clippy::zombie_processes)]
    pub fn start(
        id: u64,
        cmd: String,
        cwd: String,
        env: BTreeMap<String, String>,
        timeout_ms: u64,
        wire: &Wire,
    ) -> io::Result<Self> {
        if !policy::workspace_path(&cwd)
            || !policy::permitted(&env, &guest_env())
            || timeout_ms == 0
        {
            return Err(io::Error::other("invalid command context"));
        }
        let cwd = fs::canonicalize(cwd)?;
        if !cwd.starts_with("/work") || !cwd.is_dir() {
            return Err(io::Error::other("invalid workspace"));
        }
        let path = PathBuf::from(GROUPS).join(format!("run-{id}"));
        fs::create_dir(&path)?;
        let group = Group(path);
        let enrollment = File::options()
            .write(true)
            .open(group.0.join("cgroup.procs"))?;
        let filter = CommandFilter::new()?;
        let mut command = Command::new("/bin/sh");
        command
            .env_clear()
            .envs(env)
            .current_dir(cwd)
            .arg("-c")
            .arg(cmd)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0);
        // SAFETY: the pre-exec hook only uses prebuilt values and syscalls.
        // The cgroup descriptor is close-on-exec. No untrusted code runs
        // until the child has joined its group and dropped all privileges.
        unsafe {
            command.pre_exec(move || {
                let limit = libc::rlimit {
                    rlim_cur: 128,
                    rlim_max: 128,
                };
                if libc::write(enrollment.as_raw_fd(), b"0".as_ptr().cast(), 1) != 1
                    || libc::setrlimit(libc::RLIMIT_NPROC, &limit) != 0
                    || libc::setgroups(0, std::ptr::null()) != 0
                    || libc::setgid(1000) != 0
                    || libc::setuid(1000) != 0
                {
                    return Err(io::Error::last_os_error());
                }
                filter.install()
            });
        }
        let mut child = command.spawn()?;
        let budget = Arc::new(Budget::new(1024 * 1024));
        let readers = [
            reader(
                child.stdout.take().unwrap(),
                id,
                Stream::Stdout,
                wire.clone(),
                budget.clone(),
            ),
            reader(
                child.stderr.take().unwrap(),
                id,
                Stream::Stderr,
                wire.clone(),
                budget.clone(),
            ),
        ];
        // Let the host report its own timeout before the guest watchdog acts.
        let ttl = Duration::from_millis(timeout_ms.min(24 * 60 * 60 * 1000) + 500);
        Ok(Self {
            pid: child.id() as _,
            group,
            deadline: Some(Instant::now() + ttl),
            budget,
            readers,
        })
    }

    pub fn kill(&mut self) -> io::Result<()> {
        self.group.kill()?;
        self.deadline = None;
        Ok(())
    }

    pub fn check_timeout(&mut self) -> io::Result<()> {
        if self.deadline.is_some_and(|end| Instant::now() >= end) {
            self.kill()?;
        }
        Ok(())
    }

    pub fn finish(self, id: u64, status: i32, wire: &Wire) -> io::Result<()> {
        self.group.kill()?;
        for reader in self.readers {
            reader
                .join()
                .map_err(|_| io::Error::other("guest output reader failed"))??;
        }
        if self.budget.truncated() {
            wire.diagnostic(id, "\nGuest output truncated at 1 MiB.\n");
        }
        let code = if libc::WIFEXITED(status) {
            libc::WEXITSTATUS(status)
        } else {
            128 + libc::WTERMSIG(status)
        };
        wire.send(Frame::Exit { id, code });
        Ok(())
    }
}

fn reader(
    mut stream: impl Read + Send + 'static,
    id: u64,
    kind: Stream,
    wire: Wire,
    budget: Arc<Budget>,
) -> JoinHandle<io::Result<()>> {
    thread::spawn(move || {
        let mut buf = [0; 16 * 1024];
        loop {
            let n = stream.read(&mut buf)?;
            if n == 0 {
                return Ok(());
            }
            let n = budget.take(n);
            if n > 0 {
                wire.send(Frame::Output {
                    id,
                    stream: kind,
                    bytes: buf[..n].to_vec(),
                });
            }
        }
    })
}

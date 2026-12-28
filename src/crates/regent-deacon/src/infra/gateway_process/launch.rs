//! Starting and stopping the gateway's program.

use super::{Report, State, Status, Trouble, is_held, pid_file, read, status, write};
use crate::infra::env_file;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub const PROGRAM: &str = "regent-gateway";

/// How long a start may take before the owner sees "starting" and goes on.
const PATIENCE: Duration = Duration::from_secs(10);
const LOOK_EVERY: Duration = Duration::from_millis(100);

/// The gateway's program: the one that came with this Regent.
pub(super) fn program() -> Option<PathBuf> {
    let named = std::env::var_os("REGENT_GATEWAY_PATH").map(PathBuf::from);
    let name = format!("{PROGRAM}{}", std::env::consts::EXE_SUFFIX);
    let beside = std::env::current_exe().ok()?.with_file_name(name);
    named
        .into_iter()
        .chain([beside])
        .find(|path| path.is_file())
}

/// Starts this home's gateway unless it is up, and waits until it says how it
/// went. Blocks; call it off the async threads.
#[must_use]
pub fn start(home: &Path) -> Status {
    let now = status(home);
    if matches!(now.report.state, State::Running | State::Starting) {
        return now;
    }
    // Written down, so that everybody who looks later sees why.
    let failed = |code: &str, detail: String| {
        let _ = write(home, 0, &Report::failed(Trouble::new(code, None, detail)));
        status(home)
    };
    let Some(program) = program() else {
        return failed("no_program", PROGRAM.to_owned());
    };
    let _ = std::fs::remove_file(pid_file(home));
    let mut child = match spawn(&program, home) {
        Ok(child) => child,
        Err(error) => return failed("no_program", error.to_string()),
    };
    let since = Instant::now();
    while since.elapsed() < PATIENCE {
        let ended = matches!(child.try_wait(), Ok(Some(_)) | Err(_));
        let said = status(home);
        if ended || matches!(said.report.state, State::Running | State::Failed) {
            // Ended without a word: the last line of its log is all there is.
            if ended && said.report.state == State::Stopped {
                return failed("ended", last_words(home));
            }
            break;
        }
        std::thread::sleep(LOOK_EVERY);
    }
    // Somebody has to hear that it ended, or it stays listed as if it ran.
    std::thread::spawn(move || child.wait());
    status(home)
}

fn log_file(home: &Path) -> PathBuf {
    home.join("logs").join("gateway.log")
}

/// The last thing the gateway wrote, for a start that failed without a report.
pub(super) fn last_words(home: &Path) -> String {
    let log = std::fs::read(log_file(home)).unwrap_or_default();
    let log = String::from_utf8_lossy(&log);
    let last = log.lines().rev().find(|line| !line.trim().is_empty());
    last.unwrap_or_default().trim().chars().take(300).collect()
}

/// The gateway outlives whoever starts it, the App or a terminal, and shows no
/// window. What came from `.env` is left out of its environment: it reads the
/// file itself, as it is now.
fn spawn(program: &Path, home: &Path) -> std::io::Result<std::process::Child> {
    std::fs::create_dir_all(home.join("logs"))?;
    let log = File::create(log_file(home))?;
    let mut command = Command::new(program);
    command
        .env("REGENT_HOME", home)
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log);
    for name in env_file::not_for_a_child() {
        command.env_remove(name);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP: Ctrl + C in the terminal
        // it was started from isn't for it.
        command.creation_flags(0x0800_0000 | 0x0000_0200);
        keep_own_pipes();
    }
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    command.spawn()
}

/// Windows hands a new program every handle marked as inheritable, and this
/// engine's own pipes are: they came that way from the App or the terminal. The
/// gateway would hold them open for days, and whoever reads them would wait for
/// an engine that is long gone.
#[cfg(windows)]
fn keep_own_pipes() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetStdHandle(which: u32) -> isize;
        fn SetHandleInformation(handle: isize, mask: u32, flags: u32) -> i32;
    }
    const HANDLE_FLAG_INHERIT: u32 = 1;
    // Standard input, output and error.
    for which in [-10_i32, -11, -12] {
        // SAFETY: plain Win32 calls; a handle that isn't there is refused.
        unsafe {
            let handle = GetStdHandle(which.cast_unsigned());
            SetHandleInformation(handle, HANDLE_FLAG_INHERIT, 0);
        }
    }
}

/// Stops this home's gateway and waits until it is gone.
pub fn stop(home: &Path) -> Result<Status, String> {
    let running = match read(home) {
        Some((pid, Some(_))) if is_held(home) => Some(pid),
        Some((pid, None)) if is_older_gateway(pid) => Some(pid),
        _ => None,
    };
    if let Some(pid) = running {
        end(pid)?;
        let since = Instant::now();
        while is_held(home) {
            if since.elapsed() > PATIENCE {
                return Err(format!("the gateway (process {pid}) did not stop"));
            }
            std::thread::sleep(LOOK_EVERY);
        }
    }
    // No file, no "it ended by itself" the next time somebody looks.
    let _ = std::fs::remove_file(pid_file(home));
    Ok(status(home))
}

/// Whether process `pid` is a gateway from before there was a lock. Both must
/// fit, the number and the name: the number may have been given away since.
pub(super) fn is_older_gateway(pid: u32) -> bool {
    let listed = if cfg!(windows) {
        let filter = format!("PID eq {pid}");
        quiet("tasklist")
            .args(["/FI", &filter, "/FO", "CSV", "/NH"])
            .output()
    } else {
        quiet("ps")
            .args(["-p", &pid.to_string(), "-o", "comm="])
            .output()
    };
    listed.is_ok_and(|out| String::from_utf8_lossy(&out.stdout).contains(PROGRAM))
}

/// Ends the process and, on Windows, what it started.
fn end(pid: u32) -> Result<(), String> {
    let pid = pid.to_string();
    let done = if cfg!(windows) {
        quiet("taskkill").args(["/PID", &pid, "/T", "/F"]).output()
    } else {
        quiet("kill").args(["-TERM", &pid]).output()
    };
    match done {
        Ok(out) if out.status.success() => Ok(()),
        Ok(out) => Err(String::from_utf8_lossy(&out.stderr).trim().to_owned()),
        Err(error) => Err(error.to_string()),
    }
}

/// A system tool, without the window Windows would flash for it.
fn quiet(tool: &str) -> Command {
    #[allow(unused_mut)]
    let mut command = Command::new(tool);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000);
    command
}

//! The wire to the hidden browser: two pipes that only Regent and that browser
//! hold. A debugging port on this computer asks for no password, so any program
//! could use it, also a command in the sandbox: it had the browser read a closed
//! file (blind audit 2026-12-28).

use regent_kernel::helper::helper;
use std::io::{self, PipeReader, PipeWriter};
use std::path::Path;
use tokio::process::{Child, Command};

/// Starts `exe` with an end of each pipe. `fill` adds the rest of the command.
/// The browser ends by itself once Regent's ends are gone.
pub(super) fn spawn(
    exe: &Path,
    fill: impl FnOnce(&mut Command),
) -> io::Result<(Child, PipeReader, PipeWriter)> {
    let (their_in, to) = io::pipe()?;
    let (from, their_out) = io::pipe()?;
    #[cfg(windows)]
    let mut cmd = {
        let mut cmd = Command::from(helper(exe));
        let ends = [inherited(&their_in)?, inherited(&their_out)?];
        cmd.arg(format!(
            "--remote-debugging-io-pipes={},{}",
            ends[0], ends[1]
        ))
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null());
        cmd
    };
    // Elsewhere the browser reads from 3 and writes to 4. The shell puts the
    // pipes there and becomes the browser.
    #[cfg(not(windows))]
    let mut cmd = {
        let mut cmd = Command::from(helper("/bin/sh"));
        cmd.args(["-c", r#"exec "$0" "$@" 3<&0 4>&1 </dev/null >/dev/null"#])
            .arg(exe)
            .stdin(their_in)
            .stdout(their_out);
        cmd
    };
    cmd.arg("--remote-debugging-pipe");
    fill(&mut cmd);
    Ok((cmd.spawn()?, from, to))
}

/// Lets a child have this handle, under the number it has here. A sandboxed
/// command never gets it: that one is started with a list of its own three.
#[cfg(windows)]
fn inherited(end: &impl std::os::windows::io::AsRawHandle) -> io::Result<usize> {
    const HANDLE_FLAG_INHERIT: u32 = 1;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetHandleInformation(handle: *mut std::ffi::c_void, mask: u32, flags: u32) -> i32;
    }
    let handle = end.as_raw_handle();
    // SAFETY: a live handle we own.
    match unsafe { SetHandleInformation(handle, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT) } {
        0 => Err(io::Error::last_os_error()),
        _ => Ok(handle as usize),
    }
}

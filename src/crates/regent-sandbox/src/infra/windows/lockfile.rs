//! Cross-process locks on files in `$REGENT_HOME/sandbox`, which no sandbox
//! can open (sandbox critic r2 I4). A named mutex had a guessable name any
//! sandbox could create and hold, stalling every Regent process forever; a
//! file under a Medium no-read-up label can't even be opened from Low, and
//! the wait is bounded.

use super::security::{label_of, set};
use super::spec::DENIED_DIR_LABEL;
use super::sys::{Handle, check, wide};
use std::io;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{
    ERROR_LOCK_VIOLATION, GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
    LOCKFILE_EXCLUSIVE_LOCK, LOCKFILE_FAIL_IMMEDIATELY, LockFileEx, OPEN_ALWAYS,
};
use windows_sys::Win32::System::IO::OVERLAPPED;

/// How long a lock waits. A first grant on a 50,000-file workspace holds
/// the journal's lock about 5 s.
pub(super) const WAIT: Duration = Duration::from_secs(60);

/// `$REGENT_HOME/sandbox`, made if missing, wearing its own no-read-up
/// label (so the owner's "remove the labels" on the home leaves it).
pub(super) fn state_dir(regent_home: &Path) -> io::Result<PathBuf> {
    let dir = regent_home.join("sandbox");
    std::fs::create_dir_all(&dir)?;
    let path = wide(&dir);
    if !label_of(&path)?.contains(&DENIED_DIR_LABEL[2..]) {
        set(&path, None, Some(DENIED_DIR_LABEL))?;
    }
    Ok(dir)
}

/// An exclusive lock on a file, released when dropped (closing the handle
/// releases it, also when the process dies).
pub(super) struct FileLock(#[allow(dead_code)] Handle);

/// Locks `path` (made if missing), waiting at most `wait`.
pub(super) fn lock(path: &Path, wait: Duration) -> io::Result<FileLock> {
    let name = wide(path);
    // SAFETY: a NUL-terminated name; default security (inherited label).
    let h = Handle(unsafe {
        CreateFileW(
            name.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            null(),
            OPEN_ALWAYS,
            FILE_ATTRIBUTE_NORMAL,
            null_mut(),
        )
    });
    if h.0.is_null() || h.0 == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    let started = Instant::now();
    loop {
        // SAFETY: an all-zero OVERLAPPED locks from offset 0.
        let mut at: OVERLAPPED = unsafe { std::mem::zeroed() };
        let flags = LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY;
        // SAFETY: a live file handle; one byte at offset 0.
        match check(unsafe { LockFileEx(h.0, flags, 0, 1, 0, &mut at) }) {
            Ok(()) => return Ok(FileLock(h)),
            Err(e) if e.raw_os_error() != Some(ERROR_LOCK_VIOLATION as i32) => return Err(e),
            Err(_) if started.elapsed() >= wait => {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    format!(
                        "another Regent process has held {} for over {} s",
                        path.display(),
                        wait.as_secs()
                    ),
                ));
            }
            Err(_) => std::thread::sleep(Duration::from_millis(10)),
        }
    }
}

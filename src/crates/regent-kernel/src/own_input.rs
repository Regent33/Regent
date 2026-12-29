//! What is sent to Regent is for Regent.
//!
//! A program gets the input of the one that starts it, unless it is given
//! another. For the engine that is the pipe with every request of the App in it.
//! Whatever the agent ran could read along, and on Windows it could stand still
//! for ever: git asks what its input is, and gets no answer while the engine
//! reads from it. Once, here, instead of at each of the places that start a
//! program.

use std::fs::File;
use std::io;

/// Takes the input. Every program started from now on finds an empty one. Call
/// it once, before the first read.
pub fn take() -> io::Result<File> {
    // A copy, because the one it came with is handed on to every program.
    #[cfg(windows)]
    let own = std::os::windows::io::AsHandle::as_handle(&io::stdin()).try_clone_to_owned()?;
    #[cfg(unix)]
    let own = std::os::fd::AsFd::as_fd(&io::stdin()).try_clone_to_owned()?;
    empty()?;
    Ok(File::from(own))
}

#[cfg(windows)]
fn empty() -> io::Result<()> {
    use std::os::windows::io::{AsRawHandle as _, FromRawHandle as _, IntoRawHandle as _};
    use std::os::windows::io::{OwnedHandle, RawHandle};

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetStdHandle(which: u32, handle: RawHandle) -> i32;
    }
    const INPUT: u32 = -10_i32 as u32;

    let before = io::stdin().as_raw_handle();
    let nothing = File::open("NUL")?.into_raw_handle();
    // SAFETY: a handle that is open, and stays open for as long as we run.
    if unsafe { SetStdHandle(INPUT, nothing) } == 0 {
        return Err(io::Error::last_os_error());
    }
    if !before.is_null() {
        // SAFETY: it was this process's input, and nothing uses it any more.
        // Left open, every program would still get it, only without its name.
        drop(unsafe { OwnedHandle::from_raw_handle(before) });
    }
    Ok(())
}

#[cfg(unix)]
fn empty() -> io::Result<()> {
    use std::os::fd::AsRawFd as _;

    unsafe extern "C" {
        fn dup2(from: i32, to: i32) -> i32;
    }

    let nothing = File::open("/dev/null")?;
    // SAFETY: both numbers are open files of this process.
    if unsafe { dup2(nothing.as_raw_fd(), 0) } < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

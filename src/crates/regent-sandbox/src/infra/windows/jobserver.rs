//! How many programs one build starts at a time. Cargo counts that with a named
//! semaphore, which it makes itself unless it is told of one. What a sandbox
//! makes its own children can't open for writing, so it gets one of Regent's.

use super::security::sd_from_sddl;
use super::sys::{Handle, wide};
use std::io;
use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;
use windows_sys::Win32::System::Threading::CreateSemaphoreW;

/// What `CARGO_MAKEFLAGS` says about it.
pub(super) fn told(own: &str) -> String {
    format!("-j --jobserver-fds=regent-{own} --jobserver-auth=regent-{own}")
}

/// Held for one command: one that was killed in the middle of a build leaves
/// its places taken.
pub(super) fn open(user: &str, own: &str) -> io::Result<Handle> {
    let all = "0x1f0003";
    let sddl = format!("D:(A;;{all};;;SY)(A;;{all};;;{user})(A;;{all};;;{own})S:(ML;;NW;;;LW)");
    let sd = sd_from_sddl(&sddl)?;
    let attributes = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: sd.0,
        bInheritHandle: 0,
    };
    let places = std::thread::available_parallelism().map_or(4, |n| n.get() as i32);
    let name = wide(format!("regent-{own}"));
    // SAFETY: valid attributes and a NUL-terminated name.
    let made = unsafe { CreateSemaphoreW(&attributes, places, places, name.as_ptr()) };
    match made.is_null() {
        true => Err(io::Error::last_os_error()),
        false => Ok(Handle(made)),
    }
}

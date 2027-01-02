//! Keeps a sandbox's hands off Regent's own programs while one runs.

use super::security::sd_from_sddl;
use super::spec::OWN_LABEL;
use super::sys::{Handle, check};
use std::io;
use std::sync::OnceLock;
use windows_sys::Win32::Security::{LABEL_SECURITY_INFORMATION, SetKernelObjectSecurity};
use windows_sys::Win32::Storage::FileSystem::WRITE_OWNER;
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcess};

/// Puts [`OWN_LABEL`] on this process, once: every program of Regent's that
/// runs a sandbox does.
pub(super) fn guard_own_process() -> io::Result<()> {
    static DONE: OnceLock<()> = OnceLock::new();
    if DONE.get().is_some() {
        return Ok(());
    }
    let sd = sd_from_sddl(OWN_LABEL)?;
    // SAFETY: the pseudo-handle of our own process and a valid descriptor.
    check(unsafe {
        SetKernelObjectSecurity(GetCurrentProcess(), LABEL_SECURITY_INFORMATION, sd.0)
    })?;
    let _ = DONE.set(());
    Ok(())
}

/// The same for Regent's other programs that run now: the terminal app, the
/// App, the voice server, the gateway. They run no sandbox themselves, or
/// can't say so of another's. One that can't be opened is left.
pub(super) fn guard_the_others() {
    let Ok(sd) = sd_from_sddl(OWN_LABEL) else {
        return;
    };
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    // SAFETY: plain Win32 calls on a snapshot and handles that `Handle`
    // closes; `entry` has its size set.
    unsafe {
        let all = Handle(CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0));
        let mut more = Process32FirstW(all.0, &mut entry);
        while more != 0 {
            let name = String::from_utf16_lossy(&entry.szExeFile[..6]);
            if name.eq_ignore_ascii_case("regent") {
                let other = Handle(OpenProcess(WRITE_OWNER, 0, entry.th32ProcessID));
                if !other.0.is_null() {
                    SetKernelObjectSecurity(other.0, LABEL_SECURITY_INFORMATION, sd.0);
                }
            }
            more = Process32NextW(all.0, &mut entry);
        }
    }
}

//! Small owned wrappers over Win32 handles and allocations.

use std::ffi::{OsStr, c_void};
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE, LocalFree};
use windows_sys::Win32::Security::Authorization::{
    ACCESS_MODE, ConvertStringSidToSidW, EXPLICIT_ACCESS_W, NO_MULTIPLE_TRUSTEE, SetEntriesInAclW,
    TRUSTEE_IS_SID, TRUSTEE_IS_UNKNOWN, TRUSTEE_W,
};
use windows_sys::Win32::Security::{
    ACCESS_DENIED_ACE, ACE_FLAGS, ACL, DeleteAce, EqualSid, GetAce, PSID,
};
use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows_sys::core::BOOL;

/// A kernel handle, closed on drop. Kernel handles may be used from any
/// thread, hence `Send` and `Sync`.
pub(super) struct Handle(pub HANDLE);

// SAFETY: a kernel handle is a process-wide index, valid on every thread.
unsafe impl Send for Handle {}
unsafe impl Sync for Handle {}

impl Handle {
    /// Gives the handle up without closing it.
    pub fn into_raw(self) -> HANDLE {
        let h = self.0;
        std::mem::forget(self);
        h
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() && self.0 != INVALID_HANDLE_VALUE {
            // SAFETY: we own the handle and close it once.
            unsafe { CloseHandle(self.0) };
        }
    }
}

/// A `LocalAlloc`ed buffer (a SID, an ACL, a security descriptor), freed on
/// drop.
pub(super) struct Local(pub *mut c_void);

// SAFETY: plain heap memory, only read after it is filled.
unsafe impl Send for Local {}
unsafe impl Sync for Local {}

impl Drop for Local {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: the buffer came from a Win32 call that LocalAllocs it.
            unsafe { LocalFree(self.0) };
        }
    }
}

/// A SID parsed from its `S-1-...` text.
pub(super) struct Sid(Local);

impl Sid {
    pub fn parse(text: &str) -> io::Result<Self> {
        let w = wide(text);
        let mut sid: PSID = null_mut();
        // SAFETY: `w` is NUL-terminated; the SID is LocalAlloced for us.
        check(unsafe { ConvertStringSidToSidW(w.as_ptr(), &mut sid) })?;
        Ok(Self(Local(sid)))
    }

    pub fn as_psid(&self) -> PSID {
        self.0.0
    }
}

/// One ACE to merge with `SetEntriesInAclW`, naming its trustee by SID.
pub(super) fn ace(
    sid: PSID,
    rights: u32,
    mode: ACCESS_MODE,
    inherit: ACE_FLAGS,
) -> EXPLICIT_ACCESS_W {
    EXPLICIT_ACCESS_W {
        grfAccessPermissions: rights,
        grfAccessMode: mode,
        grfInheritance: inherit,
        Trustee: TRUSTEE_W {
            pMultipleTrustee: null_mut(),
            MultipleTrusteeOperation: NO_MULTIPLE_TRUSTEE,
            TrusteeForm: TRUSTEE_IS_SID,
            TrusteeType: TRUSTEE_IS_UNKNOWN,
            ptstrName: sid.cast(),
        },
    }
}

/// `old` (null for none) with `entries` merged in, as a new LocalAlloced ACL.
pub(super) fn merged_acl(entries: &[EXPLICIT_ACCESS_W], old: *const ACL) -> io::Result<Local> {
    let mut out: *mut ACL = null_mut();
    // SAFETY: the entries and `old` are valid for the call.
    win32(unsafe { SetEntriesInAclW(entries.len() as u32, entries.as_ptr(), old, &mut out) })?;
    Ok(Local(out.cast()))
}

/// winnt.h; windows-sys keeps it behind a feature we need nothing else from.
const ACCESS_DENIED_ACE_TYPE: u32 = 1;

/// Takes what denies `sid` out of our copy of a list: revoking takes only what
/// allows.
pub(super) fn undeny(acl: *mut ACL, sid: &Sid) {
    if acl.is_null() {
        return;
    }
    // SAFETY: a valid ACL of our own, from `GetNamedSecurityInfoW`; each entry
    // begins with its header, and one that denies has its SID behind its mask.
    unsafe {
        for at in (0..u32::from((*acl).AceCount)).rev() {
            let mut ace = null_mut();
            if GetAce(acl, at, &mut ace) == 0 {
                continue;
            }
            let ace = ace.cast::<ACCESS_DENIED_ACE>();
            let denies = u32::from((*ace).Header.AceType) == ACCESS_DENIED_ACE_TYPE;
            if denies && EqualSid((&raw mut (*ace).SidStart).cast(), sid.as_psid()) != 0 {
                DeleteAce(acl, at);
            }
        }
    }
}

/// `s` as a NUL-terminated UTF-16 string.
pub(super) fn wide(s: impl AsRef<OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain([0]).collect()
}

/// `Ok` for a nonzero BOOL, else the thread's last error.
pub(super) fn check(ok: BOOL) -> io::Result<()> {
    if ok != 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

/// `Ok` for `ERROR_SUCCESS`, else that Win32 error.
pub(super) fn win32(rc: u32) -> io::Result<()> {
    match rc {
        0 => Ok(()),
        rc => Err(io::Error::from_raw_os_error(rc as i32)),
    }
}

/// `C:\Windows\System32`, asked of the OS rather than read from `PATH`.
pub(super) fn system_dir() -> io::Result<PathBuf> {
    let mut buf = [0u16; 260];
    // SAFETY: the buffer and its length match.
    let n = unsafe { GetSystemDirectoryW(buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if n == 0 || n >= buf.len() {
        return Err(io::Error::last_os_error());
    }
    Ok(PathBuf::from(String::from_utf16_lossy(&buf[..n])))
}

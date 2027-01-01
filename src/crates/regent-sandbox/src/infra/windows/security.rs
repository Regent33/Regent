//! Reading and changing one path's DACL and integrity label. Each change is
//! one `SetNamedSecurityInfoW` call, which also carries it to everything
//! under a folder.

use super::spec::OWN_LABEL;
use super::sys::{Handle, Local, Sid, ace, check, merged_acl, wide, win32};
use super::token;
use crate::domain::paths;
use std::ffi::OsString;
use std::io;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use std::ptr::null_mut;
use std::sync::OnceLock;
use windows_sys::Win32::Foundation::ERROR_ACCESS_DENIED;
use windows_sys::Win32::Security::Authorization::{
    ACCESS_MODE, ConvertSecurityDescriptorToStringSecurityDescriptorW,
    ConvertStringSecurityDescriptorToSecurityDescriptorW, GRANT_ACCESS, GetNamedSecurityInfoW,
    SDDL_REVISION_1, SE_FILE_OBJECT, SetNamedSecurityInfoW,
};
use windows_sys::Win32::Security::{
    ACL, DACL_SECURITY_INFORMATION, GetSecurityDescriptorControl, GetSecurityDescriptorSacl,
    LABEL_SECURITY_INFORMATION, NO_INHERITANCE, PROTECTED_DACL_SECURITY_INFORMATION,
    SE_DACL_PROTECTED, SUB_CONTAINERS_AND_OBJECTS_INHERIT, SetKernelObjectSecurity,
    UNPROTECTED_DACL_SECURITY_INFORMATION,
};
use windows_sys::Win32::Storage::FileSystem::{
    DELETE, FILE_GENERIC_EXECUTE, FILE_GENERIC_READ, FILE_GENERIC_WRITE, WRITE_OWNER,
};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcess};

const MODIFY: u32 = FILE_GENERIC_READ | FILE_GENERIC_WRITE | FILE_GENERIC_EXECUTE | DELETE;

/// Grants or revokes the SID's inherited Modify ACE (keeping the DACL's
/// inheritance as it was) and/or sets the label from SDDL.
///
/// A label takes the right to change the owner. On a second drive people may
/// only "modify", so no command ran in a project there (2027-01-01). Whoever
/// owns the folder may give themselves that right, and keeps it: the sandbox
/// gains nothing from it, in a home folder people have it anyway.
pub(super) fn set(
    path: &[u16],
    dacl: Option<(&Sid, ACCESS_MODE)>,
    label: Option<&str>,
) -> io::Result<()> {
    let dacl = dacl.map(|(sid, mode)| (sid, MODIFY, mode));
    match write(path, dacl, label) {
        Err(e) if label.is_some() && is_denied(&e) => {
            let me = token::user_sid()?;
            let mine = Sid::parse(&me)?;
            let given = write(path, Some((&mine, WRITE_OWNER, GRANT_ACCESS)), None);
            given.map_err(|e| match is_denied(&e) {
                true => not_theirs(path, &me),
                false => e,
            })?;
            write(path, dacl, label)
        }
        done => done,
    }
}

fn plain(path: &[u16]) -> PathBuf {
    OsString::from_wide(path.strip_suffix(&[0]).unwrap_or(path)).into()
}

fn is_denied(e: &io::Error) -> bool {
    e.raw_os_error() == Some(ERROR_ACCESS_DENIED as i32)
}

fn not_theirs(path: &[u16], me: &str) -> io::Error {
    let path = paths::normalize(&plain(path).to_string_lossy());
    io::Error::other(format!(
        "{path} belongs to another Windows account, often the one from before Windows was \
         installed again, and this one may not change its rights. This puts it right once and \
         for all, in a terminal opened as administrator: \
         icacls \"{path}\" /grant \"*{me}:(OI)(CI)F\""
    ))
}

/// [`set`] in one call, with these rights for the SID.
fn write(
    path: &[u16],
    dacl: Option<(&Sid, u32, ACCESS_MODE)>,
    label: Option<&str>,
) -> io::Result<()> {
    let mut info = 0;
    let label_sd = label.map(sd_from_sddl).transpose()?;
    let mut sacl: *mut ACL = null_mut();
    if let Some(sd) = &label_sd {
        let (mut present, mut defaulted) = (0, 0);
        // SAFETY: a valid descriptor; the SACL points into it.
        check(unsafe { GetSecurityDescriptorSacl(sd.0, &mut present, &mut sacl, &mut defaulted) })?;
        info |= LABEL_SECURITY_INFORMATION;
    }
    let new_dacl = match dacl {
        Some((sid, rights, mode)) => {
            let (acl, inheritance) = changed_dacl(path, sid, rights, mode)?;
            info |= DACL_SECURITY_INFORMATION | inheritance;
            acl
        }
        None => Local(null_mut()),
    };
    // SAFETY: the ACLs are valid (null when not set) for the call.
    win32(unsafe {
        SetNamedSecurityInfoW(
            path.as_ptr(),
            SE_FILE_OBJECT,
            info,
            null_mut(),
            null_mut(),
            new_dacl.0.cast(),
            sacl,
        )
    })
}

/// The path's DACL with the SID's ACE granted or revoked, and the flag that
/// keeps its inheritance as it was (without it, inheritance turns back on).
fn changed_dacl(
    path: &[u16],
    sid: &Sid,
    rights: u32,
    mode: ACCESS_MODE,
) -> io::Result<(Local, u32)> {
    let mut old: *mut ACL = null_mut();
    let sd = descriptor(path, DACL_SECURITY_INFORMATION, &mut old)?;
    // Windows drops an entry that a file could hand down.
    let inherit = match plain(path).is_dir() {
        true => SUB_CONTAINERS_AND_OBJECTS_INHERIT,
        false => NO_INHERITANCE,
    };
    let entry = ace(sid.as_psid(), rights, mode, inherit);
    let (mut control, mut revision) = (0u16, 0u32);
    // SAFETY: a valid descriptor.
    check(unsafe { GetSecurityDescriptorControl(sd.0, &mut control, &mut revision) })?;
    let inheritance = match control & SE_DACL_PROTECTED != 0 {
        true => PROTECTED_DACL_SECURITY_INFORMATION,
        false => UNPROTECTED_DACL_SECURITY_INFORMATION,
    };
    Ok((merged_acl(&[entry], old)?, inheritance))
}

/// The path's label as SDDL, or `S:` (an empty SACL) when it has none.
pub(super) fn label_of(path: &[u16]) -> io::Result<String> {
    let sd = descriptor(path, LABEL_SECURITY_INFORMATION, &mut null_mut())?;
    let (mut text, mut len) = (null_mut::<u16>(), 0u32);
    // SAFETY: a valid descriptor; the string is LocalAlloced for us.
    check(unsafe {
        ConvertSecurityDescriptorToStringSecurityDescriptorW(
            sd.0,
            SDDL_REVISION_1,
            LABEL_SECURITY_INFORMATION,
            &mut text,
            &mut len,
        )
    })?;
    let owned = Local(text.cast());
    // SAFETY: `len` UTF-16 units at `text`, alive while `owned` is.
    let s = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(text, len as usize) });
    drop(owned);
    let s = s.trim_end_matches('\0');
    Ok(if s.is_empty() { "S:" } else { s }.to_string())
}

/// The descriptor for `info`; `dacl` is pointed into it when asked for.
fn descriptor(path: &[u16], info: u32, dacl: &mut *mut ACL) -> io::Result<Local> {
    let mut sd = Local(null_mut());
    let want_dacl = info & DACL_SECURITY_INFORMATION != 0;
    // SAFETY: out-pointers are valid; `sd` owns what they point into.
    win32(unsafe {
        GetNamedSecurityInfoW(
            path.as_ptr(),
            SE_FILE_OBJECT,
            info,
            null_mut(),
            null_mut(),
            if want_dacl {
                dacl as *mut _
            } else {
                null_mut()
            },
            null_mut(),
            &mut sd.0,
        )
    })?;
    Ok(sd)
}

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

fn sd_from_sddl(sddl: &str) -> io::Result<Local> {
    let w = wide(sddl);
    let mut sd = Local(null_mut());
    // SAFETY: a NUL-terminated string; the descriptor is LocalAlloced.
    check(unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            w.as_ptr(),
            SDDL_REVISION_1,
            &mut sd.0,
            null_mut(),
        )
    })?;
    Ok(sd)
}

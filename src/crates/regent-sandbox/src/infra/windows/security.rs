//! Reading and changing one path's DACL and integrity label. Each change is
//! one `SetNamedSecurityInfoW` call, which also carries it to everything
//! under a folder.

use super::sys::{Local, Sid, ace, check, merged_acl, undeny, wide, win32};
use super::token;
use crate::domain::paths;
use std::ffi::OsString;
use std::io;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::ERROR_ACCESS_DENIED;
use windows_sys::Win32::Security::Authorization::{
    ACCESS_MODE, ConvertSecurityDescriptorToStringSecurityDescriptorW,
    ConvertStringSecurityDescriptorToSecurityDescriptorW, GRANT_ACCESS, GetNamedSecurityInfoW,
    REVOKE_ACCESS, SDDL_REVISION_1, SE_FILE_OBJECT, SE_OBJECT_TYPE, SetNamedSecurityInfoW,
};
use windows_sys::Win32::Security::{
    ACL, DACL_SECURITY_INFORMATION, GetSecurityDescriptorControl, GetSecurityDescriptorSacl,
    LABEL_SECURITY_INFORMATION, NO_INHERITANCE, PROTECTED_DACL_SECURITY_INFORMATION,
    PSECURITY_DESCRIPTOR, SE_DACL_PROTECTED, SUB_CONTAINERS_AND_OBJECTS_INHERIT,
    UNPROTECTED_DACL_SECURITY_INFORMATION,
};
use windows_sys::Win32::Storage::FileSystem::{
    DELETE, FILE_GENERIC_EXECUTE, FILE_GENERIC_READ, FILE_GENERIC_WRITE, WRITE_OWNER,
};

/// What one SID gets, is denied or loses.
pub(super) type Entry<'a> = (&'a Sid, u32, ACCESS_MODE);

pub(super) const MODIFY: u32 =
    FILE_GENERIC_READ | FILE_GENERIC_WRITE | FILE_GENERIC_EXECUTE | DELETE;

/// Changes what these SIDs may (inherited, the DACL's own inheritance as it
/// was) and/or sets the label from SDDL.
///
/// A label takes the right to change the owner. On a second drive people may
/// only "modify", so no command ran in a project there (2027-01-01). Whoever
/// owns the folder may give themselves that right, and keeps it: the sandbox
/// gains nothing from it, in a home folder people have it anyway.
pub(super) fn set(path: &[u16], dacl: &[Entry], label: Option<&str>) -> io::Result<()> {
    set_on(SE_FILE_OBJECT, path, dacl, label)
}

/// The same for another kind of thing with a name: a registry key.
pub(super) fn set_on(
    kind: SE_OBJECT_TYPE,
    path: &[u16],
    dacl: &[Entry],
    label: Option<&str>,
) -> io::Result<()> {
    match write(kind, path, dacl, label) {
        Err(e) if label.is_some() && is_denied(&e) => {
            let me = token::user_sid()?;
            let mine = Sid::parse(&me)?;
            let given = write(kind, path, &[(&mine, WRITE_OWNER, GRANT_ACCESS)], None);
            given.map_err(|e| match is_denied(&e) {
                true => not_theirs(path, &me),
                false => e,
            })?;
            write(kind, path, dacl, label)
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

/// [`set`] in one call.
fn write(
    kind: SE_OBJECT_TYPE,
    path: &[u16],
    dacl: &[Entry],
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
        [] => Local(null_mut()),
        entries => {
            let (acl, inheritance) = changed_dacl(kind, path, entries)?;
            info |= DACL_SECURITY_INFORMATION | inheritance;
            acl
        }
    };
    // SAFETY: the ACLs are valid (null when not set) for the call.
    win32(unsafe {
        SetNamedSecurityInfoW(
            path.as_ptr(),
            kind,
            info,
            null_mut(),
            null_mut(),
            new_dacl.0.cast(),
            sacl,
        )
    })
}

/// The path's DACL with these entries changed, and the flag that
/// keeps its inheritance as it was (without it, inheritance turns back on).
fn changed_dacl(kind: SE_OBJECT_TYPE, path: &[u16], entries: &[Entry]) -> io::Result<(Local, u32)> {
    let mut old: *mut ACL = null_mut();
    let sd = descriptor(kind, path, DACL_SECURITY_INFORMATION, &mut old)?;
    // Windows drops an entry that a file could hand down.
    let inherit = match kind != SE_FILE_OBJECT || plain(path).is_dir() {
        true => SUB_CONTAINERS_AND_OBJECTS_INHERIT,
        false => NO_INHERITANCE,
    };
    let changes: Vec<_> = (entries.iter())
        .map(|(sid, rights, mode)| ace(sid.as_psid(), *rights, *mode, inherit))
        .collect();
    for (sid, ..) in entries.iter().filter(|(.., mode)| *mode == REVOKE_ACCESS) {
        undeny(old, sid);
    }
    let (mut control, mut revision) = (0u16, 0u32);
    // SAFETY: a valid descriptor.
    check(unsafe { GetSecurityDescriptorControl(sd.0, &mut control, &mut revision) })?;
    let inheritance = match control & SE_DACL_PROTECTED != 0 {
        true => PROTECTED_DACL_SECURITY_INFORMATION,
        false => UNPROTECTED_DACL_SECURITY_INFORMATION,
    };
    Ok((merged_acl(&changes, old)?, inheritance))
}

/// The path's label as SDDL, or `S:` (an empty SACL) when it has none.
pub(super) fn label_of(path: &[u16]) -> io::Result<String> {
    text_of(SE_FILE_OBJECT, path, LABEL_SECURITY_INFORMATION)
}

/// Who may do what there, as SDDL.
pub(super) fn dacl_of(kind: SE_OBJECT_TYPE, path: &[u16]) -> io::Result<String> {
    text_of(kind, path, DACL_SECURITY_INFORMATION)
}

fn text_of(kind: SE_OBJECT_TYPE, path: &[u16], info: u32) -> io::Result<String> {
    sddl(descriptor(kind, path, info, &mut null_mut())?.0, info)
}

/// This part of a valid descriptor as SDDL, or `S:` when there is nothing.
pub(super) fn sddl(sd: PSECURITY_DESCRIPTOR, info: u32) -> io::Result<String> {
    let (mut text, mut len) = (null_mut::<u16>(), 0u32);
    // SAFETY: a valid descriptor; the string is LocalAlloced for us.
    check(unsafe {
        ConvertSecurityDescriptorToStringSecurityDescriptorW(
            sd,
            SDDL_REVISION_1,
            info,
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
pub(super) fn descriptor(
    kind: SE_OBJECT_TYPE,
    path: &[u16],
    info: u32,
    dacl: &mut *mut ACL,
) -> io::Result<Local> {
    let mut sd = Local(null_mut());
    let want_dacl = info & DACL_SECURITY_INFORMATION != 0;
    // SAFETY: out-pointers are valid; `sd` owns what they point into.
    win32(unsafe {
        GetNamedSecurityInfoW(
            path.as_ptr(),
            kind,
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

pub(super) fn sd_from_sddl(sddl: &str) -> io::Result<Local> {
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

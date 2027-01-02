//! Closes every desktop but the sandboxes' own to them (ADR-066). The
//! Administrators, a restricting SID of theirs, may draw on the owner's desktop
//! and look at it. So each desktop denies [`apart::ANY`], which no account has,
//! and so does what is made later: a password manager's own desktop, or the one
//! a browser keeps its pages on, in the station the sandboxes share with it.
//! Windows forgets all of it when the owner signs out.

use super::apart::ANY;
use super::desktop::{MOVE, station};
use super::sys::{Sid, ace, merged_acl, wide, win32};
use std::io;
use std::ptr::null_mut;
use std::sync::PoisonError;
use windows_sys::Win32::Foundation::{GENERIC_ALL, HANDLE, LPARAM};
use windows_sys::Win32::Security::Authorization::{
    DENY_ACCESS, GetSecurityInfo, SE_WINDOW_OBJECT, SetSecurityInfo,
};
use windows_sys::Win32::Security::{
    ACE_FLAGS, ACL, DACL_SECURITY_INFORMATION, INHERIT_ONLY_ACE, NO_INHERITANCE,
    SUB_CONTAINERS_AND_OBJECTS_INHERIT,
};
use windows_sys::Win32::Storage::FileSystem::{READ_CONTROL, WRITE_DAC};
use windows_sys::Win32::System::StationsAndDesktops::{
    CloseDesktop, CloseWindowStation, EnumDesktopsW, GetProcessWindowStation, HDESK, HWINSTA,
    OpenDesktopW, OpenWindowStationW, SetProcessWindowStation,
};

/// winuser.h.
const WINSTA_ENUMDESKTOPS: u32 = 0x1;
const WINSTA_READATTRIBUTES: u32 = 0x2;
const DESKTOP_READOBJECTS: u32 = 0x1;
/// Ours carry it, and let their own sandbox in (`desktop.rs`).
pub(super) const OURS: &str = "regent-";

/// `Err` when one stays open: then no sandbox may carry the Administrators.
pub(super) fn close() -> io::Result<()> {
    let _one = MOVE.lock().unwrap_or_else(PoisonError::into_inner);
    let access = READ_CONTROL | WRITE_DAC | WINSTA_ENUMDESKTOPS | WINSTA_READATTRIBUTES;
    let name = wide("WinSta0");
    // SAFETY: a NUL-terminated name.
    let owners = unsafe { OpenWindowStationW(name.as_ptr(), 0, access) };
    if owners.is_null() {
        return Err(io::Error::last_os_error());
    }
    let shared = station(access);
    let closed = close_in(owners).and_then(|()| close_in(*shared.as_ref().map_err(copy)?));
    for station in [Some(owners), shared.ok()].into_iter().flatten() {
        // SAFETY: opened above, and no longer the process's.
        unsafe { CloseWindowStation(station) };
    }
    closed
}

fn copy(e: &io::Error) -> io::Error {
    io::Error::new(e.kind(), e.to_string())
}

/// Every desktop of `station`, and those made in it later.
fn close_in(station: HWINSTA) -> io::Result<()> {
    deny(
        station,
        SUB_CONTAINERS_AND_OBJECTS_INHERIT | INHERIT_ONLY_ACE,
    )?;
    let mut names: Vec<Vec<u16>> = Vec::new();
    // SAFETY: the callback gets `names` back, and is done when the call is.
    unsafe { EnumDesktopsW(station, Some(collect), &raw mut names as LPARAM) };
    // SAFETY: no arguments; the handle is the system's, never closed.
    let caller = unsafe { GetProcessWindowStation() };
    // SAFETY: a live station handle of ours. Desktops open by name only in it.
    if unsafe { SetProcessWindowStation(station) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let ours = wide(OURS);
    let others = names.iter().filter(|n| !n.starts_with(&ours[..OURS.len()]));
    let closed = others.into_iter().try_for_each(|name| close_one(name));
    // SAFETY: the station the process was on a moment ago.
    unsafe { SetProcessWindowStation(caller) };
    closed
}

fn close_one(name: &[u16]) -> io::Result<()> {
    // SAFETY: a NUL-terminated name.
    let open = |access| unsafe { OpenDesktopW(name.as_ptr(), 0, 0, access) };
    let desktop = open(READ_CONTROL | WRITE_DAC);
    if !desktop.is_null() {
        let denied = deny(desktop, NO_INHERITANCE);
        shut(desktop);
        return denied;
    }
    let why = io::Error::last_os_error();
    let seen = open(DESKTOP_READOBJECTS);
    if seen.is_null() {
        return Ok(()); // the sign-in screen: not Regent's to open, nor a sandbox's
    }
    shut(seen);
    Err(why)
}

fn shut(desktop: HDESK) {
    // SAFETY: a handle opened here.
    unsafe { CloseDesktop(desktop) };
}

/// # Safety
/// `names` is the vector `close_in` passed.
unsafe extern "system" fn collect(name: *const u16, names: LPARAM) -> i32 {
    // SAFETY: a NUL-terminated name of the system's, and our own vector.
    unsafe {
        let len = (0..).take_while(|&i| *name.add(i) != 0).count();
        let name = std::slice::from_raw_parts(name, len + 1).to_vec();
        (*(names as *mut Vec<Vec<u16>>)).push(name);
    }
    1
}

/// Puts the "no" in front of who may, where it isn't yet.
fn deny(object: HANDLE, inherit: ACE_FLAGS) -> io::Result<()> {
    let mut sd = super::sys::Local(null_mut());
    let mut old: *mut ACL = null_mut();
    // SAFETY: out-pointers are valid; `sd` owns what `old` points into.
    win32(unsafe {
        GetSecurityInfo(
            object,
            SE_WINDOW_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            &mut old,
            null_mut(),
            &mut sd.0,
        )
    })?;
    if super::security::sddl(sd.0, DACL_SECURITY_INFORMATION)?.contains(ANY) {
        return Ok(());
    }
    let any = Sid::parse(ANY)?;
    let new = merged_acl(
        &[ace(any.as_psid(), GENERIC_ALL, DENY_ACCESS, inherit)],
        old,
    )?;
    // SAFETY: the ACL is valid for the call.
    win32(unsafe {
        SetSecurityInfo(
            object,
            SE_WINDOW_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            new.0.cast(),
            null_mut(),
        )
    })
}

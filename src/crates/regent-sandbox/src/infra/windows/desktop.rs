//! A desktop of the sandbox's own, in a window station other than the
//! owner's (sandbox critic I5, r2 I2): what its commands draw, and what they
//! capture, is a blank desktop nobody sees. A desktop is opened by name only
//! within the process's window station, and the station's clipboard and
//! atom table are not the owner's either. Chromium's sandbox does the same.
//! A sandbox can still open `WinSta0` for reading (its logon SID is a normal
//! group), but with the logon SID gone from its restricting SIDs no desktop
//! there opens, `Default` included, at any access (measured 2026-12-16).
//!
//! Without admin a window station can't be named: `CreateWindowStationW`
//! with no name opens or makes the logon session's own
//! (`Service-0x0-<luid>$`), which Chromium-based apps' sandboxes use too.
//! So it is made as Chromium makes it, with the security of the station
//! Regent runs on, and each sandbox's desktop in it carries the lock.
//!
//! `CreateDesktopW` makes a desktop in the window station of the calling
//! *process*, and no documented call names another, so the process moves
//! onto the station for that one call and straight back, as Chromium does.
//! A dedicated thread wouldn't help: the station belongs to the process.
//! Threads' desktops, and children other threads start (they inherit the
//! desktop name Regent itself started with), don't move with it.
//!
//! ponytail: one process-wide switch per build, ours serialized by a lock;
//! another thread of this process opening the clipboard, a global atom or a
//! desktop by name in that window (one call long) would reach the sandbox's
//! station. Nothing in Regent's processes does that in-process today.

use super::sys::{Local, check, wide, win32};
use std::io;
use std::ptr::{null, null_mut};
use std::sync::{Mutex, PoisonError};
use windows_sys::Win32::Foundation::{GENERIC_ALL, HANDLE};
use windows_sys::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, GetSecurityInfo, SDDL_REVISION_1,
    SE_WINDOW_OBJECT,
};
use windows_sys::Win32::Security::{DACL_SECURITY_INFORMATION, SECURITY_ATTRIBUTES};
use windows_sys::Win32::System::StationsAndDesktops::{
    CloseDesktop, CloseWindowStation, CreateDesktopW, CreateWindowStationW,
    GetProcessWindowStation, GetUserObjectInformationW, HDESK, HWINSTA, SetProcessWindowStation,
    UOI_NAME,
};

/// winuser.h: what Regent needs of the station: to make a desktop in it,
/// and to read its name.
const WINSTA_CREATEDESKTOP: u32 = 0x8;
const WINSTA_READATTRIBUTES: u32 = 0x2;
/// Our own moves of the process between window stations, one at a time.
pub(super) static MOVE: Mutex<()> = Mutex::new(());

pub(super) struct Desktop {
    station: HWINSTA,
    desktop: HDESK,
    /// `STARTUPINFO.lpDesktop`: `<station>\<desktop>`.
    pub name: Vec<u16>,
}

// SAFETY: station and desktop handles are process-wide, valid on every thread.
unsafe impl Send for Desktop {}
unsafe impl Sync for Desktop {}

impl Desktop {
    /// `user` and `own` as SID text: the owner, for the access check on the
    /// token's normal SIDs, and this sandbox's own SID, the only restricting
    /// SID let in, so one sandbox can't write to another's desktop. Low may
    /// write: the sandbox runs at Low. `own` is fresh and random, so it also
    /// names the desktop: nobody can make one under that name first.
    pub fn new(user: &str, own: &str) -> io::Result<Self> {
        // station() reads the process station's DACL. It must never see
        // another thread's temporary station, which lacks READ_CONTROL.
        let _one = MOVE.lock().unwrap_or_else(PoisonError::into_inner);
        let station = station(WINSTA_CREATEDESKTOP | WINSTA_READATTRIBUTES)?;
        let mut made = Self {
            station,
            desktop: null_mut(),
            name: Vec::new(),
        };
        let sddl = format!("D:P(A;;GA;;;SY)(A;;GA;;;{user})(A;;GA;;;{own})S:(ML;;NW;;;LW)");
        let sd = from_sddl(&sddl)?;
        let desktop = format!("{}{own}", super::screens::OURS);
        made.desktop = desktop_in(station, &desktop, sd.0)?;
        made.name = wide(format!(r"{}\{desktop}", name_of(station)?));
        Ok(made)
    }
}

/// The logon session's window station, opened or made with the DACL of the
/// one Regent runs on (as Chromium's sandbox makes it).
pub(super) fn station(access: u32) -> io::Result<HWINSTA> {
    let mut sd = Local(null_mut());
    // SAFETY: the system's handle to our station, never closed; `sd` owns
    // the descriptor the DACL points into.
    win32(unsafe {
        GetSecurityInfo(
            GetProcessWindowStation() as HANDLE,
            SE_WINDOW_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
            &mut sd.0,
        )
    })?;
    let sa = attributes(sd.0);
    // SAFETY: no name (the logon session's); valid attributes.
    let station = unsafe { CreateWindowStationW(null(), 0, access, &sa) };
    match station.is_null() {
        true => Err(io::Error::last_os_error()),
        false => Ok(station),
    }
}

/// Makes desktop `name` in `station`: moves the process there for the one
/// call, and back (see the module docs).
fn desktop_in(station: HWINSTA, name: &str, sd: *mut core::ffi::c_void) -> io::Result<HDESK> {
    let (name, sa) = (wide(name), attributes(sd));
    // SAFETY: no arguments; the handle is the system's, never closed.
    let caller = unsafe { GetProcessWindowStation() };
    if caller.is_null() {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: a live station handle of ours.
    check(unsafe { SetProcessWindowStation(station) })?;
    // SAFETY: valid name and attributes for the call.
    let desktop = unsafe { CreateDesktopW(name.as_ptr(), null(), null(), 0, GENERIC_ALL, &sa) };
    let made = io::Error::last_os_error();
    // SAFETY: the station the process was on a moment ago.
    let back = check(unsafe { SetProcessWindowStation(caller) });
    if desktop.is_null() {
        return Err(made);
    }
    if let Err(e) = back {
        // SAFETY: the desktop just made; nothing else holds the handle.
        unsafe { CloseDesktop(desktop) };
        return Err(e);
    }
    Ok(desktop)
}

fn name_of(station: HWINSTA) -> io::Result<String> {
    let mut buf = [0u16; 256];
    let mut len = 0u32;
    // SAFETY: the buffer and its size in bytes match.
    check(unsafe {
        GetUserObjectInformationW(
            station as HANDLE,
            UOI_NAME,
            buf.as_mut_ptr().cast(),
            size_of_val(&buf) as u32,
            &mut len,
        )
    })?;
    let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Ok(String::from_utf16_lossy(&buf[..n]))
}

fn attributes(sd: *mut core::ffi::c_void) -> SECURITY_ATTRIBUTES {
    SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: sd,
        bInheritHandle: 0,
    }
}

fn from_sddl(sddl: &str) -> io::Result<Local> {
    let sddl = wide(sddl);
    let mut sd = Local(null_mut());
    // SAFETY: a NUL-terminated string; the descriptor is LocalAlloced.
    check(unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            sddl.as_ptr(),
            SDDL_REVISION_1,
            &mut sd.0,
            null_mut(),
        )
    })?;
    Ok(sd)
}

impl Drop for Desktop {
    fn drop(&mut self) {
        // SAFETY: we own both handles; Windows frees each object when its
        // last user (a lingering process of the tree) is gone.
        unsafe {
            if !self.desktop.is_null() {
                CloseDesktop(self.desktop);
            }
            CloseWindowStation(self.station);
        }
    }
}

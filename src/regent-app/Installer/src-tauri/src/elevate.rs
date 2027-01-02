//! Asking for administrator up front.
//!
//! Owner decision (2026-07-16): Setup and the uninstaller request administrator
//! the moment they start, so an install can go wherever the user points it —
//! `D:\Program Files\Regent` included. This reverses the per-user-only stance
//! docs/BUILDING.md used to take; see docs/adr/ADR-036.
//!
//! Done by relaunching ourselves rather than with an embedded
//! `requestedExecutionLevel=requireAdministrator` manifest. The manifest is the
//! obvious way and it is the wrong one here: the Setup file (nsis/setup.nsi) opens
//! this program with CreateProcess, which fails with ERROR_ELEVATION_REQUIRED
//! rather than showing a prompt. `tauri dev` starts the binary the same way.
//!
//! Refusing the prompt is deliberately not fatal. A per-user install into
//! %LOCALAPPDATA% never needed administrator, and an installer that cannot run
//! at all for someone without admin rights would be worse than the one this
//! replaces.

#[cfg(windows)]
use windows::{
    core::{w, Owned, HSTRING},
    Win32::Foundation::HANDLE,
    Win32::Security::{
        GetTokenInformation, TokenElevationType, TokenElevationTypeLimited, TOKEN_ELEVATION_TYPE,
        TOKEN_QUERY,
    },
    Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED},
    Win32::System::Threading::{GetCurrentProcess, OpenProcessToken},
    Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
};

/// Marks the elevated copy so it doesn't ask again and fork-bomb the desktop.
/// Internal, unlike the dev-only `--uninstall`.
#[cfg(windows)]
const ELEVATED: &str = "--elevated";

/// Whether this process should carry on. `false` means an elevated copy has
/// taken over and this one should quit without showing a window.
#[cfg(windows)]
pub fn ensure_elevated() -> bool {
    // Dev skips it: `tauri dev` starts the binary with CreateProcess (which
    // cannot elevate) and would prompt on every reload besides.
    if cfg!(debug_assertions) || std::env::args().any(|a| a == ELEVATED) || !yes_is_enough() {
        return true;
    }
    let Ok(me) = std::env::current_exe() else {
        return true; // can't relaunch what we can't name — carry on as we are
    };
    // `runas` *is* the prompt. A refused one is a number up to 32, and we simply
    // continue without administrator.
    // SAFETY: every text lives until the call returns.
    let handed_over = unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let (me, how) = (HSTRING::from(me.as_path()), w!("--elevated"));
        ShellExecuteW(None, w!("runas"), &me, how, None, SW_SHOWNORMAL)
    };
    handed_over.0 as usize <= 32
}

/// Whether "Yes" makes this same person an administrator. Somebody who isn't one
/// has to type another account's password, and then Setup ran as that account:
/// Regent went into its folders, its Start menu and its PATH.
#[cfg(windows)]
fn yes_is_enough() -> bool {
    let (mut kind, mut len) = (TOKEN_ELEVATION_TYPE::default(), 0);
    let size = size_of::<TOKEN_ELEVATION_TYPE>() as u32;
    // SAFETY: our own token, and a buffer of the size that is named.
    let told = unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).and_then(|()| {
            let (token, to) = (Owned::new(token), (&raw mut kind).cast());
            GetTokenInformation(*token, TokenElevationType, Some(to), size, &mut len)
        })
    };
    told.is_ok() && kind == TokenElevationTypeLimited
}

#[cfg(not(windows))]
pub fn ensure_elevated() -> bool {
    true
}

//! Desktop / Start Menu / application-menu shortcuts, per platform.
//!
//! Windows gets two: a Start Menu entry (always — it is what Windows Search
//! indexes, so typing "Regent" finds the app) and an optional Desktop shortcut.
//! Linux writes a single `.desktop` entry that is both the app-menu shortcut
//! and the breadcrumb Setup reads back to find a custom install on uninstall.
//! macOS relies on Spotlight.

#[cfg(windows)]
use super::app_exe;
use crate::{log, InstallOptions};
#[cfg(any(windows, target_os = "linux"))]
use std::path::Path;
#[cfg(windows)]
use std::path::PathBuf;
use tauri::AppHandle;
#[cfg(windows)]
use windows::{
    core::{Interface, HSTRING},
    Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, IPersistFile, CLSCTX_INPROC_SERVER,
        COINIT_APARTMENTTHREADED,
    },
    Win32::UI::Shell::{
        FOLDERID_Desktop, IShellLinkW, SHGetKnownFolderPath, ShellLink, KF_FLAG_DEFAULT,
    },
};

// ---- Windows -------------------------------------------------------------

/// The per-user Start Menu shortcut path. Windows Search indexes this folder,
/// so a `.lnk` here is what makes typing "Regent" find the app — independently
/// of the optional Desktop shortcut. Split out as a pure function so the writer
/// (`start_menu`) and the remover (`uninstall::unwire`) build the same path and
/// cannot drift apart unnoticed.
#[cfg(windows)]
pub(crate) fn start_menu_lnk(appdata: &str) -> PathBuf {
    Path::new(appdata)
        .join(r"Microsoft\Windows\Start Menu\Programs")
        .join("Regent.lnk")
}

/// Where Windows actually keeps this user's Desktop.
///
/// **Not** `%USERPROFILE%\Desktop`. OneDrive's Known Folder Move redirects the
/// Desktop to `…\OneDrive\Desktop` and does not leave the original behind, so
/// on any machine with OneDrive backup enabled — the default when signing in
/// with a Microsoft account — the composed path does not exist and
/// `IWshShortcut.Save()` throws `DirectoryNotFoundException`. Reported from a
/// fresh install on 2026-08-17, where every binary landed correctly and only
/// this shortcut failed. The Start Menu entry survived the same machine
/// because its folder is never redirected *and* `start_menu` creates it first.
///
/// So Windows is asked. `%USERPROFILE%\Desktop` remains for when it doesn't
/// say, and a directory that does not exist yields `None` rather than a path
/// that is going to fail — the caller treats that as "this user has no Desktop
/// to put a shortcut on", which is a fact, not an error.
#[cfg(windows)]
pub(crate) fn desktop_dir() -> Option<PathBuf> {
    // SAFETY: a plain question; the answer is copied, and then given back.
    let told = unsafe {
        let told = SHGetKnownFolderPath(&FOLDERID_Desktop, KF_FLAG_DEFAULT, None);
        told.ok().and_then(|text| {
            let path = text.to_string().ok().map(PathBuf::from);
            CoTaskMemFree(Some(text.0.cast()));
            path
        })
    };
    if let Some(path) = told.filter(|path| path.is_dir()) {
        return Some(path);
    }
    let fallback = PathBuf::from(std::env::var("USERPROFILE").ok()?).join("Desktop");
    fallback.is_dir().then_some(fallback)
}

/// The Desktop shortcut path within that folder. Same writer/remover
/// drift-proofing as `start_menu_lnk` — both go through `desktop_dir` too, so
/// a redirected Desktop cannot leave the uninstaller looking in the old place.
#[cfg(windows)]
pub(crate) fn desktop_lnk(desktop: &Path) -> PathBuf {
    desktop.join("Regent.lnk")
}

/// Write a `.lnk`, the way Explorer does.
#[cfg(windows)]
fn write_lnk(target: &Path, exe: &Path, working_dir: &Path) -> Result<(), String> {
    let write = || -> windows::core::Result<()> {
        // SAFETY: COM as its manual has it; every text lives through its call.
        unsafe {
            // A thread that has it already says so, and that is fine.
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            link.SetPath(&HSTRING::from(exe))?;
            link.SetWorkingDirectory(&HSTRING::from(working_dir))?;
            link.cast::<IPersistFile>()?
                .Save(&HSTRING::from(target), true)
        }
    };
    write().map_err(|e| format!("{}: {e}", target.display()))
}

/// Always written, regardless of the Desktop-shortcut checkbox: the Start Menu
/// entry is Windows Search's index, and an app you cannot find is one you
/// cannot open.
#[cfg(windows)]
pub(super) fn start_menu(app: &AppHandle, options: &InstallOptions) -> Result<(), String> {
    let appdata = std::env::var("APPDATA")
        .map_err(|_| "no APPDATA — cannot find the Start Menu".to_string())?;
    let lnk = start_menu_lnk(&appdata);
    if let Some(parent) = lnk.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("create {parent:?}: {e}"))?;
    }
    write_lnk(
        &lnk,
        &app_exe(&options.install_dir),
        &Path::new(&options.install_dir).join("app"),
    )?;
    log(app, format!("  start menu: {}", lnk.display()));
    Ok(())
}

#[cfg(windows)]
pub(super) fn desktop(app: &AppHandle, options: &InstallOptions) -> Result<(), String> {
    let dir = desktop_dir().ok_or_else(|| "this user has no Desktop folder".to_string())?;
    let lnk = desktop_lnk(&dir);
    write_lnk(
        &lnk,
        &app_exe(&options.install_dir),
        &Path::new(&options.install_dir).join("app"),
    )?;
    log(app, format!("  shortcut: {}", lnk.display()));
    Ok(())
}

// ---- non-Windows Start Menu (no-op) --------------------------------------

/// Linux's application-menu entry is the `.desktop` shortcut `desktop` writes
/// (gated on the checkbox, historical behavior); macOS uses Spotlight. Neither
/// has a separate always-on Start Menu to populate, so this is a no-op — Linux
/// and macOS behavior is unchanged.
#[cfg(not(windows))]
pub(super) fn start_menu(_app: &AppHandle, _options: &InstallOptions) -> Result<(), String> {
    Ok(())
}

// ---- Linux ---------------------------------------------------------------

/// Linux's app-menu entry doubles as the uninstall breadcrumb, so the `.desktop`
/// format (writer + parser) lives in its own `desktop_entry` module; this just
/// places the file.
#[cfg(target_os = "linux")]
pub(super) fn desktop(app: &AppHandle, options: &InstallOptions) -> Result<(), String> {
    let home = std::env::var("HOME").map_err(|_| "no HOME".to_string())?;
    let dir = Path::new(&home).join(".local/share/applications");
    std::fs::create_dir_all(&dir).map_err(|e| format!("create {dir:?}: {e}"))?;
    let entry = dir.join("regent.desktop");
    std::fs::write(&entry, super::desktop_entry::render(&options.install_dir))
        .map_err(|e| format!("write {entry:?}: {e}"))?;
    log(app, format!("  shortcut: {}", entry.display()));
    Ok(())
}

// ---- macOS ---------------------------------------------------------------

#[cfg(target_os = "macos")]
pub(super) fn desktop(app: &AppHandle, options: &InstallOptions) -> Result<(), String> {
    // macOS has no desktop-shortcut convention worth honouring; an alias to the
    // executable is the closest thing, and Spotlight already finds it.
    let _ = options;
    log(
        app,
        "  (no desktop shortcut on macOS — skipped)".to_string(),
    );
    Ok(())
}

#[cfg(test)]
mod tests;

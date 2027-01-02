//! Uninstall — the mirror of `install` + `wire`, over the same staged UI.
//!
//! On Windows this runs from the copy of ourselves that the `wire` stage left
//! in the install directory (`uninstall.exe`). On macOS/Linux it runs from
//! Setup itself, re-run: there is no copied binary there (an AppImage cannot
//! copy itself out of its mount), so Setup detects the existing install and
//! offers to remove it. Either way the flow (design, screens, progress, log)
//! is one binary in a second mode rather than a second app to keep in sync.
//!
//! `~/.regent` is never touched. It holds the user's config, keys and memory,
//! and removing the program is not consent to delete their data.

use crate::{log, wire};
use std::path::{Path, PathBuf};
use tauri::AppHandle;

/// The install directory.
///
/// Windows: we *are* the uninstaller, copied into it as
/// `<install_dir>/uninstall.exe`, so it is simply where we live.
///
/// Everywhere else Setup itself doubles as the uninstaller — an AppImage
/// cannot copy itself out of its own read-only mount, and `current_exe()`
/// points inside that mount, which is nowhere near the install. The install
/// is *found again* rather than inherited: see `detect_install`.
pub fn install_dir() -> Result<PathBuf, String> {
    #[cfg(windows)]
    {
        let exe = std::env::current_exe().map_err(|e| format!("cannot locate myself: {e}"))?;
        exe.parent()
            .map(Path::to_path_buf)
            .ok_or_else(|| "uninstaller has no parent directory".to_string())
    }
    #[cfg(not(windows))]
    {
        detect_install().ok_or_else(|| "no Regent install found — nothing to remove".to_string())
    }
}

/// Where Regent is already installed, if anywhere. Two breadcrumbs, in order:
/// the `.desktop` entry the wire stage wrote (Linux — it names the deacon, so
/// custom locations survive), then the default install directory. Either way
/// the directory only counts if the deacon is actually in it — this value
/// ends at `remove_dir_all`, and "probably a Regent install" is not a
/// standard anyone should be deleted under.
#[cfg(not(windows))]
pub fn detect_install() -> Option<PathBuf> {
    let home = std::env::var("HOME").ok()?;
    #[cfg(target_os = "linux")]
    {
        let entry = Path::new(&home).join(".local/share/applications/regent.desktop");
        if let Some(dir) = std::fs::read_to_string(entry)
            .ok()
            .and_then(|s| wire::dir_from_desktop_entry(&s))
        {
            let dir = PathBuf::from(dir);
            if holds_the_deacon(&dir) {
                return Some(dir);
            }
        }
    }
    let default = Path::new(&home).join(".local/share/Regent");
    holds_the_deacon(&default).then_some(default)
}

#[cfg(not(windows))]
fn holds_the_deacon(dir: &Path) -> bool {
    dir.join("bin").join("regent-deacon").is_file()
}

/// Stop anything we are about to delete. Windows will not delete the .exe of a
/// running process. POSIX would, but an uninstalled engine that runs on until
/// the next restart is no better.
/// Only what lies in `dir`: a program of somebody else's may have the same name.
pub fn stop_processes(app: &AppHandle, dir: &Path) -> Result<(), String> {
    #[cfg(windows)]
    crate::running::end(dir, true);
    #[cfg(target_os = "linux")]
    for process in std::fs::read_dir("/proc").into_iter().flatten().flatten() {
        let program = std::fs::read_link(process.path().join("exe")).unwrap_or_default();
        if ["app", "bin"]
            .iter()
            .any(|own| program.starts_with(dir.join(own)))
        {
            let mut kill = std::process::Command::new("kill");
            crate::launch::as_from_outside(&mut kill);
            let _ = kill.arg(process.file_name()).output();
        }
    }
    // macOS keeps 16 letters of a name.
    #[cfg(target_os = "macos")]
    for name in [
        "Regent",
        "regent-deacon",
        "regent-cli",
        "regent-gateway",
        "regent-voice-se.*",
    ] {
        let _ = (
            dir,
            std::process::Command::new("pkill")
                .args(["-x", name])
                .output(),
        );
    }
    log(app, "  stopped running Regent processes".into());
    Ok(())
}

/// Remove one subdirectory of the install dir.
pub fn remove_dir(app: &AppHandle, dir: &Path, name: &str) -> Result<(), String> {
    let target = dir.join(name);
    if !target.exists() {
        log(app, format!("  {name}/ already gone"));
        return Ok(());
    }
    remove_tree(&target).map_err(|e| format!("remove {target:?}: {e}"))?;
    log(app, format!("  removed {}", target.display()));
    Ok(())
}

/// Windows lets go of a program's file a moment after the program has ended, and
/// says "Access is denied" until then: `bin` stayed, and Regent was half removed.
pub(crate) fn remove_tree(target: &Path) -> std::io::Result<()> {
    patiently(|| std::fs::remove_dir_all(target))
}

/// Tries for ten seconds on Windows, where a program that has just ended, or a
/// virus scanner, still holds a file.
pub(crate) fn patiently(act: impl Fn() -> std::io::Result<()>) -> std::io::Result<()> {
    let mut tries = if cfg!(windows) { 40 } else { 0 };
    loop {
        match act() {
            Err(_) if tries > 0 => tries -= 1,
            done => return done,
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
}

/// What setup puts into its folder. Anything else in there is somebody's own.
/// "Regent Setup": where the wizard around Setup up to 0.2.1 unpacked itself.
const OURS: [&str; 6] = [
    "app",
    "bin",
    "adapters",
    "uninstall.exe",
    "uninstall.sh",
    "Regent Setup",
];

/// The new `bin` and the one before, while Setup puts one in place of the other.
pub(crate) const AFTER: &str = "bin.new-";
pub(crate) const BEFORE: &str = "bin.before-";

pub fn holds_other_files(dir: &Path) -> bool {
    std::fs::read_dir(dir).is_ok_and(|found| {
        found.flatten().any(|entry| {
            let name = entry.file_name();
            let left = name.to_string_lossy();
            !(OURS.iter().any(|ours| name.eq_ignore_ascii_case(ours))
                || left.starts_with(AFTER)
                || left.starts_with(BEFORE))
        })
    })
}

/// `app` or `bin` with nothing of Regent in it is somebody's own folder of that
/// name: `C:\\Tools` with one folder, `bin`, was taken, and later removed whole.
pub fn holds_their_folders(dir: &Path) -> bool {
    ["app", "bin"].iter().any(|name| {
        let names: Vec<_> = std::fs::read_dir(dir.join(name))
            .map(|found| found.flatten().map(|entry| entry.file_name()).collect())
            .unwrap_or_default();
        let his = |name: &std::ffi::OsString| {
            (name.to_string_lossy().to_ascii_lowercase()).starts_with("regent")
        };
        !names.is_empty() && !names.iter().any(his)
    })
}

/// Undo the `wire` stage: PATH entry, deacon pin, shortcut, ARP entry.
pub fn unwire(app: &AppHandle, dir: &Path) -> Result<(), String> {
    wire::unwire(app, dir)
}

/// Delete the install directory — including this executable.
///
/// A running .exe cannot delete itself, so the last step is handed to a
/// detached shell that waits for us to exit first.
pub fn schedule_self_delete(app: &AppHandle, dir: &Path) -> Result<(), String> {
    let mut goes = dir.to_path_buf();
    // Somebody's own files are in here too: only what setup put in goes.
    if holds_other_files(dir) {
        let _ = std::fs::remove_dir_all(dir.join("adapters"));
        let _ = std::fs::remove_file(dir.join("uninstall.sh"));
        goes = dir.join("uninstall.exe");
        log(
            app,
            format!("  {} stays: there are other files in it", dir.display()),
        );
    }
    #[cfg(windows)]
    {
        // Wait on our own PID rather than sleeping a guessed interval: this is
        // scheduled while the "Removed" screen is still up, and Windows doesn't
        // delete the file of a running program. The loop is for the moment
        // between its end and Windows letting go of it.
        //
        // Both values travel by environment variable, not string interpolation:
        // the path is user-chosen and would otherwise need quoting inside an
        // already-quoted -Command string.
        std::process::Command::new(crate::launch::windows_program("powershell.exe"))
            .args([
                "-NoProfile",
                "-WindowStyle",
                "Hidden",
                "-Command",
                "$ErrorActionPreference = 'SilentlyContinue'; \
                 Wait-Process -Id $env:REGENT_UNINSTALL_PID; \
                 for ($i = 0; $i -lt 20; $i++) { \
                   Remove-Item -Recurse -Force -LiteralPath $env:REGENT_UNINSTALL_DIR; \
                   Remove-Item -Recurse -Force -LiteralPath $env:REGENT_UNINSTALL_WINDOW; \
                   if (-not (Test-Path -LiteralPath $env:REGENT_UNINSTALL_DIR)) { break }; \
                   Start-Sleep -Milliseconds 250 \
                 }",
            ])
            // Somewhere else to stand. A child inherits our working directory,
            // which is the directory it has to delete — and nothing can remove
            // its own cwd, so the contents go and the folder stays. Verified:
            // this is what left an empty install directory behind.
            .current_dir(std::env::temp_dir())
            .env("REGENT_UNINSTALL_DIR", &goes)
            // What this very window kept, 40 MB (setup.nsi does it for Setup).
            .env(
                "REGENT_UNINSTALL_WINDOW",
                std::env::var("LOCALAPPDATA").unwrap_or_default() + r"\com.serveai.regent.setup",
            )
            .env("REGENT_UNINSTALL_PID", std::process::id().to_string())
            .spawn()
            .map_err(|e| format!("cannot schedule cleanup: {e}"))?;
    }
    #[cfg(not(windows))]
    {
        // No self-delete problem worth solving here: unlinking a running binary
        // is legal on POSIX, the inode survives until exit.
        if goes == dir {
            std::fs::remove_dir_all(dir).map_err(|e| format!("remove {dir:?}: {e}"))?;
        }
    }
    log(app, format!("  removing {}", goes.display()));
    Ok(())
}

#[cfg(all(test, windows))]
mod tests;

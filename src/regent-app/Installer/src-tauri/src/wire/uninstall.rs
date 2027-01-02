//! Registering the uninstaller, and undoing every side effect `wire::run` had.
//!
//! Windows: the uninstaller is this same binary copied under another name
//! (`super::UNINSTALLER_NAME`), an Apps & features entry points at it, and
//! `unwire` reverses the PATH edit, the deacon pin, both shortcuts, and that
//! registry entry. Each undo step is best-effort — a half-uninstalled Regent is
//! worse than one that skips a missing shortcut, so only the PATH edit (which
//! can corrupt an env var if it half-applies) is allowed to fail the stage.
//!
//! macOS/Linux get an `uninstall.sh` and a file-based cleanup instead: there is
//! no Add/Remove-Programs to register with, and an AppImage's `current_exe()`
//! points inside its own mount, so a self-copy could not run on its own.

use crate::{log, InstallOptions};
use std::path::{Path, PathBuf};
use tauri::AppHandle;
#[cfg(windows)]
use {
    super::PIN,
    winreg::{enums::HKEY_CURRENT_USER, RegKey},
};

/// Regent's own line under Installed apps.
#[cfg(windows)]
pub(crate) const LISTED: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Regent";

// ---- Windows: register ---------------------------------------------------

#[cfg(windows)]
fn place_uninstaller(app: &AppHandle, dir: &str) -> Result<PathBuf, String> {
    let me = std::env::current_exe().map_err(|e| format!("cannot locate myself: {e}"))?;
    let dest = Path::new(dir).join(super::UNINSTALLER_NAME);
    std::fs::copy(&me, &dest).map_err(|e| format!("copy uninstaller to {dest:?}: {e}"))?;
    log(app, format!("  uninstaller: {}", dest.display()));
    Ok(dest)
}

#[cfg(windows)]
pub(super) fn entry(app: &AppHandle, options: &InstallOptions) -> Result<(), String> {
    let dir = &options.install_dir;
    let exe = place_uninstaller(app, dir)?;

    let uninstall = format!("\"{}\"", exe.display());
    let list = || -> std::io::Result<()> {
        let (entry, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(LISTED)?;
        for (name, data) in [
            ("DisplayName", "Regent"),
            ("DisplayVersion", env!("CARGO_PKG_VERSION")),
            ("DisplayIcon", &exe.display().to_string()),
            ("Publisher", "Regent33"),
            ("InstallLocation", dir),
            ("UninstallString", &uninstall),
        ] {
            entry.set_value(name, &data)?;
        }
        entry.set_value("NoModify", &1u32)?;
        entry.set_value("NoRepair", &1u32)
    };
    list().map_err(|e| format!("Installed apps: {e}"))?;
    log(app, "  listed in Apps & features".to_string());
    Ok(())
}

// ---- Windows: undo -------------------------------------------------------

/// Expand `%NAME%` references the way the registry would when it hands a
/// REG_EXPAND_SZ value out. An unknown name is left as written, so it cannot
/// silently collapse to something that happens to exist.
#[cfg(windows)]
fn expand_env(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut rest = value;
    while let Some(open) = rest.find('%') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        match after.find('%') {
            Some(close) => {
                let name = &after[..close];
                match std::env::var(name) {
                    Ok(v) => out.push_str(&v),
                    Err(_) => {
                        out.push('%');
                        out.push_str(name);
                        out.push('%');
                    }
                }
                rest = &after[close + 1..];
            }
            None => {
                out.push('%');
                rest = after;
                break;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Whether the persisted `REGENT_DEACON_PATH` pin belongs to the install being
/// removed (or has gone stale) and may be dropped.
///
/// This used to be an unconditional `Remove-ItemProperty`: uninstalling one
/// Regent deleted the pin even when it named a DIFFERENT install's deacon, and
/// that install then fell back to PATH discovery. `scripts/uninstall.ps1` had
/// already worked this out (`Test-RegentPinRemovable`) — the GUI path simply
/// never mirrored it. Same three rules, same order:
///   - a pin inside the bin dir being deleted    -> remove (this install)
///   - a pin whose target no longer exists       -> remove (stale)
///   - a pin resolving to another install's exe  -> keep
#[cfg(windows)]
fn pin_is_removable(pin: &str, bin: &Path, exists: &dyn Fn(&Path) -> bool) -> bool {
    let trimmed = pin.trim().trim_matches('"');
    if trimmed.is_empty() {
        return false;
    }
    let expanded = expand_env(trimmed).replace('/', "\\");
    let pin_path = PathBuf::from(expanded.trim_end_matches('\\'));
    let bin_prefix = format!(
        "{}\\",
        bin.display()
            .to_string()
            .replace('/', "\\")
            .trim_end_matches('\\')
    );
    if pin_path
        .display()
        .to_string()
        .to_lowercase()
        .starts_with(&bin_prefix.to_lowercase())
    {
        return true;
    }
    !exists(&pin_path)
}

#[cfg(windows)]
pub(crate) fn unwire(app: &AppHandle, dir: &Path) -> Result<(), String> {
    super::sign_in::remove(app, dir);
    let bin = dir.join("bin");
    // Decided here, BEFORE the PATH edit below, so its WM_SETTINGCHANGE
    // broadcast covers this change too.
    match crate::user_env::get(PIN) {
        Some(pin) if pin_is_removable(&pin, &bin, &|p: &Path| p.is_file()) => {
            crate::user_env::remove(PIN);
            log(
                app,
                "  removed the deacon pin (this install, or its target is gone)".into(),
            );
        }
        Some(_) => log(
            app,
            "  kept the deacon pin - it points at a different Regent install".into(),
        ),
        None => {}
    }
    crate::user_env::take_from_path(&bin).map_err(|e| format!("PATH: {e}"))?;
    log(app, "  removed the PATH entry".into());

    // Both shortcuts the wire stage may have placed — Desktop (optional) and
    // Start Menu (always). Built through the same helpers as the writers so
    // the remover cannot target a different path than what was created.
    for lnk in [
        super::shortcuts::desktop_dir().map(|d| super::shortcuts::desktop_lnk(&d)),
        std::env::var("APPDATA")
            .ok()
            .map(|p| super::shortcuts::start_menu_lnk(&p)),
    ]
    .into_iter()
    .flatten()
    {
        if lnk.exists() {
            let _ = std::fs::remove_file(&lnk);
            log(app, format!("  removed {}", lnk.display()));
        }
    }

    let _ = RegKey::predef(HKEY_CURRENT_USER).delete_subkey_all(LISTED);
    log(app, "  removed the Apps & features entry".into());
    Ok(())
}

#[cfg(not(windows))]
pub(crate) fn unwire(app: &AppHandle, dir: &Path) -> Result<(), String> {
    super::sign_in::remove(app, dir);
    let Ok(home) = std::env::var("HOME").map(PathBuf::from) else {
        return Ok(());
    };
    let command = home.join(".local/bin/regent");
    let entry = home.join(".local/share/applications/regent.desktop");
    for (path, removed) in [
        (&command, remove_link(&command, dir)),
        (&entry, std::fs::remove_file(&entry).is_ok()),
    ] {
        if removed {
            log(app, format!("  removed {}", path.display()));
        }
    }
    Ok(())
}

/// Removes the `regent` command when it leads into `dir`, or to nothing, as it
/// does once `dir` is gone. One that leads to another Regent stays: the same
/// rule as scripts/uninstall.sh.
#[cfg(not(windows))]
fn remove_link(link: &Path, dir: &Path) -> bool {
    let Ok(target) = std::fs::read_link(link) else {
        return false;
    };
    (target.starts_with(dir) || !link.exists()) && std::fs::remove_file(link).is_ok()
}

// ---- non-Windows: register -----------------------------------------------

/// A POSIX shell single-quoted literal. '' cannot nest, so a quote is closed,
/// escaped, and reopened. Same boundary as `ps_lit`: the path is user input,
/// and `rm -rf` is the last place to discover that.
#[cfg(not(windows))]
fn sh_lit(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

#[cfg(not(windows))]
pub(super) fn entry(app: &AppHandle, options: &InstallOptions) -> Result<(), String> {
    let script = Path::new(&options.install_dir).join("uninstall.sh");
    std::fs::write(
        &script,
        format!(
            "#!/usr/bin/env sh\n\
             # Removes Regent. Your ~/.regent data is left untouched.\n\
             set -eu\n\
             rm -f \"$HOME/.local/bin/regent\" \"$HOME/.local/share/applications/regent.desktop\"\n\
             for f in \"$HOME/Library/LaunchAgents\"/ai.regent.regent-gateway*.plist \\\n\
             \"${{XDG_CONFIG_HOME:-$HOME/.config}}/autostart\"/regent-gateway*.desktop; do\n\
             if grep -qsF -e {}/ \"$f\"; then rm -f \"$f\"; fi\n\
             done\n\
             rm -rf {}\n",
            sh_lit(&options.install_dir),
            sh_lit(&options.install_dir)
        ),
    )
    .map_err(|e| format!("write {script:?}: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755));
    }
    log(app, format!("  uninstaller: {}", script.display()));
    Ok(())
}

#[cfg(test)]
mod tests;

//! Starting other programs from Setup, the installed app first of all.
//!
//! Setup for Linux is an AppImage. Its start script points the library path,
//! PATH, Python's home and a dozen more at Setup's own folder. "Open Regent"
//! handed all of it on: Regent loaded Setup's copy of WebKit, which finds its
//! helpers only from inside that folder, and never appeared.

use crate::wire;
use std::process::Command;
use tauri::AppHandle;

/// Set by the start script to something other than a path of its own.
const LEFTOVERS: [&str; 4] = ["APPIMAGE", "ARGV0", "GTK_THEME", "OWD"];

/// Takes everything that points into Setup's own folder from what `cmd` gets.
pub(crate) fn as_from_outside(cmd: &mut Command) {
    let Some(own) = std::env::var("APPDIR").ok().filter(|dir| !dir.is_empty()) else {
        return;
    };
    for name in LEFTOVERS {
        cmd.env_remove(name);
    }
    for (name, value) in std::env::vars_os() {
        let Some(value) = value.to_str().filter(|v| v.contains(&own)) else {
            continue;
        };
        match without(&own, value) {
            Some(rest) => cmd.env(name, rest),
            None => cmd.env_remove(name),
        };
    }
}

/// A `:` list without its entries in `own`; `None` when that was all of it.
fn without(own: &str, list: &str) -> Option<String> {
    let rest: Vec<&str> = list
        .split(':')
        .filter(|entry| !entry.is_empty() && !entry.starts_with(own))
        .collect();
    (!rest.is_empty()).then(|| rest.join(":"))
}

/// The full path of one of Windows' own programs. A bare name is looked for
/// beside Setup first, in a folder that other programs may write to, and Setup
/// runs as administrator. The folder is asked of Windows, not read from a
/// variable, which any program can change for its user.
pub(crate) fn windows_program(name: &str) -> std::path::PathBuf {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetSystemDirectoryW(buffer: *mut u16, size: u32) -> u32;
        }
        let mut buffer = [0u16; 260];
        // SAFETY: the buffer and its length match.
        let n = unsafe { GetSystemDirectoryW(buffer.as_mut_ptr(), 260) } as usize;
        // No answer has never been seen; then nothing starts, rather than
        // whatever has that name.
        let system = std::path::PathBuf::from(String::from_utf16_lossy(&buffer[..n.min(260)]));
        match name {
            "powershell.exe" => system.join(r"WindowsPowerShell\v1.0").join(name),
            "explorer.exe" => system.with_file_name(name),
            _ => system.join(name),
        }
    }
    #[cfg(not(windows))]
    name.into()
}

/// Opens the app we just installed, then quits the installer.
#[tauri::command]
pub(crate) fn launch_app(app: AppHandle, install_dir: String) -> Result<(), String> {
    let exe = std::path::Path::new(&install_dir)
        .join("app")
        .join(if cfg!(windows) {
            "Regent.exe"
        } else {
            "Regent"
        });
    let mut direct = Command::new(&exe);
    as_from_outside(&mut direct);
    direct
        .current_dir(exe.parent().unwrap_or(std::path::Path::new(".")))
        .env("REGENT_DEACON_PATH", wire::deacon_path(&install_dir));

    // On Windows the installer runs elevated (elevate.rs), and a direct child
    // would inherit the admin token — an app that browses, downloads, and runs
    // a deacon has no business starting life as administrator, and UIPI blocks
    // drag-and-drop into elevated windows besides. Explorer launches it with
    // the normal desktop token instead. The deacon pin still arrives:
    // pin_deacon's SetEnvironmentVariable broadcast WM_SETTINGCHANGE, which
    // Explorer honours, so its children see the fresh user environment.
    //
    // If Explorer itself cannot be spawned, fall back to a direct (elevated)
    // launch with the pin passed explicitly — a child inherits OUR stale
    // pre-pin environment. An elevated first run beats a dead Launch button.
    #[cfg(windows)]
    let spawned = Command::new(windows_program("explorer.exe"))
        .arg(&exe)
        .spawn()
        .or_else(|_| direct.spawn());
    #[cfg(not(windows))]
    let spawned = direct.spawn();

    spawned.map_err(|e| format!("cannot start {}: {e}", exe.display()))?;
    app.exit(0);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWN: &str = "/tmp/.mount_SetupAb12";

    #[cfg(windows)]
    #[test]
    fn windows_own_programs_are_named_in_full() {
        for name in ["powershell.exe", "taskkill.exe", "reg.exe", "explorer.exe"] {
            let path = windows_program(name);
            assert!(path.is_absolute() && path.is_file(), "{path:?}");
        }
    }

    #[test]
    fn only_setups_own_entries_leave_a_list() {
        let path = format!("{OWN}/usr/bin/:{OWN}/bin/:/home/me/.local/bin:/usr/bin");
        assert_eq!(
            without(OWN, &path).as_deref(),
            Some("/home/me/.local/bin:/usr/bin")
        );
        // The start script leaves an empty entry when there was no list before.
        assert_eq!(without(OWN, &format!("{OWN}/usr/lib/:{OWN}/lib/:")), None);
        assert_eq!(without(OWN, &format!("{OWN}/usr/")), None);
    }

    /// The only test that sets APPDIR, and nothing else in the tests reads it.
    #[test]
    fn a_started_program_gets_nothing_of_setups_folder() {
        std::env::set_var("LAUNCH_TEST_HOME", format!("{OWN}/usr/"));
        std::env::set_var("LAUNCH_TEST_LIST", format!("{OWN}/lib/:/usr/lib"));
        std::env::set_var("APPDIR", OWN);
        let mut cmd = Command::new("unused");
        as_from_outside(&mut cmd);
        std::env::remove_var("APPDIR");
        // Some(None): taken away; Some(Some(v)): changed to v; None: as it was.
        let given = |name: &str| {
            cmd.get_envs()
                .find(|(n, _)| *n == name)
                .map(|(_, v)| v.map(|v| v.to_string_lossy().into_owned()))
        };
        assert_eq!(given("APPDIR"), Some(None));
        assert_eq!(given("LAUNCH_TEST_HOME"), Some(None));
        assert_eq!(given("LAUNCH_TEST_LIST"), Some(Some("/usr/lib".into())));
        assert_eq!(given("GTK_THEME"), Some(None));
        assert_eq!(given("HOME"), None);
    }
}

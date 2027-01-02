//! What starts Regent when you sign in: the file `regent gateway enable` made
//! and, on Windows, the task of `regent cron autostart`. Left behind, they
//! start nothing, forever. Only what names this install goes: another Regent
//! keeps its own. `scripts/uninstall.ps1` and `.sh` do the same.

use crate::log;
use std::path::{Path, PathBuf, MAIN_SEPARATOR};
use tauri::AppHandle;

/// Where each system looks for such files (the engine's `logon.rs` writes them).
fn folder() -> Option<PathBuf> {
    let var = |name| {
        std::env::var_os(name)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    };
    if cfg!(windows) {
        let startup = r"Microsoft\Windows\Start Menu\Programs\Startup";
        return Some(var("APPDATA")?.join(startup));
    }
    if cfg!(target_os = "macos") {
        return Some(var("HOME")?.join("Library/LaunchAgents"));
    }
    let config = var("XDG_CONFIG_HOME").or_else(|| Some(var("HOME")?.join(".config")))?;
    Some(config.join("autostart"))
}

/// Whether `text` names something inside `dir`. Each system writes a path its
/// own way: `%` twice in a batch file, `&` and `<` as words in a plist, `\` and
/// `"` with a `\` before them in a `.desktop` file.
fn names(text: &str, dir: &Path) -> bool {
    let dir = dir.display().to_string();
    let dir = format!("{}{MAIN_SEPARATOR}", dir.trim_end_matches(['/', '\\']));
    // Windows doesn't tell `C:\Regent` from `c:\regent`.
    let same = |text: &str| match cfg!(windows) {
        true => text.to_lowercase(),
        false => text.to_owned(),
    };
    let text = same(text);
    (written(&dir).iter()).any(|dir| text.contains(&same(dir)))
}

fn written(dir: &str) -> [String; 4] {
    [
        dir.to_owned(),
        dir.replace('%', "%%"),
        dir.replace('&', "&amp;").replace('<', "&lt;"),
        dir.replace('\\', "\\\\").replace('"', "\\\""),
    ]
}

/// The files in `folder` that start the Regent in `dir`.
fn ours(folder: &Path, dir: &Path) -> Vec<PathBuf> {
    let files = std::fs::read_dir(folder).into_iter().flatten().flatten();
    files
        .filter(|file| {
            let name = file.file_name();
            let name = name.to_string_lossy();
            name.starts_with("regent-gateway") || name.starts_with("ai.regent.regent-gateway")
        })
        .map(|file| file.path())
        .filter(|file| std::fs::read_to_string(file).is_ok_and(|text| names(&text, dir)))
        .collect()
}

/// One that stays is said, not a reason to stop: the rest still has to go.
pub(super) fn remove(app: &AppHandle, dir: &Path) {
    for file in folder().map(|at| ours(&at, dir)).unwrap_or_default() {
        let file_name = file.display();
        log(
            app,
            match std::fs::remove_file(&file) {
                Ok(()) => {
                    format!("  removed {file_name} (it started messaging when you signed in)")
                }
                Err(e) => format!("  could not remove {file_name}: {e}"),
            },
        );
    }
    #[cfg(windows)]
    match super::powershell_out(&task_script(dir)).as_deref() {
        Ok("removed") => log(
            app,
            "  removed the scheduled task RegentDeacon (it ran your scheduled jobs)".into(),
        ),
        Ok("left") => log(
            app,
            "  could not remove the scheduled task RegentDeacon".into(),
        ),
        _ => {}
    }
}

/// `text` with the one folder in place of the other, in each system's writing.
#[cfg(windows)]
fn renamed(text: &str, old: &str, new: &str) -> String {
    let mut pairs: Vec<_> = written(old).into_iter().zip(written(new)).collect();
    // Most folders are written the same way everywhere, and once is enough.
    pairs.dedup();
    pairs
        .iter()
        .fold(text.to_owned(), |text, (was, is)| text.replace(was, is))
}

/// Regent has moved from `old` to `new`: what starts him at sign-in follows.
#[cfg(windows)]
pub(crate) fn follow(app: &AppHandle, old: &Path, new: &Path) {
    let plain = |dir: &Path| format!("{}\\", dir.display().to_string().trim_end_matches('\\'));
    let (old_dir, new_dir) = (plain(old), plain(new));
    for file in folder().map(|at| ours(&at, old)).unwrap_or_default() {
        let moved = std::fs::read_to_string(&file)
            .map(|text| renamed(&text, &old_dir, &new_dir))
            .and_then(|text| std::fs::write(&file, text));
        if let Err(e) = moved {
            log(app, format!("  note: {}: {e}", file.display()));
        }
    }
    let _ = super::powershell_out(&format!(
        "$task = Get-ScheduledTask -TaskName 'RegentDeacon' -ErrorAction SilentlyContinue\n\
         foreach ($a in @($task.Actions)) {{\n\
           if ($a.Execute) {{ $a.Execute = $a.Execute.Replace({0}, {1}) }}\n\
           if ($a.Arguments) {{ $a.Arguments = $a.Arguments.Replace({0}, {1}) }}\n\
         }}\n\
         if ($task) {{ Set-ScheduledTask -InputObject $task | Out-Null }}",
        super::ps_lit(&old_dir),
        super::ps_lit(&new_dir)
    ));
}

/// Takes the task out when it runs something in `dir`, and says what came of it.
#[cfg(windows)]
fn task_script(dir: &Path) -> String {
    let dir = dir.display().to_string();
    format!(
        "$find = {{ Get-ScheduledTask -TaskName 'RegentDeacon' -ErrorAction SilentlyContinue }}\n\
         $task = & $find\n\
         $runs = @($task.Actions | ForEach-Object {{ \"$($_.Execute) $($_.Arguments)\" }}) -join ' '\n\
         if ($task -and $runs.IndexOf({}, [StringComparison]::OrdinalIgnoreCase) -ge 0) {{\n\
           Unregister-ScheduledTask -InputObject $task -Confirm:$false -ErrorAction SilentlyContinue\n\
           if (& $find) {{ 'left' }} else {{ 'removed' }}\n\
         }}",
        super::ps_lit(&format!("{}\\", dir.trim_end_matches(['/', '\\'])))
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_starts_this_regent_goes() {
        let base = std::env::temp_dir().join(format!("regent-sign-in-{}", std::process::id()));
        let (startup, mine) = (base.join("startup"), base.join("Regent 100%"));
        std::fs::create_dir_all(&startup).unwrap();
        let starts = |name: &str, dir: &Path| {
            let program = dir.join("bin").join("regent-gateway").display().to_string();
            let line = format!("\"{}\" start", program.replace('%', "%%"));
            std::fs::write(startup.join(name), line).unwrap();
        };
        starts("regent-gateway.cmd", &mine);
        starts("ai.regent.regent-gateway-work.plist", &mine);
        // Another Regent whose folder only begins the same way, and a program
        // of somebody else's that happens to call ours.
        starts("regent-gateway-other.cmd", &base.join("Regent 100% two"));
        starts("my-own-start.cmd", &mine);

        let mut found: Vec<_> = ours(&startup, &mine)
            .iter()
            .map(|file| file.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        found.sort();
        let nowhere = ours(&base.join("no such folder"), &mine);
        std::fs::remove_dir_all(&base).unwrap();
        assert_eq!(
            found,
            ["ai.regent.regent-gateway-work.plist", "regent-gateway.cmd"]
        );
        assert!(nowhere.is_empty());
    }

    #[test]
    fn a_path_is_known_in_every_systems_writing() {
        let dir = Path::new("/opt/a&b");
        let at = |text: &str| text.replace('/', std::path::MAIN_SEPARATOR_STR);
        let dir_here = PathBuf::from(at(&dir.display().to_string()));
        assert!(names(&at("<string>/opt/a&amp;b/bin/x"), &dir_here));
        assert!(names(&at("\"/opt/a&b/bin/x\" start"), &dir_here));
        assert!(!names(&at("\"/opt/a&bc/bin/x\" start"), &dir_here));
        assert_eq!(
            names("C:\\REGENT\\bin", Path::new("c:\\regent")),
            cfg!(windows)
        );
    }

    #[test]
    #[cfg(windows)]
    fn what_starts_him_follows_him() {
        let was = "start \"\" /min \"C:\\100%%\\Regent\\bin\\regent-gateway.exe\" start";
        let (old, new) = (r"C:\100%\Regent\", r"D:\50%\Regent\");
        let is = renamed(was, old, new);
        assert_eq!(is, was.replace(r"C:\100%%", r"D:\50%%"));
        // Into a folder whose name only goes on, and of another Regent.
        let text = r"C:\R\bin\x C:\R two\bin\x";
        let is = renamed(text, r"C:\R\", r"C:\R\R\");
        assert_eq!(is, r"C:\R\R\bin\x C:\R two\bin\x");
    }

    /// The task's question is answered by the real Windows: nothing there is
    /// ours, so nothing is taken out and nothing is said.
    #[test]
    #[cfg(windows)]
    fn a_task_of_another_regent_stays() {
        let nowhere = Path::new(r"C:\no such ‘Regent’ here");
        assert_eq!(
            super::super::powershell_out(&task_script(nowhere)).as_deref(),
            Ok("")
        );
    }
}

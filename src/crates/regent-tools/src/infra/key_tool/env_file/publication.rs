//! Atomic publication with owner-only permissions before any bytes are written.
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

pub(super) fn write_lines(path: &Path, lines: &[String]) -> Result<(), String> {
    write_lines_with(path, lines, protect_owner_only)
}

pub(super) fn write_lines_with(
    path: &Path,
    lines: &[String],
    protect: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    publish(path, lines, protect, |_| Ok(()))
}

/// [`write_lines`], published only when `check` accepts the file on the disk.
pub(super) fn write_lines_checked(
    path: &Path,
    lines: &[String],
    check: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    publish(path, lines, protect_owner_only, check)
}

fn publish(
    path: &Path,
    lines: &[String],
    protect: impl FnOnce(&Path) -> Result<(), String>,
    check: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let body = format!("{}\n", lines.join("\n"));
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(".env");
    let temporary = path.with_file_name(format!(
        ".{file_name}.tmp.{}.{}",
        std::process::id(),
        uuid::Uuid::new_v4()
    ));

    let result = (|| {
        // Publish no secret bytes until the temporary file has owner-only
        // permissions. The protected DACL/mode follows the same-file rename.
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&temporary).map_err(|e| e.to_string())?;
        protect(&temporary)?;
        file.write_all(body.as_bytes()).map_err(|e| e.to_string())?;
        file.sync_all().map_err(|e| e.to_string())?;
        drop(file);
        check(&temporary)?;
        atomic_replace(&temporary, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    result
}

fn protect_owner_only(path: &Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
            .map_err(|e| format!("cannot protect {}: {e}", path.display()))?;
    }
    #[cfg(windows)]
    {
        // The 0600 equivalent: grant the ACTUAL process-token SID, then strip
        // inherited ACEs. USERNAME can name the desktop account while the
        // process runs under an AppContainer/sandbox identity; granting that
        // other account locked the writer itself out of the freshly written
        // file and made list/delete silently see an empty .env.
        let sid = current_user_sid()?;
        let mut cmd = std::process::Command::new("icacls");
        cmd.arg(path)
            .args(["/inheritance:r", "/grant:r", &format!("*{sid}:F")]);
        let output = crate::infra::child::prep_std(&mut cmd)
            .output()
            .map_err(|e| format!("cannot run icacls for {}: {e}", path.display()))?;
        if !output.status.success() {
            return Err(format!(
                "cannot protect {} with icacls: {}",
                path.display(),
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
    }
    Ok(())
}

#[cfg(windows)]
fn current_user_sid() -> Result<String, String> {
    let mut cmd = std::process::Command::new("whoami");
    cmd.args(["/user", "/fo", "csv", "/nh"]);
    let output = crate::infra::child::prep_std(&mut cmd)
        .output()
        .map_err(|e| format!("cannot discover the process identity: {e}"))?;
    if !output.status.success() {
        return Err("cannot discover the process identity with whoami".to_owned());
    }
    let row = String::from_utf8(output.stdout)
        .map_err(|_| "whoami returned a non-UTF-8 identity".to_owned())?;
    parse_whoami_sid(row.trim()).ok_or_else(|| "whoami returned no process SID".to_owned())
}

#[cfg(not(windows))]
fn atomic_replace(source: &Path, destination: &Path) -> Result<(), String> {
    std::fs::rename(source, destination).map_err(|e| e.to_string())
}

#[cfg(windows)]
fn atomic_replace(source: &Path, destination: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;

    const MOVEFILE_REPLACE_EXISTING: u32 = 0x1;
    const MOVEFILE_WRITE_THROUGH: u32 = 0x8;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn MoveFileExW(existing: *const u16, new_name: *const u16, flags: u32) -> i32;
    }

    let source: Vec<u16> = source.as_os_str().encode_wide().chain(Some(0)).collect();
    let destination: Vec<u16> = destination
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect();
    // SAFETY: both pointers reference NUL-terminated UTF-16 buffers that live
    // for the duration of this call. REPLACE_EXISTING keeps replacement one
    // filesystem operation rather than deleting the live file first.
    let moved = unsafe {
        MoveFileExW(
            source.as_ptr(),
            destination.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    };
    if moved == 0 {
        Err(std::io::Error::last_os_error().to_string())
    } else {
        Ok(())
    }
}

#[cfg(windows)]
pub(super) fn parse_whoami_sid(row: &str) -> Option<String> {
    let row = row.trim().trim_matches('"');
    let (_, sid) = row.split_once("\",\"")?;
    let sid = sid.trim_matches('"').trim();
    sid.starts_with("S-1-").then(|| sid.to_owned())
}

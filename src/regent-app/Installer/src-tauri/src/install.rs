//! Real placement. On Windows Setup puts everything in place itself
//! (`place.rs`). On macOS and Linux the core stage runs the *same* `install.sh`
//! the one-liner uses, pointed at the bundled archive via REGENT_LOCAL_ARCHIVE
//! so it never touches the network.

use crate::{log, InstallOptions};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};
#[cfg(not(windows))]
use {
    std::future::Future,
    std::process::Stdio,
    tokio::io::{AsyncBufReadExt, AsyncRead, BufReader},
    tokio::process::Command,
};

/// Where `scripts/build-payload.*` staged the binaries.
fn payload_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let bundled = app
        .path()
        .resource_dir()
        .map_err(|e| format!("cannot locate resources: {e}"))?
        .join("payload");
    if bundled.is_dir() {
        return Ok(bundled);
    }
    // `tauri dev` does not stage bundle resources next to the binary, so a dev
    // run reads the payload straight out of the source tree.
    #[cfg(debug_assertions)]
    {
        let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("payload");
        if src.is_dir() {
            return Ok(src);
        }
    }
    Err("no bundled payload — run scripts/build-payload.ps1 (or .sh) first".into())
}

/// The release archive for this OS/arch. Exactly one is staged per build, so
/// take the first `regent-*.zip` / `regent-*.tar.gz` rather than re-deriving
/// the target triple here.
fn archive(payload: &Path) -> Result<PathBuf, String> {
    let entries = std::fs::read_dir(payload).map_err(|e| format!("read {payload:?}: {e}"))?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with("regent-") && (name.ends_with(".zip") || name.ends_with(".tar.gz")) {
            return Ok(entry.path());
        }
    }
    Err(format!("no regent-*.zip/.tar.gz in {payload:?}"))
}

/// The engine and the terminal program.
pub async fn core(
    app: &AppHandle,
    options: &InstallOptions,
    old: Option<PathBuf>,
) -> Result<(), String> {
    let payload = payload_dir(app)?;
    let archive = archive(&payload)?;
    #[cfg(windows)]
    return crate::place::core(app, options, archive, old).await;
    #[cfg(not(windows))]
    {
        let _ = old;
        by_script(app, options, &payload.join("install.sh"), &archive).await
    }
}

/// By the same script as the one-liner, in offline mode.
#[cfg(not(windows))]
async fn by_script(
    app: &AppHandle,
    options: &InstallOptions,
    script: &Path,
    archive: &Path,
) -> Result<(), String> {
    if !script.is_file() {
        return Err(format!("missing {script:?}"));
    }
    let mut cmd = Command::new("sh");
    cmd.arg(script);
    crate::launch::as_from_outside(cmd.as_std_mut());
    cmd.env("REGENT_LOCAL_ARCHIVE", archive)
        .env(
            "REGENT_BIN_DIR",
            Path::new(&options.install_dir).join("bin"),
        )
        // Setup has its own last page with its own button, so the script must
        // not open the setup in a terminal.
        .env("REGENT_NO_LAUNCH", "1")
        // 105 MB that only the camera needs, and it says itself how to get them.
        .env("REGENT_NO_FFMPEG", "1");
    if !options.add_to_path {
        cmd.env("REGENT_NO_PATH", "1");
    }
    stream(app, cmd).await
}

/// The desktop app: a bare executable, placed next to the core binaries.
pub async fn app_files(app: &AppHandle, options: &InstallOptions) -> Result<(), String> {
    let src = payload_dir(app)?.join("app");
    let dest = Path::new(&options.install_dir).join("app");
    std::fs::create_dir_all(&dest).map_err(|e| format!("create {dest:?}: {e}"))?;

    // build-payload stages a single executable here, so a flat copy is enough.
    let mut copied = 0;
    for entry in std::fs::read_dir(&src)
        .map_err(|e| format!("read {src:?}: {e}"))?
        .flatten()
    {
        if !entry.path().is_file() {
            continue;
        }
        let to = dest.join(entry.file_name());
        crate::uninstall::patiently(|| std::fs::copy(entry.path(), &to).map(|_| ()))
            .map_err(|e| format!("copy to {to:?}: {e}"))?;
        log(app, format!("  {}", to.display()));
        copied += 1;
    }
    if copied == 0 {
        return Err(format!("no app executable in {src:?}"));
    }
    Ok(())
}

/// Run `cmd`, forwarding every stdout/stderr line to the live log.
#[cfg(not(windows))]
async fn stream(app: &AppHandle, mut cmd: Command) -> Result<(), String> {
    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot run installer script: {e}"))?;

    // Both pipes are drained concurrently — reading one to completion first can
    // deadlock once the other fills its buffer.
    let out = child.stdout.take().map(|p| pump(app.clone(), p));
    let err = child.stderr.take().map(|p| pump(app.clone(), p));
    let (status, ..) = tokio::join!(child.wait(), maybe(out), maybe(err));

    match status.map_err(|e| format!("installer script: {e}"))? {
        s if s.success() => Ok(()),
        s => Err(format!("installer script failed ({s})")),
    }
}

#[cfg(not(windows))]
async fn maybe(f: Option<impl Future<Output = ()>>) {
    if let Some(f) = f {
        f.await;
    }
}

#[cfg(not(windows))]
async fn pump(app: AppHandle, pipe: impl AsyncRead + Unpin) {
    let mut lines = BufReader::new(pipe).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        if !line.trim().is_empty() {
            log(&app, line);
        }
    }
}

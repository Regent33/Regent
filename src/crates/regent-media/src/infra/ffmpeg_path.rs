//! Find ffmpeg and ffprobe. A detached gateway inherits a trimmed PATH, so a
//! bare lookup misses installs that ARE present.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

const EXE_SUFFIX: &str = if cfg!(target_os = "windows") {
    ".exe"
} else {
    ""
};

/// The platform's one-liner for getting ffmpeg, so the error is copy-pasteable.
#[must_use]
pub fn install_hint() -> &'static str {
    if cfg!(target_os = "windows") {
        "install with `winget install Gyan.FFmpeg` (or set REGENT_FFMPEG to an ffmpeg.exe path)"
    } else if cfg!(target_os = "macos") {
        "install with `brew install ffmpeg`"
    } else {
        "install with your package manager, e.g. `sudo apt install ffmpeg`"
    }
}

/// Locate an ffmpeg binary: a `REGENT_FFMPEG` override, then the common install
/// locations, then PATH. `None` only when nothing resolves (so the caller
/// shows the install hint instead of a raw spawn error).
#[must_use]
pub fn resolve_ffmpeg() -> Option<OsString> {
    if let Ok(path) = std::env::var("REGENT_FFMPEG")
        && !path.is_empty()
        && Path::new(&path).exists()
    {
        return Some(path.into());
    }
    find("ffmpeg")
}

/// Locate ffprobe: beside the resolved ffmpeg first (they ship together),
/// then the same candidate list.
#[must_use]
pub fn resolve_ffprobe() -> Option<OsString> {
    let name = format!("ffprobe{EXE_SUFFIX}");
    if let Some(ffmpeg) = resolve_ffmpeg()
        && let Some(beside) = Path::new(&ffmpeg).parent().map(|d| d.join(&name))
        && beside.is_file()
    {
        return Some(beside.into_os_string());
    }
    find("ffprobe")
}

fn find(stem: &str) -> Option<OsString> {
    let exe = format!("{stem}{EXE_SUFFIX}");
    let mut candidates: Vec<PathBuf> = Vec::new();
    // Beside the running binary: the installer drops ffmpeg into the same bin
    // dir as regent-deacon/regent-gateway, whatever the install location.
    if let Ok(exe_path) = std::env::current_exe()
        && let Some(dir) = exe_path.parent()
    {
        candidates.push(dir.join(&exe));
    }
    // A portable build under $REGENT_HOME/bin (the one-liner install target).
    if let Ok(home) = std::env::var("REGENT_HOME") {
        candidates.push(PathBuf::from(home).join("bin").join(&exe));
    }
    // Common Windows install locations a trimmed PATH tends to miss.
    if cfg!(target_os = "windows")
        && let Ok(user) = std::env::var("USERPROFILE")
    {
        let user = PathBuf::from(user);
        candidates.push(user.join("AppData/Local/Microsoft/WinGet/Links").join(&exe));
        candidates.push(user.join("scoop/shims").join(&exe));
        candidates.push(PathBuf::from(r"C:\Program Files\ffmpeg\bin").join(&exe));
        candidates.push(PathBuf::from(r"C:\ProgramData\chocolatey\bin").join(&exe));
    }
    if let Some(hit) = candidates.into_iter().find(|c| c.exists()) {
        return Some(hit.into_os_string());
    }
    // Fall back to the bare name so a normal PATH still works.
    on_path(&exe).then(|| exe.into())
}

fn on_path(exe: &str) -> bool {
    std::env::var_os("PATH")
        .is_some_and(|paths| std::env::split_paths(&paths).any(|dir| dir.join(exe).exists()))
}

#[cfg(test)]
#[path = "tests/ffmpeg_path.rs"]
mod tests;

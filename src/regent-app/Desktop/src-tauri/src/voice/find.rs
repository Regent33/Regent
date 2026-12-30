//! Where the voice server is on this computer.

use std::path::PathBuf;

pub(super) fn server_name() -> &'static str {
    if cfg!(windows) {
        "regent-voice-server.exe"
    } else {
        "regent-voice-server"
    }
}

/// Where the voice server might live, most-preferred first — the same order
/// `deacon::deacon_candidates` uses, because this one had drifted from it and
/// the difference is what broke voice on every installed machine:
/// `REGENT_VOICE_SERVER_PATH`, **this exe's sibling**, the newest
/// `target/{release,debug}` walked up from the exe and the cwd, then PATH.
///
/// Returns the binary and the cwd to run it in, because the models dir
/// (`REGENT_MODELS_DIR`, default `tts-asr-local-models`) resolves relative to
/// it. A repo build keeps resolving that at the repo root, as it always has;
/// an INSTALLED binary gets REGENT_HOME instead, so ~700MB of whisper and
/// Kokoro bundles land in the data dir rather than inside the install folder,
/// where an uninstall would take them and a reinstall re-download them.
pub(super) fn find_voice_server() -> Option<(PathBuf, PathBuf)> {
    let name = server_name();

    if let Ok(p) = std::env::var("REGENT_VOICE_SERVER_PATH") {
        let p = PathBuf::from(p);
        if p.exists() {
            let cwd = p.parent().map(PathBuf::from).unwrap_or_default();
            return Some((p, cwd));
        }
    }
    // The installed layout: regent-voice-server sits BESIDE the app, not under
    // a target/ directory — an install has no target/ at all, so the walk
    // below can never find it.
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let cand = dir.join(name);
            if cand.exists() {
                return Some((cand, crate::deacon::regent_home()));
            }
        }
    }

    let mut bases: Vec<PathBuf> = Vec::new();
    // Only while developing: the current folder may be the agent's own work
    // folder, or a project somebody downloaded.
    if let Some(cwd) = std::env::current_dir()
        .ok()
        .filter(|_| cfg!(debug_assertions))
    {
        bases.extend(cwd.ancestors().map(PathBuf::from));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            bases.extend(dir.ancestors().map(PathBuf::from));
        }
    }
    for base in &bases {
        // Newest of release/debug wins — same staleness rule as find_deacon.
        if let Some(cand) = crate::deacon::newest_in_target(base, name) {
            return Some((cand, base.clone()));
        }
    }
    // PATH last, for a voice server installed by the one-line installer while
    // the app came from somewhere else.
    if let Some(paths) = std::env::var_os("PATH") {
        // A folder such as `.` on PATH means the current one again.
        for dir in std::env::split_paths(&paths).filter(|dir| dir.is_absolute()) {
            let cand = dir.join(name);
            if cand.exists() {
                return Some((cand, crate::deacon::regent_home()));
            }
        }
    }
    None
}

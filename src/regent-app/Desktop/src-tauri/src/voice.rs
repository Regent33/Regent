//! Spawn `regent-voice-server` for Butler Mode — detached, hidden, and REUSED
//! across app runs (the same semantics as `regent call`'s voiceServe.ts: probe
//! first, spawn only when down, never kill on exit). The webview owns the
//! `:8000/health` probe (its CSP already allows that origin); this command only
//! launches or replaces the process when the webview reports an incompatible
//! call protocol.

use crate::deacon::{merged_env, regent_home};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::Duration;

/// The server this App started, while it runs. Both windows probe on their own
/// at launch; the loser of the port had already emptied the winner's log.
static STARTED: Mutex<Option<Child>> = Mutex::new(None);

fn is_running(started: &mut Option<Child>) -> bool {
    matches!(started.as_mut().map(Child::try_wait), Some(Ok(None)))
}

/// Launch the voice server if a binary can be found. Returns the path used, so
/// the UI can show what it started. The caller probes /health first.
#[tauri::command]
pub fn voice_spawn(language: Option<String>, prewarm: Option<bool>) -> Result<String, String> {
    let (bin, cwd) = find_voice_server().ok_or_else(|| {
        "regent-voice-server binary not found (set REGENT_VOICE_SERVER_PATH or build it \
         with `cargo build -p regent-voice-server --release`)"
            .to_string()
    })?;
    let mut started = STARTED.lock().unwrap_or_else(|e| e.into_inner());
    if is_running(&mut started) {
        return Ok(bin.display().to_string());
    }
    let home = regent_home();
    std::fs::create_dir_all(&home)
        .map_err(|e| format!("create REGENT_HOME {}: {e}", home.display()))?;

    let mut cmd = Command::new(&bin);
    let env = merged_env(&home);
    // cwd = the target/ dir's parent so the default models dir
    // (tts-asr-local-models) resolves at the repo root, like voiceServe.ts.
    let (out, err) = voice_log(&home);
    cmd.current_dir(&cwd)
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(err)
        .envs(env.iter().map(|(key, value)| (key, value)));
    // Start Whisper in the desktop's language so the first turn does not pay
    // for a model reload. A real env or saved .env setting always wins.
    if !env.iter().any(|(key, _)| key == "REGENT_WHISPER_LANG") {
        if let Some(language) = language.filter(|value| valid_language(value)) {
            cmd.env("REGENT_WHISPER_LANG", language.to_ascii_lowercase());
        }
    }
    if prewarm == Some(true) {
        cmd.env("REGENT_VOICE_PREWARM", "1");
    }
    // The server's CORS is deny-by-default with exactly one configurable extra
    // origin — grant the packaged webview (dev runs on :3000, already allowed).
    // An explicitly-set real env still wins.
    if std::env::var("REGENT_CALL_UI_ORIGIN").is_err() {
        cmd.env("REGENT_CALL_UI_ORIGIN", "http://tauri.localhost");
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP: hidden (a visible console
        // invites closing it, killing the voice mid-call) and detached from our
        // ctrl-c group so it survives this app exiting.
        // BELOW_NORMAL_PRIORITY_CLASS: the launch-time engine load + ASR/TTS
        // prewarm saturates most cores (whisper alone takes up to 8 threads)
        // and was lagging the whole device at app startup. Below-normal only
        // matters under contention — on an otherwise idle machine (a live
        // call) inference runs at full speed. The deacon child inherits the
        // class; it is network-bound, so that costs nothing.
        cmd.creation_flags(0x0800_0000 | 0x0000_0200 | 0x0000_4000);
    }
    *started = Some(
        cmd.spawn()
            .map_err(|e| format!("spawn voice server {}: {e}", bin.display()))?,
    );
    Ok(bin.display().to_string())
}

/// Replace an incompatible server left alive by an older app/binary. Butler
/// deliberately reuses a compatible process, but a protocol mismatch must not
/// keep old VAD/ASR behavior running forever across app upgrades.
#[tauri::command]
pub fn voice_restart(language: Option<String>, prewarm: Option<bool>) -> Result<String, String> {
    stop();
    voice_spawn(language, prewarm)
}

/// Ends every running voice server. (Its engine ends with it.)
pub(crate) fn stop() {
    let (tool, flags, name) = if cfg!(windows) {
        ("taskkill", &["/F", "/IM"][..], server_name())
    } else {
        // Linux keeps 15 letters of a program's name, macOS 16.
        ("pkill", &["-x"][..], "regent-voice-se.*")
    };
    let mut kill = Command::new(tool);
    kill.args(flags)
        .arg(name)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut kill, 0x0800_0000);
    let _ = kill.status();
    std::thread::sleep(Duration::from_millis(300));
    *STARTED.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// The running voice server's call token, for Butler's call requests. The
/// server writes it to `$REGENT_HOME/voice-call.token` (a denied read for
/// every sandbox) and never serves it over HTTP, where any local process,
/// a sandboxed command included, could ask for it (sandbox critic C3).
#[tauri::command]
pub fn voice_call_token() -> Result<String, String> {
    read_call_token(&regent_home())
}

fn read_call_token(home: &std::path::Path) -> Result<String, String> {
    let token = std::fs::read_to_string(home.join("voice-call.token")).unwrap_or_default();
    match token.trim() {
        "" => Err("the voice server has not started yet".into()),
        token => Ok(token.to_string()),
    }
}

fn valid_language(value: &str) -> bool {
    value.len() == 2 && value.bytes().all(|byte| byte.is_ascii_alphabetic())
}

/// stdout+stderr for the voice server, in `$REGENT_HOME/logs/voice-server.log`:
/// per-turn timing, VAD gating and any ASR/TTS error. Emptied per launch (the
/// server is reused across app runs, so a spawn is rare). Best-effort: null
/// rather than fail the spawn if the file can't be opened.
fn voice_log(home: &std::path::Path) -> (Stdio, Stdio) {
    let dir = home.join("logs");
    let open = || -> std::io::Result<(Stdio, Stdio)> {
        std::fs::create_dir_all(&dir)?;
        let file = std::fs::File::create(dir.join("voice-server.log"))?;
        let clone = file.try_clone()?; // stderr shares the same file description
        Ok((Stdio::from(file), Stdio::from(clone)))
    };
    open().unwrap_or_else(|_| (Stdio::null(), Stdio::null()))
}

/// Butler's mic is a communications-category capture, so Windows' "when
/// Windows detects communications activity" policy ducks every other app's
/// audio (music in another window) unless the user preference is "Do
/// nothing" (3). Set it once, per user, before the call opens the mic —
/// reversible in Sound settings → Communications. No-op off Windows.
#[tauri::command]
pub fn call_ducking_off() -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        Command::new("reg")
            .args([
                "add",
                r"HKCU\Software\Microsoft\Multimedia\Audio",
                "/v",
                "UserDuckingPreference",
                "/t",
                "REG_DWORD",
                "/d",
                "3",
                "/f",
            ])
            .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
            .status()
            .map_err(|e| format!("set ducking preference: {e}"))?;
    }
    Ok(())
}

fn server_name() -> &'static str {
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
fn find_voice_server() -> Option<(PathBuf, PathBuf)> {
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
        for dir in std::env::split_paths(&paths) {
            let cand = dir.join(name);
            if cand.exists() {
                return Some((cand, crate::deacon::regent_home()));
            }
        }
    }
    None
}

#[cfg(test)]
#[path = "tests/voice.rs"]
mod tests;

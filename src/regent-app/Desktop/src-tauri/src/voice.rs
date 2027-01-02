//! Spawn `regent-voice-server` for Butler Mode: hidden, and only when none
//! answers yet (`regent voice serve` starts one too). Closing the App
//! ends the one it started itself, and no other. The webview owns the
//! `:8000/health` probe (its CSP already allows that origin); this command only
//! launches or replaces the process when the webview reports an incompatible
//! call protocol.

mod find;

use crate::deacon::{merged_env, regent_home};
use find::{find_voice_server, server_name};
use sha2::{Digest, Sha256};
use std::path::Path;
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
/// `async`, like everything here that starts a program: on the window's thread it
/// would wait for the engine's own start, seconds under a virus scanner.
#[tauri::command(async)]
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
        // invites closing it, killing the voice mid-call) and out of our
        // ctrl-c group.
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

/// The App closes: what it started itself goes too, a gigabyte of speech models
/// with it. One that a call in the terminal started stays.
/// ponytail: a terminal call that borrowed the App's ends with it; count the
/// callers if somebody ever does both.
pub(crate) fn end_own() {
    let started = STARTED.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(mut server) = started {
        let _ = server.kill();
        let _ = server.wait();
    }
}

/// Replace an incompatible server left alive by an older app/binary. Butler
/// deliberately reuses a compatible process, but a protocol mismatch must not
/// keep old VAD/ASR behavior running forever across app upgrades.
#[tauri::command(async)]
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
    let mut kill = Command::new(crate::system::program(tool));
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
///
/// Handed out only for the server's own answer to `nonce` at `address`
/// (`GET /prove`): a sandboxed command can hold the port and pose as the server
/// (blind audit 2026-12-28), and would then hear the token and the microphone.
#[tauri::command]
pub fn voice_call_token(address: String, nonce: String, proof: String) -> Result<String, String> {
    token_for(&regent_home(), (&address, &nonce), &proof)
}

/// What the App reads as "another program answers there".
const NOT_PROVEN: &str = "voice-not-proven";

fn token_for(home: &Path, (address, nonce): (&str, &str), proof: &str) -> Result<String, String> {
    let token = read_call_token(home)?;
    // The same sum as `domain/proof.rs` in the voice server.
    let sum = Sha256::digest(format!("regent-voice-server {address} {nonce} {token}"));
    let own: String = sum.iter().map(|byte| format!("{byte:02x}")).collect();
    match own == proof {
        true => Ok(token),
        false => Err(NOT_PROVEN.into()),
    }
}

fn read_call_token(home: &Path) -> Result<String, String> {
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
/// per-turn timing, VAD gating and any ASR/TTS error. Emptied per launch.
/// Best-effort: null
/// rather than fail the spawn if the file can't be opened.
fn voice_log(home: &Path) -> (Stdio, Stdio) {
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
#[tauri::command(async)]
pub fn call_ducking_off() -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        Command::new(crate::system::program("reg"))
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

#[cfg(test)]
#[path = "tests/voice.rs"]
mod tests;

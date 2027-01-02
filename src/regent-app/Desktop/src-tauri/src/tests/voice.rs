//! The call token reaches the webview over IPC, read from the Regent home,
//! never fetched over HTTP (sandbox critic C3).

use super::{end_own, is_running, read_call_token, token_for, NOT_PROVEN, STARTED};
use std::process::{Command, Stdio};

#[test]
fn the_call_token_is_read_from_the_regent_home() {
    let home = tempfile::tempdir().unwrap();
    let err = read_call_token(home.path()).unwrap_err();
    assert!(err.contains("not started"), "{err}");
    std::fs::write(home.path().join("voice-call.token"), " 0123abcd\n").unwrap();
    assert_eq!(read_call_token(home.path()).unwrap(), "0123abcd");
    std::fs::write(home.path().join("voice-call.token"), "\n").unwrap();
    assert!(
        read_call_token(home.path()).is_err(),
        "an empty file is no token"
    );
}

/// The proof is the one in the voice server's own test (`domain/proof.rs`).
#[test]
fn the_token_goes_only_to_the_server_that_knows_it() {
    let home = tempfile::tempdir().unwrap();
    std::fs::write(home.path().join("voice-call.token"), "made-up-token").unwrap();
    let nonce = "000102030405060708090a0b0c0d0e0f";
    let proof = "7424f858d4901179dbe88786c7d2333d50f5c534d7f4033c296285570ef7c37f";
    let asks = |address, nonce, proof| token_for(home.path(), (address, nonce), proof);
    let here = "127.0.0.1:8000";
    assert_eq!(asks(here, nonce, proof).unwrap(), "made-up-token");
    let other = "ffffffffffffffffffffffffffffffff";
    for (address, nonce, proof) in [
        (here, nonce, ""),
        (here, other, proof),
        ("127.0.0.1:8001", nonce, proof),
    ] {
        assert_eq!(asks(address, nonce, proof).unwrap_err(), NOT_PROVEN);
    }
}

#[test]
fn a_second_server_waits_until_the_first_has_ended() {
    assert!(!is_running(&mut None), "nothing started yet");
    // Any program that waits on its input: it ends when the pipe closes.
    let mut child = Command::new(if cfg!(windows) { "findstr" } else { "cat" })
        .args(if cfg!(windows) { &["x"][..] } else { &[] })
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let input = child.stdin.take();
    let mut started = Some(child);
    assert!(is_running(&mut started));
    drop(input);
    started.as_mut().unwrap().wait().unwrap();
    assert!(!is_running(&mut started), "one that ended is started again");
}

#[test]
fn closing_the_app_ends_the_server_it_started() {
    end_own(); // nothing started: nothing to do
    let mut child = Command::new(if cfg!(windows) { "findstr" } else { "cat" })
        .args(if cfg!(windows) { &["x"][..] } else { &[] })
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    // Held here, so it doesn't end by itself.
    let _input = child.stdin.take();
    let mut said = child.stdout.take().unwrap();
    *STARTED.lock().unwrap() = Some(child);
    end_own();
    assert!(STARTED.lock().unwrap().is_none());
    // Its end of the pipe is closed only once the program is gone.
    std::io::Read::read_to_end(&mut said, &mut Vec::new()).unwrap();
}

/// A plain command runs on the window's own thread. Programs start one at a
/// time within a process, so this one waited there for the engine, which the
/// virus scanner held for seven seconds on a first start: "Not responding".
#[test]
fn what_starts_a_program_never_holds_the_window() {
    let on_the_window: Vec<&str> = include_str!("../voice.rs")
        .split("#[tauri::command]\n")
        .skip(1)
        .filter_map(|rest| rest.split('(').next())
        .collect();
    assert_eq!(on_the_window, ["pub fn voice_call_token"]);
}

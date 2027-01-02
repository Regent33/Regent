//! A command in the terminal starts the engine, asks one thing and closes the
//! pipe. The engine then has to be gone at once: on a new computer it held every
//! command for two seconds, for a model download that was thrown away each time.

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[test]
fn the_engine_leaves_as_soon_as_its_last_customer_does() {
    let home = tempfile::tempdir().unwrap();
    let mut engine = Command::new(env!("CARGO_BIN_EXE_regent-deacon"))
        .env("REGENT_HOME", home.path())
        .env_remove("REGENT_KEEPALIVE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut pipe = engine.stdin.take().unwrap();
    writeln!(
        pipe,
        r#"{{"jsonrpc":"2.0","id":1,"method":"version","params":{{}}}}"#
    )
    .unwrap();
    let mut answer = String::new();
    BufReader::new(engine.stdout.take().unwrap())
        .read_line(&mut answer)
        .unwrap();
    assert!(answer.contains("version"), "{answer}");

    drop(pipe);
    let closed = Instant::now();
    while engine.try_wait().unwrap().is_none() {
        if closed.elapsed() > Duration::from_secs(1) {
            engine.kill().unwrap();
            panic!("still there a second after the pipe closed");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(
        !home.path().join("models/fastembed").exists(),
        "one question is no reason to download a model"
    );
}

/// Setup asks this as administrator: a home made then would belong to them.
#[test]
fn the_version_is_told_without_touching_the_home() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let told = std::process::Command::new(env!("CARGO_BIN_EXE_regent-deacon"))
        .arg("--version")
        .env("REGENT_HOME", &home)
        .output()
        .unwrap();
    let said = String::from_utf8(told.stdout).unwrap();
    assert_eq!(
        said.trim(),
        concat!("regent-deacon ", env!("CARGO_PKG_VERSION"))
    );
    assert!(told.status.success() && !home.exists());
}

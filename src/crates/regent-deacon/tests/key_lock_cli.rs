//! `regent-deacon config keys …` as the CLI calls it: the real program, a
//! temporary home, made-up values.
#![cfg(windows)]

use serde_json::{Value, json};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

fn keys(home: &Path, args: &[&str], stdin: &str) -> Value {
    let mut child = Command::new(env!("CARGO_BIN_EXE_regent-deacon"))
        .args(["config", "keys"])
        .args(args)
        .env("REGENT_HOME", home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    input.write_all(stdin.as_bytes()).unwrap();
    drop(input);
    let out = child.wait_with_output().unwrap();
    serde_json::from_slice(&out.stdout).expect("an answer in JSON")
}

#[test]
fn lock_save_and_unlock_through_the_real_program() {
    let home = tempfile::tempdir().unwrap();
    let file = home.path().join(".env");
    let text = || std::fs::read_to_string(&file).unwrap();
    let plain = "# mine\nGROQ_API_KEY=made-up-one\nREGENT_WHISPER_LANG=en\n";
    std::fs::write(&file, plain).unwrap();

    let locked = keys(home.path(), &["lock"], "");
    assert_eq!(locked["status"], "ok");
    assert_eq!(locked["keys"], json!(["GROQ_API_KEY"]));
    assert_eq!(locked["settings"], json!(["REGENT_WHISPER_LANG"]));
    assert!(!text().contains("made-up") && text().contains("REGENT_WHISPER_LANG=en"));

    // What the CLI writes for a key it saves, and for a setting.
    let sealed = keys(home.path(), &["seal", "EXA_API_KEY"], "made-up-exa");
    let value = sealed["value"].as_str().unwrap();
    assert!(value.starts_with("enc:v1:"));
    let setting = keys(home.path(), &["seal", "REGENT_WHISPER_LANG"], "nl");
    assert_eq!(setting["value"], Value::Null);
    std::fs::write(&file, format!("{}EXA_API_KEY={value}\n", text())).unwrap();

    // What doctor asks about the key it found.
    let opens = keys(home.path(), &["check", "EXA_API_KEY"], value);
    assert_eq!(opens, json!({ "status": "ok", "value": null }));
    let shut = keys(home.path(), &["check", "EXA_API_KEY"], "enc:v1:AAAA");
    assert_eq!(shut["status"], "failed");

    let unlocked = keys(home.path(), &["unlock"], "");
    assert_eq!(unlocked["keys"], json!(["GROQ_API_KEY", "EXA_API_KEY"]));
    assert_eq!(text(), format!("{plain}EXA_API_KEY=made-up-exa\n"));

    std::fs::write(&file, "GROQ_API_KEY=enc:v1:AAAA\n").unwrap();
    let refused = keys(home.path(), &["unlock"], "");
    assert_eq!(refused["status"], "failed");
    let why = refused["detail"].as_str().unwrap();
    assert!(why.contains("regent keys set GROQ_API_KEY"), "{why}");
    assert_eq!(text(), "GROQ_API_KEY=enc:v1:AAAA\n");
}

/// The App hands the file's values to the engine as they stand. The engine
/// opens them: a list shows the end of the key, not of the locked text.
#[test]
fn an_engine_started_with_locked_text_uses_the_key() {
    let home = tempfile::tempdir().unwrap();
    let file = home.path().join(".env");
    // No model download in a test.
    let config = home.path().join("config.yaml");
    std::fs::write(config, "memory:\n  embeddings: false\n").unwrap();
    std::fs::write(&file, "EXA_API_KEY=made-up-value-9876\n").unwrap();
    keys(home.path(), &["lock"], "");
    let text = std::fs::read_to_string(&file).unwrap();
    let locked = text.trim().split_once('=').unwrap().1;

    let mut child = Command::new(env!("CARGO_BIN_EXE_regent-deacon"))
        .env("REGENT_HOME", home.path())
        .env("EXA_API_KEY", locked)
        .env("REGENT_NO_UPDATE_CHECK", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    writeln!(
        input,
        r#"{{"jsonrpc":"2.0","id":1,"method":"env.list","params":{{}}}}"#
    )
    .unwrap();
    let mut lines = std::io::BufRead::lines(std::io::BufReader::new(child.stdout.take().unwrap()));
    let answer = lines.find_map(|line| {
        let answer: Value = serde_json::from_str(&line.ok()?).ok()?;
        (answer["id"] == 1).then_some(answer)
    });
    drop(input);
    let _ = child.kill();
    let _ = child.wait();
    let answer = answer.expect("env.list answers").to_string();
    assert!(answer.contains("****9876"), "the key's own ending");
    assert!(!answer.contains("enc:v1:"));
}

use super::{save, HIDDEN};
use std::path::Path;

const NOW: &str = "2026-12-23 11:41:09 UTC";

/// A made-up Regent home, and the report saved from it.
fn report(files: &[(&str, &str)]) -> String {
    let home = tempfile::tempdir().unwrap();
    for (name, text) in files {
        let path = home.path().join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    std::fs::read_to_string(save(home.path(), "159.0", NOW).unwrap()).unwrap()
}

#[test]
fn it_is_one_text_file_in_the_debug_folder() {
    let home = tempfile::tempdir().unwrap();
    let path = save(home.path(), "159.0", NOW).unwrap();
    let name = Path::new("debug").join("regent-report-2026-12-23-11-41-09.txt");
    assert_eq!(path, home.path().join(name));
    let text = std::fs::read_to_string(path).unwrap();
    assert!(text.contains(concat!("Regent App ", env!("CARGO_PKG_VERSION"))));
    assert!(text.contains(NOW) && text.contains(std::env::consts::OS));
    assert!(text.contains("159.0"), "the web view's version: {text}");
}

#[test]
fn it_never_opens_the_keys_file_or_the_conversations() {
    let text = report(&[
        (".env", "OPENROUTER_API_KEY=made-up-value"),
        ("state.db", "my private question"),
        ("logs/voice-server.log", "heard: my private question"),
        ("logs/regent.log.2026-12-23", "INFO started"),
    ]);
    assert!(text.contains("INFO started"));
    assert!(!text.contains("made-up-value") && !text.contains("private question"));
}

#[test]
fn only_the_three_newest_logs_go_in() {
    let text = report(&[
        ("logs/regent.log.2026-12-20", "day twenty"),
        ("logs/regent.log.2026-12-21", "day twenty-one"),
        ("logs/regent.log.2026-12-22", "day twenty-two"),
        ("logs/regent.log.2026-12-23", "day twenty-three"),
    ]);
    assert!(!text.contains("day twenty\n"));
    for kept in ["day twenty-one", "day twenty-two", "day twenty-three"] {
        assert!(text.contains(kept), "{kept}");
    }
}

/// The engine logs a scheduled job's whole answer, which is conversation.
#[test]
fn a_scheduled_jobs_answer_is_left_out_of_the_log() {
    let line = r#"INFO cron tick job="mail" status=Ok summary="Your bank wrote: \n hello""#;
    let text = report(&[("logs/regent.log.2026-12-23", line)]);
    assert!(text.contains(r#"job="mail" status=Ok"#));
    assert!(!text.contains("bank"));
    let line = r#"INFO background review complete review=b outcome="user: my salary is 4321""#;
    let text = report(&[("logs/regent.log.2026-12-23", line)]);
    assert!(text.contains("review=b") && !text.contains("4321"));
}

#[test]
fn a_huge_log_keeps_its_newest_part() {
    let log = format!("oldest\n{}é newest\n", "filler line\n".repeat(300_000));
    let text = report(&[("logs/regent.log.2026-12-23", &log)]);
    assert!(text.len() < 2_100_000 && text.contains("newest") && !text.contains("oldest"));
}

#[test]
fn settings_keep_their_shape_but_no_secret_value() {
    let config = "\
model:
  default: some-model
  base_url: https://me:hunter2@example.com/v1
http:
  token: s3cret-1
providers:
  mine: {api_key_env: s3cret-2, kind: openai}
  list:
  - token: s3cret-3
    note: s3cret-4
mcp:
  servers:
    files:
      command: npx
      args:
      - --api-key
      - s3cret-5
      enabled: true
    web:
      url: https://example.com/mcp?key=s3cret-6
      env:
        MY_PAT: s3cret-9
      headers: {X-Mine: s3cret-10}
alerts:
  webhook_url: https://hooks.example.com/s3cret-11
Password: |
  s3cret-7

  s3cret-8
memory:
  home: D:/notes
";
    let text = report(&[("config.yaml", config)]);
    assert!(
        !text.contains("s3cret") && !text.contains("hunter2"),
        "{text}"
    );
    for kept in [
        "default: some-model",
        "@example.com/v1",
        "command: npx",
        "enabled: true",
        "home: D:/notes",
        &format!("  token: {HIDDEN}"),
    ] {
        assert!(text.contains(kept), "{kept} is missing: {text}");
    }
}

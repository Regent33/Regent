//! Credential reload and BOM regression cases.
use super::super::*;

#[test]
fn leading_bom_does_not_hide_the_first_env_var() {
    // A .env written with a UTF-8 BOM (editors/PowerShell) must still expose
    // its first key — regression for REGENT_API_KEY showing as "not set".
    // Tested at the read layer directly to avoid racing on the global
    // REGENT_HOME env var with the other tests.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(".env");
    std::fs::write(
        &path,
        "\u{feff}REGENT_API_KEY=sk-or-abcd1234\nOLLAMA_API_KEY=ol-xyz9\n",
    )
    .unwrap();
    let lines = read_lines(&path).expect("the fixture is readable");
    // The BOM sits only at the file start, so it can hide ONLY the first
    // key — assert both the first (was hidden) and a later one resolve.
    assert_eq!(
        line_index(&lines, "REGENT_API_KEY"),
        Some(0),
        "BOM must not hide the first var"
    );
    assert_eq!(
        line_index(&lines, "OLLAMA_API_KEY"),
        Some(1),
        "later vars unaffected"
    );
}

/// Owner, 2026-10-20: "vision is out of credits but I still have credits".
/// Config said OpenRouter; a stale vision key in .env won it back each time
/// .env moved. A var the deacon's routing lists stays the routing's.
#[test]
fn reload_leaves_a_routed_vision_key_alone() {
    let var = "TEST_ROUTED_VISION_API_KEY";
    unsafe { std::env::set_var(var, "configured") };
    unsafe { std::env::set_var("REGENT_VISION_AUTO", var) };
    assert_eq!(apply_credential_lines(&[format!("{var}=stale")]), 0);
    assert_eq!(std::env::var(var).ok().as_deref(), Some("configured"));
    unsafe { std::env::remove_var("REGENT_VISION_AUTO") };
    unsafe { std::env::remove_var(var) };
}

#[test]
fn reload_applies_changed_credentials_and_skips_the_rest() {
    // Unique var name → no interference with parallel tests; tested via the
    // pure helper so it never races the global REGENT_HOME.
    let var = "TEST_RELOAD_ONLY_API_KEY";
    unsafe { std::env::remove_var(var) };
    let lines = vec![
        format!("{var}=v1"),
        "TEST_NUMBERED_API_KEY_2=backup".to_owned(),
        "TEST_RELOAD_ONLY_MODEL=gpt".to_owned(), // not a credential → skipped
        "TEST_NUL_API_KEY=bad\0value".to_owned(), // set_var would panic → skipped
        "# a comment".to_owned(),
    ];
    assert_eq!(apply_credential_lines(&lines), 2, "credentials applied");
    assert_eq!(std::env::var(var).ok().as_deref(), Some("v1"));
    assert_eq!(
        std::env::var("TEST_NUMBERED_API_KEY_2").ok().as_deref(),
        Some("backup")
    );
    assert!(
        std::env::var("TEST_RELOAD_ONLY_MODEL").is_err(),
        "non-credential var must not be merged"
    );
    assert!(
        std::env::var("TEST_NUL_API_KEY").is_err(),
        "a NUL value must never reach set_var"
    );
    // Unchanged value → no churn.
    assert_eq!(
        apply_credential_lines(&lines),
        0,
        "no re-apply when unchanged"
    );
    // Changed value → applied.
    assert_eq!(apply_credential_lines(&[format!("{var}=v2")]), 1);
    assert_eq!(std::env::var(var).ok().as_deref(), Some("v2"));
    unsafe { std::env::remove_var(var) };
    unsafe { std::env::remove_var("TEST_NUMBERED_API_KEY_2") };
}

#[test]
fn an_unmoved_dotenv_is_skipped_but_an_edited_one_is_not() {
    // The turn-path skip: first sight reads, a second look at the same bytes
    // does not, and a real edit is picked up. A key saved mid-session still
    // has to apply THIS turn — that was a shipped bug fix, so the "changed"
    // half of this matters more than the "unchanged" half.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(".env");
    let mut last = None;
    assert!(
        !dotenv_moved(&path, &mut last),
        "a .env that does not exist has nothing to merge"
    );

    std::fs::write(&path, "A_KEY=v1\n").unwrap();
    assert!(dotenv_moved(&path, &mut last), "first sight always reads");
    assert!(!dotenv_moved(&path, &mut last), "unchanged file is skipped");

    // A longer value moves the length even if the clock has not ticked, which
    // is the case a same-tick mtime alone would miss.
    std::fs::write(&path, "A_KEY=v2-longer\n").unwrap();
    assert!(dotenv_moved(&path, &mut last), "an edit must be picked up");
    assert!(!dotenv_moved(&path, &mut last), "and only picked up once");
}

/// Exercise the real boot merge and log mask in an isolated process. Other
/// tests run in parallel and must never see gateway credentials or auth flags.
#[test]
fn gateway_startup_fields_are_loaded_without_posture() {
    let fields = [
        "WHATSAPP_PHONE_NUMBER_ID",
        "MATTERMOST_URL",
        "TWILIO_ACCOUNT_SID",
        "TWILIO_FROM_NUMBER",
        "TWILIO_VOICE_GREETING",
        "WECOM_AGENT_ID",
        "MAILGUN_DOMAIN",
        "MAILGUN_FROM",
        "JIRA_EMAIL",
        "JIRA_BASE_URL",
        "AZURE_DEVOPS_ORG_URL",
        "AZURE_DEVOPS_BASIC_USER",
        "GCHAT_AUDIENCE",
        "AZURE_DEVOPS_PAT",
        "AZURE_DEVOPS_BASIC_PASS",
    ];
    let denied = [
        "REGENT_ALLOW_ALL",
        "REGENT_TELEGRAM_ALLOW_ALL",
        "REGENT_ALLOWED_USERS",
        "REGENT_TELEGRAM_ALLOWED_USERS",
        "REGENT_AUTO_APPROVE",
        "REGENT_SANDBOX",
        "REGENT_BASE_URL",
        "REGENT_BROWSER_MCP_URL",
        "FAKE_SLACK_URL",
        "MATTERMOST_URL_2",
        "REGENT_MODEL",
    ];
    if std::env::var_os("REGENT_GATEWAY_MERGE_TEST").is_none() {
        let home = tempfile::tempdir().unwrap();
        let lines = fields
            .iter()
            .chain(&denied)
            .map(|name| format!("{name} = fixture-value-for-{name}\n"))
            .collect::<String>();
        std::fs::write(home.path().join(".env"), lines).unwrap();
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .arg("gateway_startup_fields_are_loaded_without_posture")
            .env_clear()
            .env("REGENT_GATEWAY_MERGE_TEST", "1")
            .env("REGENT_HOME", home.path())
            .status()
            .unwrap();
        assert!(result.success());
        return;
    }
    assert_eq!(reload_credentials_from_dotenv(), fields.len());
    for name in fields {
        assert_eq!(
            std::env::var(name).unwrap(),
            format!("fixture-value-for-{name}")
        );
    }
    for name in denied {
        assert!(
            std::env::var_os(name).is_none(),
            "unexpected load of {name}"
        );
    }
    for name in ["AZURE_DEVOPS_PAT", "AZURE_DEVOPS_BASIC_PASS"] {
        assert_eq!(
            regent_kernel::redact_secrets(&format!("response fixture-value-for-{name}")),
            "response ***"
        );
    }
}

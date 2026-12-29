use super::*;

fn held_back(name: &str, value: &str) -> bool {
    withheld(OsStr::new(name), OsStr::new(value), |v| {
        v.contains("sk-own-0123456789")
    })
}

#[test]
fn a_credential_is_held_back_by_its_name() {
    for name in [
        "ANTHROPIC_API_KEY",
        "SLACK_BOT_TOKEN",
        "DISCORD_PUBLIC_KEY",
        "DB_PASSWORD",
        "MY_SECRET",
        "ssh_private_key",
        "AZURE_DEVOPS_PAT",
        "AZURE_DEVOPS_BASIC_PASS",
        "AWS_CREDS",
        "SENTRY_DSN",
        "NPM_CONFIG__AUTH",
        "TEAMS_WEBHOOK_URL",
        "SESSION_COOKIE",
    ] {
        assert!(held_back(name, "anything"), "{name} reached the child");
    }
}

#[test]
fn what_programs_need_stays() {
    for name in [
        "PATH",
        "HOME",
        "USERPROFILE",
        "LANG",
        "TERM",
        "CARGO_HOME",
        "REGENT_HOME",
        "SSH_AUTH_SOCK",
        "OLDPWD",
        "PWD",
        "NODE_ENV",
    ] {
        assert!(!held_back(name, "C:/some/where"), "{name} was held back");
    }
}

/// The name says nothing; the value carries the key.
#[test]
fn a_value_that_holds_one_of_regents_keys_is_held_back() {
    assert!(held_back(
        "REGENT_PROVIDER_CHAIN",
        r#"[{"key":"sk-own-0123456789"}]"#
    ));
    assert!(!held_back("REGENT_PROVIDER_CHAIN", "openrouter,ollama"));
    // Losing PATH would stop every program from starting.
    assert!(!held_back("PATH", "/usr/bin:/sk-own-0123456789"));
}

#[test]
fn a_login_inside_a_url_is_held_back_except_a_proxys() {
    assert!(held_back("DATABASE_URL", "postgres://app:pw@db/x"));
    assert!(!held_back("DATABASE_URL", "postgres://db/x?to=a:b@c"));
    assert!(!held_back("REPO", "ssh://git@host/x"));
    assert!(!held_back("HTTPS_PROXY", "http://me:pw@proxy:8080"));
}

/// The caller's own choice wins: that value was meant for this child.
#[test]
fn a_variable_set_on_the_command_stays() {
    let mut cmd = Command::new("anything");
    cmd.env("TRELLO_TOKEN", "for-this-child");
    without_keys(&mut cmd);
    let set = cmd
        .get_envs()
        .any(|(name, value)| name == "TRELLO_TOKEN" && value == Some(OsStr::new("for-this-child")));
    assert!(set);
}

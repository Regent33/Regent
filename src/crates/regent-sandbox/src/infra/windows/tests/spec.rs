//! The pure half of the Windows default tier, tested on every OS.

use super::*;
use std::net::SocketAddr;
use std::path::Path;

fn proxy() -> SocketAddr {
    "127.0.0.1:41234".parse().unwrap()
}

pub(super) fn env_with(
    pairs: &[(&str, &str)],
    exists: impl Fn(&Path) -> bool,
) -> Vec<(String, String)> {
    let base = pairs.iter().map(|(k, v)| (k.to_string(), v.to_string()));
    let (turn, cache) = (Path::new(r"C:\t\turn"), Path::new(r"C:\cache"));
    sandbox_env(base, proxy(), turn, cache, exists)
}

fn env_of(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    env_with(pairs, |_| false)
}

pub(super) fn get<'a>(env: &'a [(String, String)], name: &str) -> Vec<&'a str> {
    env.iter()
        .filter(|(k, _)| k.eq_ignore_ascii_case(name))
        .map(|(_, v)| v.as_str())
        .collect()
}

#[test]
fn proxy_vars_are_forced_over_whatever_the_caller_passed() {
    let env = env_of(&[
        ("https_proxy", "http://evil.example:8080"),
        ("HTTP_PROXY", "http://evil.example:8080"),
        ("all_proxy", "socks5://evil.example:1080"),
        ("PATH", r"C:\Windows\System32"),
    ]);
    assert_eq!(get(&env, "HTTP_PROXY"), ["http://127.0.0.1:41234"]);
    assert_eq!(get(&env, "HTTPS_PROXY"), ["http://127.0.0.1:41234"]);
    assert_eq!(get(&env, "ALL_PROXY"), ["socks5h://127.0.0.1:41234"]);
    assert_eq!(get(&env, "NODE_USE_ENV_PROXY"), ["1"]);
    assert_eq!(get(&env, "PATH"), [r"C:\Windows\System32"]);
}

/// The critic's 20 credential names (I1): an allowlist, not a filter.
pub const FAKE_CREDENTIALS: &[&str] = &[
    "GITHUB_PAT",
    "NPM_CONFIG__AUTH",
    "DATABASE_URL",
    "SENTRY_DSN",
    "DISCORD_WEBHOOK_URL",
    "OPENROUTER_KEYS",
    "SMTP_PASS",
    "MYSQL_PWD",
    "DOCKER_AUTH_CONFIG",
    "GOOGLE_CREDS",
    "REGENT_BROWSER_MCP_URL",
    "SLACK_SIGNING",
    "TWILIO_AUTH",
    "CODEX_COOKIE",
    "OPENAI_API_KEY",
    "ANTHROPIC_API_KEY",
    "AWS_SECRET_ACCESS_KEY",
    "GITHUB_TOKEN",
    "AWS_SESSION_TOKEN",
    "HF_TOKEN",
];

#[test]
fn only_allowlisted_names_reach_the_command() {
    let mut base: Vec<(&str, &str)> = FAKE_CREDENTIALS.iter().map(|k| (*k, "leak")).collect();
    base.extend([
        ("Path", r"C:\Windows\System32"),
        ("SystemRoot", r"C:\Windows"),
        ("LC_ALL", "C"),
        ("PROCESSOR_ARCHITECTURE", "AMD64"),
        ("USERPROFILE", r"C:\Users\me"),
    ]);
    let env = env_of(&base);
    assert!(env.iter().all(|(_, v)| v != "leak"), "{env:?}");
    for kept in ["Path", "SystemRoot", "LC_ALL", "PROCESSOR_ARCHITECTURE"] {
        assert_eq!(get(&env, kept).len(), 1, "{kept} missing");
    }
    // Home is the turn temp: nothing home-relative of the owner's leaks in.
    assert_eq!(get(&env, "USERPROFILE"), [r"C:\t\turn"]);
    assert_eq!(get(&env, "HOME"), [r"C:\t\turn"]);
}

/// Sandbox critic r2 M2: the `LC_` prefix let `LC_MY_TOKEN` through.
#[test]
fn locale_and_processor_variables_pass_by_name_only() {
    let env = env_of(&[
        ("LC_MY_TOKEN", "leak-lc"),
        ("LC_ALL", "C"),
        ("LC_CTYPE", "C.UTF-8"),
        ("PROCESSOR_IDENTIFIER", "Intel64 Family 6"),
        ("PROCESSOR_SECRET", "leak-cpu"),
    ]);
    assert!(env.iter().all(|(_, v)| !v.starts_with("leak")), "{env:?}");
    assert_eq!(get(&env, "LC_ALL"), ["C"]);
    assert_eq!(get(&env, "LC_CTYPE"), ["C.UTF-8"]);
    assert_eq!(get(&env, "PROCESSOR_IDENTIFIER"), ["Intel64 Family 6"]);
}

#[test]
fn no_proxy_of_the_callers_is_dropped_and_only_this_computer_goes_past_it() {
    let env = env_of(&[("NO_PROXY", "*"), ("no_proxy", "localhost")]);
    assert_eq!(
        get(&env, "NO_PROXY"),
        ["localhost,127.0.0.1,::1"],
        "{env:?}"
    );
}

#[test]
fn temp_points_at_the_turn_temp_dir() {
    let env = env_of(&[("TEMP", r"C:\Users\me\AppData\Local\Temp"), ("tmp", "x")]);
    assert_eq!(get(&env, "TEMP"), [r"C:\t\turn"]);
    assert_eq!(get(&env, "TMP"), [r"C:\t\turn"]);
}

#[test]
fn names_that_would_break_the_block_are_dropped() {
    let env = env_of(&[("=C:", r"C:\x"), ("", "v"), ("A=B", "v"), ("NUL", "a\0b")]);
    for (k, v) in &env {
        assert!(
            !k.is_empty() && !k.contains('=') && !v.contains('\0'),
            "{k}={v}"
        );
    }
}

#[test]
fn env_is_sorted_without_case_and_has_no_duplicate_names() {
    let env = env_of(&[("Path", "a"), ("PATH", "b"), ("zeta", "z"), ("Alpha", "a")]);
    let names: Vec<String> = env.iter().map(|(k, _)| k.to_uppercase()).collect();
    let mut sorted = names.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(names, sorted);
}

#[test]
fn env_block_is_nul_separated_utf16_ending_in_two_nuls() {
    let env = vec![
        ("A".to_string(), "1".to_string()),
        ("B".to_string(), "é".to_string()),
    ];
    let want: Vec<u16> = "A=1\0B=é\0\0".encode_utf16().collect();
    assert_eq!(env_block(&env), want);
    assert_eq!(env_block(&[]), [0, 0]);
}

#[test]
fn command_line_runs_cmd_by_full_path_with_the_command_verbatim() {
    let line = command_line(
        Path::new(r"C:\Windows\System32\cmd.exe"),
        r#"echo "a b" > out.txt"#,
    );
    assert_eq!(
        line,
        r#""C:\Windows\System32\cmd.exe" /C echo "a b" > out.txt"#
    );
}

#[test]
fn synthetic_sids_are_tagged_and_fresh_each_time() {
    let a = synthetic_sid(fresh_seed());
    let b = synthetic_sid(fresh_seed());
    assert!(a.starts_with("S-1-5-21-1380404820-"), "{a}");
    assert_eq!(a.split('-').count(), 8, "{a}");
    assert_ne!(a, b);
}

#[test]
fn privileged_groups_are_disabled_and_writes_are_restricted_to_known_sids() {
    // Hyper-V Administrators could start a VM that shares any host folder.
    assert!(DISABLED_GROUPS.contains(&"S-1-5-32-578"));
    assert!(DISABLED_GROUPS.contains(&"S-1-5-32-544"));
    assert_eq!(RESTRICTING_WELL_KNOWN, ["S-1-1-0"]);
}

#[test]
fn job_limits_cap_memory_and_processes() {
    let l = JobLimits::default();
    assert!(l.memory_mb >= 1024 && l.processes >= 16, "{l:?}");
}

#[test]
fn the_native_limits_name_the_vault_dpapi_and_the_network() {
    for needle in [
        "Credential Manager",
        "DPAPI",
        "network",
        "put back",
        "Chat-platform",
    ] {
        assert!(NATIVE_LIMITS.contains(needle), "missing {needle:?}");
    }
}

#[test]
fn the_network_ceiling_is_stated_in_plain_words() {
    assert!(!NETWORK_CEILING.contains("one approved UAC"));
    assert!(NATIVE_LIMITS.contains("persistent tool cache"));
    for needle in [
        "not enforced",
        "HTTP_PROXY",
        "ignores",
        "full tier",
        "VM tier",
    ] {
        assert!(NETWORK_CEILING.contains(needle), "missing {needle:?}");
    }
}

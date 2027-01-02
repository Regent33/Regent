//! The macOS and Linux tiers' environment, tested on every OS.

use super::*;
use std::path::Path;

fn env_of(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    let base = pairs.iter().map(|(k, v)| (k.to_string(), v.to_string()));
    posix_env(
        base,
        "127.0.0.1:41234".parse().unwrap(),
        Path::new("/t/turn"),
    )
}

fn get<'a>(env: &'a [(String, String)], name: &str) -> Vec<&'a str> {
    let named = env.iter().filter(|(k, _)| k == name);
    named.map(|(_, v)| v.as_str()).collect()
}

#[test]
fn only_allowlisted_names_pass() {
    let env = env_of(&[
        ("PATH", "/usr/bin:/bin"),
        ("LANG", "en_US.UTF-8"),
        ("OPENAI_API_KEY", "sk-live"),
        ("AWS_SECRET_ACCESS_KEY", "aws"),
        ("LC_MY_TOKEN", "tok"),
        ("SSH_AUTH_SOCK", "/tmp/ssh-x/agent.1"),
        ("DBUS_SESSION_BUS_ADDRESS", "unix:path=/run/user/1000/bus"),
    ]);
    assert_eq!(get(&env, "PATH"), ["/usr/bin:/bin"]);
    assert_eq!(get(&env, "LANG"), ["en_US.UTF-8"]);
    let names: Vec<&str> = env.iter().map(|(k, _)| k.as_str()).collect();
    for secret in [
        "OPENAI_API_KEY",
        "AWS_SECRET_ACCESS_KEY",
        "LC_MY_TOKEN",
        "SSH_AUTH_SOCK",
        "DBUS_SESSION_BUS_ADDRESS",
    ] {
        assert!(!names.contains(&secret), "{secret} leaked: {names:?}");
    }
}

#[test]
fn every_proxy_variable_points_at_the_proxy_in_both_cases() {
    // curl reads only the lowercase `http_proxy`; others read either.
    let env = env_of(&[("http_proxy", "http://evil:8080"), ("NO_PROXY", "*")]);
    for name in ["HTTP_PROXY", "HTTPS_PROXY", "http_proxy", "https_proxy"] {
        assert_eq!(get(&env, name), ["http://127.0.0.1:41234"], "{name}");
    }
    for name in ["ALL_PROXY", "all_proxy"] {
        assert_eq!(get(&env, name), ["socks5h://127.0.0.1:41234"], "{name}");
    }
    // `curl localhost:3000` asks the server the command has started.
    for name in ["NO_PROXY", "no_proxy"] {
        assert_eq!(get(&env, name), ["localhost,127.0.0.1,::1"], "{name}");
    }
}

#[test]
fn home_and_temp_are_the_turn_temp_dir() {
    let env = env_of(&[("HOME", "/home/owner"), ("TMPDIR", "/var/folders/x")]);
    assert_eq!(get(&env, "HOME"), ["/t/turn"]);
    assert_eq!(get(&env, "TMPDIR"), ["/t/turn"]);
}

#[test]
fn names_that_would_break_the_block_are_dropped() {
    let env = env_of(&[("", "x"), ("A=B", "x"), ("TERM", "a\0b")]);
    assert!(get(&env, "TERM").is_empty(), "{env:?}");
    assert!(env.iter().all(|(k, _)| !k.is_empty() && !k.contains('=')));
}

#[test]
fn rustup_can_find_installed_toolchains_but_cargo_uses_a_clean_home() {
    let env = env_of(&[
        ("HOME", "/home/owner"),
        ("CARGO_HOME", "/private"),
        ("CARGO_REGISTRY_TOKEN", "secret"),
    ]);
    assert_eq!(get(&env, "RUSTUP_HOME"), ["/home/owner/.rustup"]);
    assert_eq!(get(&env, "CARGO_HOME"), ["/t/turn/.cargo"]);
    assert!(get(&env, "CARGO_REGISTRY_TOKEN").is_empty());
    let custom = env_of(&[("HOME", "/home/owner"), ("RUSTUP_HOME", "/opt/rustup")]);
    assert_eq!(get(&custom, "RUSTUP_HOME"), ["/opt/rustup"]);
}

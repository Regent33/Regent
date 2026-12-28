//! The Seatbelt profile, tested on every OS. The live macOS probes prove
//! `sandbox-exec` reads it as meant.

use super::*;
use std::path::PathBuf;

fn p(s: &str) -> PathBuf {
    PathBuf::from(s)
}

/// A session inside a denied Regent home, a protected `.git`, a key.
fn sample() -> Profile {
    let ws = "/Users/u/.regent/workspaces/s1";
    profile(
        &[p(ws), p("/private/var/folders/t/turn")],
        &[
            p("/Users/u/.ssh"),
            p("/Users/u/.regent"),
            p(&format!("{ws}/secret.txt")),
        ],
        &[p("/Users/u/.regent"), p("/Users/u/.regent/workspaces")],
        &[p(&format!("{ws}/.git")), p(&format!("{ws}/.vscode"))],
        41234,
    )
}

/// The param holding `path`, as the profile names it.
fn param(pr: &Profile, path: &str) -> String {
    let found = pr.params.iter().find(|(_, v)| v == Path::new(path));
    format!(
        "(param \"{}\")",
        found.unwrap_or_else(|| panic!("{path} unnamed")).0
    )
}

#[test]
fn everything_is_denied_unless_allowed() {
    let pr = sample();
    assert!(
        pr.text.starts_with("(version 1)\n(deny default)\n"),
        "{}",
        pr.text
    );
    // No blanket allows: each allow names what it opens.
    for line in pr.text.lines() {
        assert_ne!(line.trim(), "(allow default)");
        assert_ne!(line.trim(), "(allow file-write*)");
        assert_ne!(line.trim(), "(allow network*)");
    }
}

#[test]
fn the_network_is_the_proxys_port_on_loopback_only() {
    let pr = sample();
    let net: Vec<&str> = pr.text.lines().filter(|l| l.contains("network")).collect();
    assert_eq!(
        net,
        ["(allow network-outbound (remote ip \"localhost:41234\"))"]
    );
}

#[test]
fn reads_skip_denied_paths_but_a_session_inside_one_is_open() {
    let pr = sample();
    let (ssh, home) = (param(&pr, "/Users/u/.ssh"), param(&pr, "/Users/u/.regent"));
    let ws = param(&pr, "/Users/u/.regent/workspaces/s1");
    let secret = param(&pr, "/Users/u/.regent/workspaces/s1/secret.txt");
    let reads: Vec<&str> = pr
        .text
        .lines()
        .filter(|l| l.contains("file-read*"))
        .collect();
    let everywhere = reads.iter().find(|l| l.contains(&ssh)).unwrap();
    for d in [&ssh, &home, &secret] {
        assert!(
            everywhere.contains(&format!("(require-not (subpath {d}))")),
            "{everywhere}"
        );
    }
    let session = reads
        .iter()
        .find(|l| l.contains(&format!("(require-all (subpath {ws})")))
        .unwrap();
    assert!(
        session.contains(&format!("(require-not (subpath {secret}))")),
        "{session}"
    );
    assert!(
        !session.contains(&home),
        "a shallower denial must not close it: {session}"
    );
    // The home itself lists (names only) on the way in.
    let listed = reads.iter().find(|l| l.contains("(literal")).unwrap();
    assert!(listed.contains(&home), "{listed}");
}

#[test]
fn writes_go_only_to_the_writable_roots_and_never_to_protected_paths() {
    let pr = sample();
    let ws = param(&pr, "/Users/u/.regent/workspaces/s1");
    let turn = param(&pr, "/private/var/folders/t/turn");
    let git = param(&pr, "/Users/u/.regent/workspaces/s1/.git");
    let vscode = param(&pr, "/Users/u/.regent/workspaces/s1/.vscode");
    let writes: Vec<&str> = pr
        .text
        .lines()
        .filter(|l| l.contains("file-write*"))
        .collect();
    let in_ws = writes
        .iter()
        .find(|l| l.contains(&format!("(require-all (subpath {ws})")))
        .unwrap();
    for guarded in [&git, &vscode] {
        assert!(
            in_ws.contains(&format!("(require-not (subpath {guarded}))")),
            "{in_ws}"
        );
    }
    assert!(writes.contains(&format!("(allow file-write* (subpath {turn}))").as_str()));
    // Git's data under `.git` stays writable (with its lock files): `git
    // commit` works. Nothing else there is.
    let data = writes
        .iter()
        .find(|l| l.contains(&format!("(require-all (subpath {git})")))
        .unwrap();
    for name in ["objects", "refs", "index", "HEAD", "MERGE_"] {
        assert!(data.contains(name), "{name} missing: {data}");
    }
    assert!(
        !data.contains("config") && !data.contains("hooks"),
        "{data}"
    );
}

#[test]
fn paths_reach_seatbelt_as_parameters_never_inside_the_text() {
    let pr = profile(&[p("/Users/u/we\"ird) (allow default")], &[], &[], &[], 1);
    assert!(!pr.text.contains("we\"ird"), "{}", pr.text);
    let args = sandbox_exec_args(&pr, "echo hi");
    let args: Vec<String> = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    assert_eq!(args[0], "-p");
    assert_eq!(args[1], pr.text);
    assert!(
        args.contains(&"P0=/Users/u/we\"ird) (allow default".to_string()),
        "{args:?}"
    );
    assert!(
        args.ends_with(&["/bin/sh", "-c", "echo hi"].map(String::from)),
        "{args:?}"
    );
}

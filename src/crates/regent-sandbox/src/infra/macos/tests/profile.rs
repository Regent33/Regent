//! The Seatbelt profile, tested on every OS. The live macOS probes prove
//! `sandbox-exec` reads it as meant.

use super::*;
use std::path::PathBuf;

const WS: &str = "/Users/u/.regent/workspaces/s1";
const TURN: &str = "/private/var/folders/t/turn";

fn p(s: &str) -> PathBuf {
    PathBuf::from(s)
}

fn opens<'a>(writable: &'a [PathBuf], denied: &'a [PathBuf]) -> Opens<'a> {
    Opens {
        writable,
        denied,
        listable: &[],
        protected: &[],
        git: &[],
        temp: Path::new(TURN),
        proxy_port: 41234,
        local_servers: false,
        websites: false,
        marks: &[],
    }
}

/// A session inside a denied Regent home, a protected `.git`, a key.
fn sample() -> Profile {
    profile(&Opens {
        listable: &[p("/Users/u/.regent"), p("/Users/u/.regent/workspaces")],
        protected: &[p(&format!("{WS}/.git")), p(&format!("{WS}/.vscode"))],
        ..opens(
            &[p(WS), p(TURN)],
            &[
                p("/Users/u/.ssh"),
                p("/Users/u/.regent"),
                p(&format!("{WS}/conf/secret.txt")),
            ],
        )
    })
}

/// The param holding `path`, as the profile names it.
fn param(pr: &Profile, path: &str) -> String {
    let found = pr.params.iter().find(|(_, v)| v == Path::new(path));
    let found = found.unwrap_or_else(|| panic!("{path} unnamed"));
    format!("(param \"{}\")", found.0)
}

/// Whether a rule names this path among those it doesn't open.
fn leaves_out(rule: &str, path: &str) -> bool {
    let not = rule.split_once("(require-not").map(|(_, not)| not);
    not.is_some_and(|not| not.contains(&format!("(subpath {path})")))
}

fn lines<'a>(pr: &'a Profile, with: &str) -> Vec<&'a str> {
    pr.text.lines().filter(|l| l.contains(with)).collect()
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
    let blanket = [
        "(allow default)",
        "(allow file-write*)",
        "(allow network*)",
        "(allow sysctl-read)",
    ];
    for line in pr.text.lines() {
        assert!(!blanket.contains(&line.trim()), "{line}");
    }
    let depth = |c: char| pr.text.matches(c).count();
    assert_eq!(depth('('), depth(')'), "{}", pr.text);
}

/// `kern.procargs2` held the engine's keys (critic, 2027-01-02).
#[test]
fn what_other_programs_were_started_with_stays_closed() {
    let all = sample().text;
    let names = |kind: &str| -> Vec<String> {
        let before = format!("({kind} \"");
        let parts = all.split(&before).skip(1);
        parts
            .map(|p| p.split('"').next().unwrap().to_owned())
            .collect()
    };
    let (whole, begins) = (names("sysctl-name"), names("sysctl-name-prefix"));
    assert!(whole.len() > 5 && begins.len() > 10, "{whole:?} {begins:?}");
    for closed in ["kern.procargs", "kern.procargs2", "kern.procargs2.4711"] {
        assert!(!whole.iter().any(|name| name == closed), "{closed}");
        assert!(
            !begins.iter().any(|name| closed.starts_with(name)),
            "{closed}"
        );
    }
}

#[test]
fn the_network_is_the_proxys_port_and_sockets_in_the_temp_folder() {
    let pr = sample();
    let turn = param(&pr, TURN);
    let out = [
        r#"(allow network-outbound (remote ip "localhost:41234"))"#.to_owned(),
        format!("  (allow network-outbound (remote unix-socket (subpath {turn}))))"),
    ];
    assert_eq!(lines(&pr, "network-outbound"), out);
    // A server is for this computer only.
    let server = r#"(allow network-inbound (local ip "localhost:*"))"#;
    assert_eq!(lines(&pr, "network-inbound"), [server]);
}

#[test]
fn the_persons_own_servers_are_reached_only_when_they_said_so() {
    let pr = profile(&Opens {
        local_servers: true,
        ..opens(&[], &[])
    });
    assert_eq!(
        lines(&pr, "remote ip"),
        [r#"(allow network-outbound (remote ip "localhost:*"))"#]
    );
}

#[test]
fn certificates_are_looked_at_only_with_a_website_allowed() {
    assert!(lines(&sample(), "trustd").is_empty());
    let pr = profile(&Opens {
        websites: true,
        marks: &["regent.sandbox.1.2".into()],
        ..opens(&[], &[])
    });
    let services: Vec<_> = lines(&pr, "mach-lookup");
    assert_eq!(services.len(), 3, "{services:?}");
    assert!(services[1].contains("\"com.apple.trustd.agent\""));
    assert!(services[2].contains("\"regent.sandbox.1.2\""));
}

#[test]
fn reads_skip_denied_paths_but_a_session_inside_one_is_open() {
    let pr = sample();
    let (ssh, home) = (param(&pr, "/Users/u/.ssh"), param(&pr, "/Users/u/.regent"));
    let (ws, secret) = (param(&pr, WS), param(&pr, &format!("{WS}/conf/secret.txt")));
    let reads = lines(&pr, "file-read*");
    let everywhere = reads.iter().find(|l| l.contains(&ssh)).unwrap();
    for d in [&ssh, &home, &secret] {
        assert!(leaves_out(everywhere, d), "{everywhere}");
    }
    let session = format!("(require-all (subpath {ws})");
    let session = reads.iter().find(|l| l.contains(&session)).unwrap();
    assert!(leaves_out(session, &secret), "{session}");
    assert!(
        !session.contains(&home),
        "a shallower denial must not close it: {session}"
    );
    // The home itself lists (names only) on the way in.
    let listed = reads
        .iter()
        .find(|l| l.contains("(literal (param"))
        .unwrap();
    assert!(listed.contains(&home), "{listed}");
}

/// 170 single nots cost each command on a Mac 100 ms (2026-12-29).
#[test]
fn what_is_closed_stands_in_one_group() {
    let closed: Vec<PathBuf> = (0..170).map(|n| p(&format!("/h/{n}"))).collect();
    let pr = profile(&opens(&[], &closed));
    let reads = lines(&pr, "file-read*");
    let rule = reads.iter().find(|l| l.contains("subpath")).unwrap();
    assert_eq!(rule.matches("(require-not").count(), 1);
    assert!((0..170).all(|n| leaves_out(rule, &param(&pr, &format!("/h/{n}")))));
}

#[test]
fn writes_go_only_to_the_writable_roots_and_never_to_protected_paths() {
    let pr = sample();
    let (ws, turn) = (param(&pr, WS), param(&pr, TURN));
    let git = param(&pr, &format!("{WS}/.git"));
    let vscode = param(&pr, &format!("{WS}/.vscode"));
    let writes = lines(&pr, "(allow file-write*");
    let in_ws = format!("(require-all (subpath {ws})");
    let in_ws = writes.iter().find(|l| l.contains(&in_ws)).unwrap();
    for guarded in [&git, &vscode] {
        assert!(leaves_out(in_ws, guarded), "{in_ws}");
    }
    assert!(writes.contains(&format!("(allow file-write* (subpath {turn}))").as_str()));
    // Git's data under `.git` stays writable (with its lock files): `git
    // commit` works. Nothing else there is.
    let data = format!("(require-all (subpath {git})");
    let data = writes.iter().find(|l| l.contains(&data)).unwrap();
    for name in ["objects", "refs", "index", "HEAD", "MERGE_"] {
        assert!(data.contains(name), "{name} missing: {data}");
    }
    assert!(
        !data.contains("config") && !data.contains("hooks"),
        "{data}"
    );
}

#[test]
fn a_terminal_is_only_its_makers() {
    let pr = sample();
    let (_, last) = pr.text.split_once("(deny file-read-data").unwrap();
    let (closed, own) = last.split_once("(allow file-read-data").unwrap();
    assert!(closed.contains("^/dev/tty") && own.contains("com.apple.sandbox.pty"));
    assert_eq!(pr.text.matches("/dev/tty[a-z]").count(), 2);
}

#[test]
fn paths_reach_seatbelt_as_parameters_never_inside_the_text() {
    let odd = p("/Users/u/we\"ird) (allow default");
    let pr = profile(&opens(std::slice::from_ref(&odd), &[]));
    assert!(!pr.text.contains("we\"ird"), "{}", pr.text);
    assert!(pr.params.iter().any(|(_, path)| *path == odd));
}

#[path = "profile_folders.rs"]
mod folders;

//! The bwrap command line, tested on every OS.

use super::*;
use std::path::PathBuf;

fn p(s: &str) -> PathBuf {
    PathBuf::from(s)
}

fn line(mounts: &[Mount]) -> Vec<String> {
    let cage = Cage {
        mounts,
        temp: (Path::new("/tmp/regent-sandbox-7/one"), Path::new("/tmp")),
        bridge: Path::new("/opt/regent/regent-sandbox-bridge"),
        socket: Path::new("/h/u/.regent/sandbox/net-1-1.sock"),
        port: 41234,
        closed: &[p("/h/u/.ssh")],
        open: &[p("/h/u/work/proj")],
        door: Some((3000, 9)),
    };
    let args = args(&cage, Path::new("/h/u/work/proj"), "echo hi > out.txt");
    args.iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect()
}

/// Where `pair` starts in `args`, if the two appear side by side.
fn at(args: &[String], pair: &[&str]) -> Option<usize> {
    args.windows(pair.len()).position(|w| w == pair)
}

#[test]
fn every_namespace_is_new_and_the_root_is_read_only() {
    let args = line(&[]);
    for pair in [
        &["--ro-bind", "/", "/"][..],
        &["--dev", "/dev"],
        &["--proc", "/proc"],
        &["--tmpfs", "/tmp"],
        &["--bind", "/tmp/regent-sandbox-7/one", "/tmp"],
        &["--unshare-all"],
        &["--die-with-parent"],
        &["--new-session"],
        &["--as-pid-1"],
    ] {
        assert!(at(&args, pair).is_some(), "{pair:?} missing from {args:?}");
    }
    assert!(!args.iter().any(|a| a == "--share-net"), "{args:?}");
    // The root comes first: every later mount lands on top of it.
    assert_eq!(at(&args, &["--ro-bind", "/", "/"]), Some(0));
}

#[test]
fn the_command_runs_under_the_bridge_in_the_working_folder() {
    let args = line(&[Mount::ReadOnly(p("/h/u/work/proj/.idea"))]);
    let tail = [
        BRIDGE_INSIDE,
        SOCKET_INSIDE,
        "41234",
        "--closed",
        "/h/u/.ssh",
        "--open",
        "/h/u/work/proj",
        "--door",
        "3000",
        "9",
        "--guarded",
        "/h/u/work/proj/.idea",
        "--",
        "/bin/sh",
        "-c",
        "echo hi > out.txt",
    ];
    assert!(args.ends_with(&tail.map(String::from)), "{args:?}");
    assert!(at(&args, &["--chdir", "/h/u/work/proj"]).is_some());
    let bridge = [
        "--ro-bind",
        "/opt/regent/regent-sandbox-bridge",
        BRIDGE_INSIDE,
    ];
    let socket = [
        "--ro-bind",
        "/h/u/.regent/sandbox/net-1-1.sock",
        SOCKET_INSIDE,
    ];
    assert!(at(&args, &bridge).is_some() && at(&args, &socket).is_some());
}

#[test]
fn mounts_go_shallow_to_deep_and_hidden_folders_end_read_only() {
    let args = line(&[
        Mount::ReadOnly(p("/h/u/.regent/ws/s1/.git/config")),
        Mount::Writable(p("/h/u/.regent/ws/s1")),
        Mount::HideFile(p("/h/u/.netrc")),
        Mount::HideDir(p("/h/u/.regent")),
    ]);
    let hide = at(&args, &["--tmpfs", "/h/u/.regent"]).unwrap();
    let file = at(&args, &["--ro-bind", "/dev/null", "/h/u/.netrc"]).unwrap();
    let ws = at(
        &args,
        &["--bind", "/h/u/.regent/ws/s1", "/h/u/.regent/ws/s1"],
    )
    .unwrap();
    let git = "/h/u/.regent/ws/s1/.git/config";
    let config = at(&args, &["--ro-bind-try", git, git]).unwrap();
    let sealed = at(&args, &["--remount-ro", "/h/u/.regent"]).unwrap();
    // The session folder is bound inside the hidden home, then the home's
    // tmpfs is sealed, after everything mounted under it.
    assert!(hide < ws && ws < config && config < sealed, "{args:?}");
    // What hides a path comes last: nothing lies on top of it.
    assert!(config < file, "{args:?}");
    let bridge = at(&args, &["--ro-bind", "/opt/regent/regent-sandbox-bridge"]).unwrap();
    assert!(bridge < sealed, "{args:?}");
}

#[test]
fn a_denied_path_that_is_also_writable_stays_denied() {
    let args = line(&[
        Mount::HideDir(p("/h/u/work/proj")),
        Mount::Writable(p("/h/u/work/proj")),
    ]);
    let bind = at(&args, &["--bind", "/h/u/work/proj", "/h/u/work/proj"]).unwrap();
    let hide = at(&args, &["--tmpfs", "/h/u/work/proj"]).unwrap();
    assert!(bind < hide, "the later mount wins: {args:?}");
}

/// Blind audit 2026-12-28, critical.
#[test]
fn the_way_to_the_proxy_is_a_sealed_mount_of_its_own() {
    let args = line(&[Mount::Writable(p("/tmp/work"))]);
    let own = at(&args, &["--tmpfs", INSIDE]).unwrap();
    let bridge = args.iter().position(|a| a == BRIDGE_INSIDE).unwrap();
    let sealed = at(&args, &["--remount-ro", INSIDE]).unwrap();
    assert!(own < bridge && bridge < sealed, "{args:?}");
    let work = at(&args, &["--bind", "/tmp/work", "/tmp/work"]).unwrap();
    assert!(work < own, "nothing is mounted over it later");
}

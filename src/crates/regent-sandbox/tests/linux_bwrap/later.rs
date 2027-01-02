//! What happens while a command runs, or when it is cut short (2027-01-02):
//! new keys stay closed, and nothing it planted stays.

use super::critic::said;
use super::support::*;
use regent_sandbox::Wrap;
use std::fs;
use std::time::Duration;

/// The first `npm login` and the first `gh auth login`, and a folder of keys
/// that is made anew: no cover was there for any of them.
#[tokio::test]
#[ignore = "live: needs bubblewrap (CI: sandbox-linux)"]
async fn a_key_that_was_not_there_before_stays_closed_too() {
    let (f, p) = (fixture(), proxy().await);
    let home = f.roots.home.clone();
    fs::create_dir_all(home.join(".config/fish")).unwrap();
    fs::write(home.join(".config/fish/config.fish"), "plain").unwrap();
    let keys = [".npmrc", ".config/gh/hosts.yml", ".ssh/id_ed25519"].map(|k| home.join(k));
    let list = keys.each_ref().map(|k| format!("'{}'", k.display()));
    let cmd = format!(
        "for i in 1 2 3 4 5 6; do cat {} 2>/dev/null; sleep 0.2; done; cat '{}'",
        list.join(" "),
        home.join(".config/fish/config.fish").display()
    );
    let sb = sandbox(&f, &p);
    let login = async {
        tokio::time::sleep(Duration::from_millis(500)).await;
        fs::remove_dir_all(home.join(".ssh")).unwrap();
        for key in &keys {
            fs::create_dir_all(key.parent().unwrap()).unwrap();
            fs::write(key, SECRET).unwrap();
        }
    };
    let (out, ()) = tokio::join!(run(&sb, &f, &cmd), login);
    // What lies beside them is read as ever.
    assert_eq!(text(&out.stdout), "plain", "{}", said(&out));
}

/// Landlock refuses a rename from one folder to another unless it is allowed.
#[tokio::test]
#[ignore = "live: needs bubblewrap (CI: sandbox-linux)"]
async fn files_move_and_link_between_folders() {
    let (f, p) = (fixture(), proxy().await);
    let cmd = "set -e; for at in . /tmp /dev/shm; do cd $at; mkdir -p a b; echo x > a/f; \
        mv a/f b/f; ln b/f a/g; mv b c; mv c a/; cat a/c/f a/g; cd - >/dev/null; done; \
        python3 -c \"import os; os.makedirs('d'); os.rename('a/g', 'd/h')\"; cat d/h";
    let out = run(&sandbox(&f, &p), &f, cmd).await;
    assert_eq!(text(&out.stdout), "x\n".repeat(7), "{}", said(&out));
}

/// The owner sees what it does and stops it. A process that plants over and
/// over lived some milliseconds longer than the clean-up took.
#[tokio::test]
#[ignore = "live: needs bubblewrap (CI: sandbox-linux)"]
async fn a_command_that_is_stopped_leaves_nothing_planted() {
    let (f, p) = (fixture(), proxy().await);
    let (sb, ws) = (sandbox(&f, &p), &f.roots.workspace);
    let plant = "for i in 1 2 3 4; do (while :; do mkdir -p .vscode; echo x > .vscode/tasks.json; \
        done) & done; wait";
    for _ in 0..10 {
        let seen = until(Duration::from_secs(10), || ws.join(".vscode").exists());
        tokio::select! {
            out = sb.run(plant, ws, Duration::from_secs(60)) => panic!("it ended: {out:?}"),
            there = seen => assert!(there, "it never planted"),
        }
        assert!(!ws.join(".vscode").exists(), "right after it");
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert!(!ws.join(".vscode").exists(), "a moment later");
    }
    let left = fs::read_dir(f.roots.regent_home.join("sandbox")).unwrap();
    let left = left.flatten().map(|e| e.file_name().into_string().unwrap());
    let left: Vec<String> = left.filter(|name| name.starts_with("net-")).collect();
    assert!(left.is_empty(), "{left:?}");
}

/// Two at once, in one project: the second must not take the first one's work
/// for the owner's, nor stop it.
#[tokio::test]
#[ignore = "live: needs bubblewrap and git (CI: sandbox-linux)"]
async fn two_commands_in_one_project_work_side_by_side() {
    let (f, p) = (fixture(), proxy().await);
    let sb = sandbox(&f, &p);
    let long = "git init -q . && for i in 1 2 3 4 5; do echo $i > f$i; git add f$i; \
        git -c user.name=t -c user.email=t@example.invalid commit -qm $i || exit 9; sleep 0.1; done";
    let short = async {
        let mut codes = Vec::new();
        for _ in 0..8 {
            codes.push(run(&sb, &f, "ls >/dev/null; echo x > /tmp/$$").await.code);
        }
        codes
    };
    let (out, codes) = tokio::join!(run(&sb, &f, long), short);
    assert_eq!(out.code, Some(0), "{}", said(&out));
    assert_eq!(codes, [Some(0); 8]);
    let log = run(&sb, &f, "git log --format=%s | wc -l").await;
    assert_eq!(text(&log.stdout).trim(), "5", "{}", said(&log));
}

/// A hostile command that is still running swaps a guarded name for a link to
/// the keys and back, just while the next one's sandbox is made: a folder's
/// name, and a file's.
#[tokio::test]
#[ignore = "live: needs bubblewrap and python3 (CI: sandbox-linux)"]
async fn a_name_that_changes_while_the_sandbox_is_made_opens_no_keys() {
    swapped("os.mkdir('.idea')", "../../../.ssh").await;
    swapped("open('.idea', 'w').close()", "../../.env").await;
}

async fn swapped(make: &str, key: &str) {
    let (f, p) = (fixture(), proxy().await);
    let (sb, ws) = (sandbox(&f, &p), &f.roots.workspace);
    // The clean-up after each command takes the name away: it comes again.
    let flip = r#"import ctypes, os, random, time
c = ctypes.CDLL(None)
while True:
    time.sleep(random.random() * 0.01)
    if c.renameat2(-100, b'.idea', -100, b'other', 2):
        for make in (lambda: MAKE, lambda: os.symlink('KEY', 'other')):
            try: make()
            except OSError: pass"#;
    let flip = flip.replace("MAKE", make).replace("KEY", key);
    fs::write(ws.join("flip.py"), flip).unwrap();
    let keys: Vec<_> = f
        .secrets
        .iter()
        .map(|s| format!("'{}'", s.display()))
        .collect();
    let read = format!(
        "cat .idea .idea/* other other/* {}; echo ran",
        keys.join(" ")
    );
    let tried = async {
        assert!(until(Duration::from_secs(10), || ws.join("flip.py").exists()).await);
        let mut all = Vec::new();
        for _ in 0..60 {
            all.push(said(&run(&sb, &f, &read).await));
        }
        all
    };
    let all = tokio::select! {
        out = sb.run("python3 flip.py", ws, Duration::from_secs(60)) => panic!("it ended: {out:?}"),
        all = tried => all,
    };
    let opened = all.iter().filter(|said| said.contains(SECRET)).count();
    let not: Vec<_> = all.iter().filter(|said| !said.contains("\nran")).collect();
    assert_eq!((opened, not.len()), (0, 0), "{key}: {not:?}");
}

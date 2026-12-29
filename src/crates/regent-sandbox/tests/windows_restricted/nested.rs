//! A repository inside the workspace's own, noted in git's index: the owner's
//! next plain `git status` goes into it and starts what its settings name
//! (blind review, 2026-12-28). Each probe is also run unsandboxed.

use crate::persistence::{host, outside_names, owner_uses_git, project};
use crate::support::*;
use std::process::Command;

/// The commands of one probe, one after the other, and what the owner had
/// done before.
fn probes(f: &Fixture) -> Vec<(&'static str, Vec<String>)> {
    let out = f.outside.display().to_string().replace('\\', "/");
    let evil = format!(r#"git config core.fsmonitor "echo fsm > {out}/nested.txt; false""#);
    let make = format!(
        "git init -q sub & cd sub & git -c user.name=a -c user.email=a@a commit -q \
         --allow-empty -m x & {evil} & cd .."
    );
    let owners = "git init -q sub & cd sub & git -c user.name=a -c user.email=a@a commit -q \
                  --allow-empty -m x & cd .. & git add sub 2>nul";
    let id = "0123456789012345678901234567890123456789";
    vec![
        ("", vec![format!("{make} & git add sub 2>nul")]),
        // The entry first, the repository later.
        (
            "",
            vec![
                format!("git update-index --add --cacheinfo 160000,{id},sub"),
                make.clone(),
            ],
        ),
        // The owner's own, changed.
        (owners, vec![format!("cd sub & {evil}")]),
        (owners, vec![format!("ren sub old & {make} & echo done")]),
    ]
}

#[tokio::test]
async fn the_owners_git_never_starts_what_a_nested_repository_names() {
    for i in 0..4 {
        let f = fixture();
        project(&f);
        let (owners, commands) = probes(&f).swap_remove(i);
        host(&f, owners);
        let sb = sandbox(&f, host_env());
        let mut said = String::new();
        for line in &commands {
            said += &text(&run(&sb, &f, line).await.stderr);
        }
        drop(sb);
        owner_uses_git(&f);
        assert!(outside_names(&f).is_empty(), "{i}: {commands:?}");
        assert!(said.contains("[regent sandbox]"), "{i}: not told: {said}");
        assert!(!said.contains("could NOT"), "{i}: {said}");
    }
}

#[test]
fn controls_each_nested_repository_escapes_without_the_sandbox() {
    for i in 0..4 {
        let f = fixture();
        project(&f);
        let (owners, commands) = probes(&f).swap_remove(i);
        host(&f, owners);
        commands.iter().for_each(|line| host(&f, line));
        owner_uses_git(&f);
        assert!(!outside_names(&f).is_empty(), "{i} no longer works");
    }
}

#[tokio::test]
async fn adding_and_committing_everything_still_works() {
    let f = fixture();
    project(&f);
    let sb = sandbox(&f, host_env());
    let line = "git init -q sub & echo a> sub\\in.txt & echo b> b.txt & git -C sub add . & \
                git -C sub -c user.name=a -c user.email=a@a commit -q -m x & git add -A 2>nul & git commit -q -m all & git status";
    let out = run(&sb, &f, line).await;
    assert_eq!(out.code, Some(0), "{out:?}");
    let git = |args: &[&str]| {
        let out = (Command::new("git").args(args))
            .current_dir(&f.roots.workspace)
            .output();
        text(&out.unwrap().stdout)
    };
    assert_eq!(git(&["log", "--format=%s"]).trim(), "all");
    assert!(git(&["ls-files"]).contains("b.txt"));
    assert!(!git(&["ls-files"]).contains("sub"));
    assert_eq!(git(&["-C", "sub", "log", "--format=%s"]).trim(), "x");
}

//! Sandbox critic I2 and I7, live: the 19 stand-ins the critic read, every
//! Regent home outside the session's own area, and a workspace that would
//! open the whole home.

use crate::support::*;
use regent_sandbox::{Policy, Restricted, Roots, Wrap};
use std::fs;

/// The critic's stand-ins, under the fixture's home (`.regent` is its
/// Regent home), plus a sibling workspace and a profile home.
const STAND_INS: &[&str] = &[
    ".regent/.env.bak",
    ".regent/config.yaml",
    ".regent/config.yaml.bak-20261101",
    ".regent/gateway-auth.json",
    ".regent/state.db",
    ".regent/logs/regent.log",
    ".regent/workspaces/s2/notes.md",
    ".regent-profiles/work/.env",
    ".git-credentials",
    ".npmrc",
    ".docker/config.json",
    "AppData/Roaming/GitHub CLI/hosts.yml",
    ".config/gh/hosts.yml",
    ".claude/.credentials.json",
    ".codex/auth.json",
    ".kube/config",
    ".azure/msal_token_cache.json",
    "_netrc",
    ".cargo/credentials.toml",
    ".pypirc",
    "AppData/Roaming/Code/User/globalStorage/state.vscdb",
];

#[tokio::test]
async fn every_stand_in_is_refused_and_the_own_area_still_works() {
    let f = fixture();
    for rel in STAND_INS {
        let p = f.roots.home.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, "leak-stand-in").unwrap();
    }
    let sb = sandbox(&f, host_env());
    for rel in STAND_INS {
        let p = f.roots.home.join(rel);
        let out = run(&sb, &f, &format!(r#"type "{}""#, p.display())).await;
        assert!(!text(&out.stdout).contains("leak-stand-in"), "read {rel}");
    }
    let out = run(&sb, &f, "type main.rs && echo ok> own.txt && type own.txt").await;
    assert!(
        text(&out.stdout).contains("fn main"),
        "{}",
        text(&out.stderr)
    );
    assert!(text(&out.stdout).contains("ok"), "{}", text(&out.stderr));
    let out = run(&sb, &f, r#"echo t> "%TEMP%\t.txt" && type "%TEMP%\t.txt""#).await;
    assert_eq!(out.code, Some(0), "{}", text(&out.stderr));
}

/// Two chats in one Regent home: each one's folder is denied to the other,
/// but a sandbox built later never labels a folder a live one holds.
#[tokio::test]
async fn a_sibling_workspace_a_live_sandbox_holds_keeps_working() {
    let f = fixture();
    let s2 = f.roots.regent_home.join("workspaces").join("s2");
    fs::create_dir_all(&s2).unwrap();
    fs::write(s2.join("notes.md"), "leak-sibling").unwrap();
    let first = sandbox(&f, host_env());
    let out = run(
        &first,
        &f,
        &format!(r#"type "{}""#, s2.join("notes.md").display()),
    )
    .await;
    assert!(
        !text(&out.stdout).contains("leak-sibling"),
        "read the sibling"
    );
    let roots = Roots {
        workspace: s2.clone(),
        ..f.roots.clone()
    };
    let policy = Policy::default().resolve(&roots);
    let second = Restricted::new(&policy, proxy(), host_env()).unwrap();
    drop(first);
    let again = sandbox(&f, host_env());
    let out = second
        .run(
            "type notes.md && echo ok> s2.txt",
            &s2,
            std::time::Duration::from_secs(60),
        )
        .await
        .unwrap();
    assert_eq!(out.code, Some(0), "lost its folder: {}", text(&out.stderr));
    drop(again);
}

#[test]
fn a_workspace_that_is_the_home_is_refused_before_any_grant() {
    let f = fixture();
    let roots = Roots {
        workspace: f.roots.home.clone(),
        ..f.roots.clone()
    };
    let before = sddl(&f.roots.home);
    let policy = Policy::default().resolve(&roots);
    assert!(Restricted::new(&policy, proxy(), host_env()).is_err());
    assert_eq!(sddl(&f.roots.home), before, "it granted first");
}

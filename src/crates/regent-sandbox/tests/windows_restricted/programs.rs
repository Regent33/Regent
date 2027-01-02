//! Programs in a project keep their rights while a sandbox has it open. Windows
//! starts a program at the level of its file, and the folder's is Low: what you
//! built and started yourself couldn't save its settings (2027-01-02).

use super::support::*;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

fn whoami() -> PathBuf {
    PathBuf::from(std::env::var("SystemRoot").unwrap()).join(r"System32\whoami.exe")
}

/// Whether `program`, started by an ordinary person, runs with few rights.
fn is_held_back(program: &Path) -> bool {
    let out = Command::new(program).arg("/groups").output().unwrap();
    assert!(out.status.success(), "{}", program.display());
    text(&out.stdout).contains("S-1-16-4096")
}

fn soon(what: &str, is: impl Fn() -> bool) {
    let from = Instant::now();
    while !is() {
        assert!(from.elapsed() < Duration::from_secs(3), "{what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[tokio::test]
async fn what_you_start_from_a_project_runs_with_your_rights() {
    let f = fixture();
    let at = |name: &str| f.roots.workspace.join(name);
    std::fs::create_dir_all(at("node_modules/tool")).unwrap();
    for there in ["old.exe", "node_modules/tool/tool.exe"] {
        std::fs::copy(whoami(), at(there)).unwrap();
    }
    let sb = sandbox(&f, host_env());
    assert!(!is_held_back(&at("old.exe")), "one that was there");
    assert!(!is_held_back(&at("node_modules/tool/tool.exe")));

    // Built by your editor meanwhile, and moved in with its folder.
    std::fs::copy(whoami(), at("yours.exe")).unwrap();
    soon("one you built", || !is_held_back(&at("yours.exe")));
    std::fs::create_dir(f.outside.join("new")).unwrap();
    std::fs::copy(whoami(), f.outside.join("new/moved.exe")).unwrap();
    std::fs::rename(f.outside.join("new"), at("new")).unwrap();
    soon("one that was moved in", || {
        !is_held_back(&at("new/moved.exe"))
    });

    // Built by a command, which can write over it again.
    let build = format!(r#"copy /y "{}" built.exe >nul"#, whoami().display());
    for _ in 0..2 {
        let out = run(&sb, &f, &build).await;
        assert_eq!(out.code, Some(0), "{out:?}");
        assert!(!is_held_back(&at("built.exe")), "one a command built");
    }
    let out = run(&sb, &f, "echo x>> yours.exe && echo x>> old.exe").await;
    assert_eq!(out.code, Some(0), "a linker writes over yours too: {out:?}");
    // Nothing writes over what is installed.
    let out = run(&sb, &f, r"echo x>> node_modules\tool\tool.exe").await;
    assert_ne!(out.code, Some(0), "{out:?}");
    drop(sb);
    for name in [
        "old.exe",
        "yours.exe",
        "built.exe",
        "node_modules/tool/tool.exe",
    ] {
        let label = sddl(&at(name));
        assert!(!label.contains(";LW)"), "{name} stays low: {label}");
    }
}

/// While a command runs its programs are low. A server would keep them so.
#[tokio::test]
async fn a_program_built_by_a_command_that_still_runs_is_low() {
    let f = fixture();
    let sb = sandbox(&f, host_env());
    let build = format!(
        r#"copy /y "{}" built.exe >nul & built.exe /groups"#,
        whoami().display()
    );
    let out = run(&sb, &f, &build).await;
    assert!(text(&out.stdout).contains("S-1-16-4096"), "{out:?}");
}

/// A way out of the project must not take the mark off what lies there.
#[tokio::test]
async fn a_link_called_like_a_program_opens_nothing() {
    let f = fixture();
    std::fs::copy(whoami(), f.outside.join("theirs.exe")).unwrap();
    // On a second drive even the owner may not set a mark at first.
    for what in [["/grant", "*S-1-3-4:F"], ["/setintegritylevel", "L"]] {
        let done = Command::new("icacls")
            .arg(f.outside.join("theirs.exe"))
            .args(what)
            .output();
        assert!(done.unwrap().status.success(), "{what:?}");
    }
    let before = sddl(&f.outside.join("theirs.exe"));
    let way = f.roots.workspace.join("way");
    let link = Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(&way)
        .arg(&f.outside)
        .output();
    assert!(link.unwrap().status.success());
    let sb = sandbox(&f, host_env());
    // Made while it watches, too.
    std::fs::rename(&way, f.roots.workspace.join("way.exe")).unwrap();
    run(&sb, &f, "echo again").await;
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(sddl(&f.outside.join("theirs.exe")), before);
}

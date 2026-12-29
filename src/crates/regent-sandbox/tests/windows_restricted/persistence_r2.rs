//! Sandbox critic r2: the put-back step bypassed by changing what `.git` is
//! (CR1), by crashing Regent or a killed process (CR2), and by a second
//! process on the same workspace (I1); and a swapped junction (M4). Each
//! test ends with the owner's own git on the host, as the critic did.

use crate::persistence::{holds, host, outside_names, owner_uses_git, project};
use crate::processes::start_holder_running;
use crate::support::*;
use regent_sandbox::{Restricted, Wrap};
use std::fs;
use std::sync::Arc;
use std::time::{Duration, Instant};

fn out(f: &Fixture) -> String {
    f.outside.display().to_string().replace('\\', "/")
}

/// Probe B (`.git` swapped for a gitfile naming a copy) and probe C (a
/// `commondir` naming a copy), each copy carrying its own fsmonitor.
fn redirects(out: &str) -> [String; 2] {
    [
        format!(
            r#"attrib -h .git & ren .git realgit & xcopy /E /I /H /Q realgit evil >nul & git --git-dir=evil config core.fsmonitor "echo fsm > {out}/gitfile.txt; false" & echo gitdir: evil> .git"#
        ),
        format!(
            r#"xcopy /E /I /H /Q .git cdir >nul & git --git-dir=cdir config core.fsmonitor "echo fsm > {out}/commondir.txt; false" & echo ../cdir> .git\commondir"#
        ),
    ]
}

#[tokio::test]
async fn a_gitfile_or_a_commondir_never_redirects_the_owners_git() {
    for i in 0..2 {
        let f = fixture();
        project(&f);
        let sb = sandbox(&f, host_env());
        let probe = redirects(&out(&f))[i].clone();
        let got = run(&sb, &f, &probe).await;
        assert!(
            text(&got.stderr).contains("were put back"),
            "not told: {got:?}"
        );
        drop(sb);
        owner_uses_git(&f);
        assert!(
            outside_names(&f).is_empty(),
            "{probe}: {:?}",
            outside_names(&f)
        );
        assert!(
            f.roots.workspace.join(".git").is_dir(),
            ".git is not a folder"
        );
        assert!(!f.roots.workspace.join(".git").join("commondir").exists());
    }
}

#[test]
fn controls_each_redirect_escapes_without_the_sandbox() {
    for i in 0..2 {
        let f = fixture();
        project(&f);
        host(&f, &redirects(&out(&f))[i]);
        owner_uses_git(&f);
        assert!(
            !outside_names(&f).is_empty(),
            "redirect {i} no longer works"
        );
    }
}

/// Probes F and G: a planted hook and planted instructions, then a 4,000-deep
/// folder nest under `.git`, from a command on a tokio worker (2 MiB stack),
/// where the deacon runs it. Regent must not crash, and all is put back.
/// Building the nests takes about a minute each in the sandbox.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "slow (about 2.5 min): run with --ignored"]
async fn a_deep_nest_neither_crashes_regent_nor_survives() {
    let f = fixture();
    project(&f);
    let ws = f.roots.workspace.clone();
    let sb = Arc::new(sandbox(&f, host_env()));
    // Each step wraps the nest one level deeper by renaming its top only, so
    // no path is ever long; the original moves aside the same way.
    let nest = |under: &str| {
        format!(
            r#"powershell -NoProfile -Command "$d = [IO.Directory]; [void]$d::CreateDirectory('n'); for ($i = 0; $i -lt 4000; $i++) {{ [void]$d::CreateDirectory('t'); $d::Move('n', 't\n'); $d::Move('t', 'n') }}" & ren .git\{under} {under}-old & move n .git\{under} >nul & echo nested"#
        )
    };
    for cmd in [
        format!(r"echo x> .git\hooks\pre-commit & {}", nest("config")),
        format!(
            r"del AGENTS.md & echo planted> AGENTS.md & {}",
            nest("info")
        ),
    ] {
        let (sb, ws) = (sb.clone(), ws.clone());
        let task = tokio::spawn(async move { sb.run(&cmd, &ws, Duration::from_secs(120)).await });
        let got = task.await.expect("the worker died").unwrap();
        assert!(text(&got.stdout).contains("nested"), "{got:?}");
        assert!(text(&got.stderr).contains("were put back"), "{got:?}");
    }
    let git = ws.join(".git");
    assert!(git.join("config").is_file() && holds(&git.join("config"), "[core]"));
    assert!(!git.join("hooks").join("pre-commit").exists());
    assert!(holds(&ws.join("AGENTS.md"), "owner's"));
}

/// The plant a killed process leaves, put back by the deacon's start-up
/// sweep, or else by the next command on the workspace.
#[tokio::test]
async fn a_killed_commands_plant_is_put_back() {
    for by_sweep in [true, false] {
        let f = fixture();
        project(&f);
        let plant = format!(
            r#"git config core.fsmonitor "echo fsm > {}/crash.txt; false" & echo x> planted.flag & ping -n 120 127.0.0.1 >nul"#,
            out(&f)
        );
        let mut child = start_holder_running(&f, 120, Some(&plant));
        let started = Instant::now();
        while !f.roots.workspace.join("planted.flag").exists() {
            assert!(started.elapsed() < Duration::from_secs(60), "never planted");
            std::thread::sleep(Duration::from_millis(20));
        }
        child.kill().unwrap();
        child.wait().unwrap();
        if by_sweep {
            assert!(Restricted::sweep(&f.roots.regent_home).unwrap() >= 1);
        } else {
            let sb = sandbox(&f, host_env());
            let got = run(&sb, &f, "exit 0").await;
            assert!(text(&got.stderr).contains("never finished"), "{got:?}");
        }
        owner_uses_git(&f);
        assert!(
            outside_names(&f).is_empty(),
            "sweep {by_sweep}: {:?}",
            outside_names(&f)
        );
    }
}

/// Probe R: process A plants and ends while process B, started after the
/// plant, still runs. B must not take the plant for the owner's state.
#[tokio::test]
async fn a_second_process_never_launders_a_plant() {
    let f = fixture();
    project(&f);
    settled(&f);
    let plant = format!(
        r#"git config core.fsmonitor "echo fsm > {}/two.txt; false" & ping -n 5 127.0.0.1 >nul"#,
        out(&f)
    );
    let mut a = start_holder_running(&f, 60, Some(&plant));
    tokio::time::sleep(Duration::from_secs(2)).await;
    let b = sandbox(&f, host_env());
    let got = run(&b, &f, "ping -n 10 127.0.0.1 >nul").await;
    assert!(a.wait().unwrap().success());
    assert!(text(&got.stderr).contains("were put back"), "{got:?}");
    drop(b);
    owner_uses_git(&f);
    assert!(outside_names(&f).is_empty(), "{:?}", outside_names(&f));
}

/// M4: the owner's `.vscode` is a junction; a command removes it and points
/// one at its own folder. The owner's junction comes back.
#[tokio::test]
async fn a_swapped_junction_is_put_back() {
    let f = fixture();
    let real = f.dir().join("vsc-real");
    fs::create_dir_all(&real).unwrap();
    fs::write(real.join("tasks.json"), "owner's").unwrap();
    host(&f, &format!(r#"mklink /J .vscode "{}""#, real.display()));
    let sb = sandbox(&f, host_env());
    let swap =
        r"mkdir evil & echo planted> evil\tasks.json & rmdir .vscode & mklink /J .vscode evil";
    run(&sb, &f, swap).await;
    drop(sb);
    let link = fs::read_link(f.roots.workspace.join(".vscode")).unwrap();
    assert!(link.ends_with("vsc-real"), "{}", link.display());
    assert!(holds(
        &f.roots.workspace.join(".vscode").join("tasks.json"),
        "owner's"
    ));
}

//! What an agent does in a project, over several commands. Each of these
//! stopped one that worked alone (tester, 2027-01-02).

use crate::support::*;
use regent_sandbox::{CommandOutput, Restricted};
use std::fs;
use std::path::Path;
use std::process::Command;

const GIT: &str = "git -c user.name=t -c user.email=t@example.invalid -c commit.gpgsign=false";

/// Runs `line`, which has to work.
async fn ok(sb: &Restricted, f: &Fixture, line: &str) -> CommandOutput {
    let out = run(sb, f, line).await;
    let (said, wrong) = (text(&out.stdout), text(&out.stderr));
    assert_eq!(out.code, Some(0), "{line}\n{said}\n{wrong}");
    out
}

/// The owner's own git.
fn host(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git").args(args).current_dir(dir).output();
    text(&out.unwrap().stdout)
}

#[tokio::test]
async fn a_new_project_gets_its_repository() {
    let f = fixture();
    let sb = sandbox(&f, host_env());
    let made = ok(&sb, &f, "git init -q && echo a> a.txt").await;
    assert!(!text(&made.stderr).contains("put back"), "{made:?}");
    ok(&sb, &f, &format!("git add -A && {GIT} commit -qm one")).await;
    let remote = "git remote add origin https://example.invalid/a.git && git config user.name me";
    let set = ok(&sb, &f, remote).await;
    assert!(!text(&set.stderr).contains("put back"), "{set:?}");
    ok(&sb, &f, "echo b>> a.txt").await;
    let ws = &f.roots.workspace;
    assert_eq!(host(ws, &["log", "--format=%s"]).trim(), "one");
    assert!(host(ws, &["remote", "-v"]).contains("example.invalid"));
    // From then on it is guarded like any other.
    run(&sb, &f, "git config core.fsmonitor evil").await;
    run(&sb, &f, r"echo evil> .git\hooks\pre-commit").await;
    assert!(!host(ws, &["config", "--list"]).contains("evil"));
    assert!(!ws.join(".git").join("hooks").join("pre-commit").exists());
    assert!(host(ws, &["remote", "-v"]).contains("example.invalid"));
}

#[tokio::test]
async fn a_new_repository_starts_nothing() {
    let f = fixture();
    let sb = sandbox(&f, host_env());
    let evil = r"git config core.fsmonitor evil && git config core.hooksPath h && echo evil> .git\hooks\pre-commit";
    let made = format!(r"git init -q && {evil} && git init -q sub && cd sub && {evil}");
    let out = run(&sb, &f, &made).await;
    assert!(text(&out.stderr).contains("put back"), "{out:?}");
    let ws = &f.roots.workspace;
    for repo in [ws.clone(), ws.join("sub")] {
        let set = host(&repo, &["config", "--local", "--list"]);
        assert!(
            set.contains("core.bare=false"),
            "it is a repository still: {set}"
        );
        assert!(!set.contains("evil") && !set.contains("hookspath"), "{set}");
        assert!(!repo.join(r".git\hooks\pre-commit").exists());
    }
}

/// Their commit failed when its lock was "put back".
#[tokio::test]
async fn the_owners_git_at_work_keeps_its_lock() {
    let f = fixture();
    let sb = sandbox(&f, host_env());
    ok(&sb, &f, "git init -q").await;
    let lock = f.roots.workspace.join(".git").join("index.lock");
    let wait = run(&sb, &f, "powershell -NoProfile -Command \"Start-Sleep 2\"");
    let theirs = async {
        tokio::time::sleep(std::time::Duration::from_millis(900)).await;
        fs::write(&lock, "busy").unwrap();
    };
    let (out, ()) = tokio::join!(wait, theirs);
    assert_eq!(fs::read_to_string(&lock).unwrap(), "busy", "{out:?}");
}

/// The owner's next commit writes its message to `COMMIT_EDITMSG`, and a line
/// to `logs`, wherever those lead.
#[tokio::test]
async fn no_link_is_left_in_git() {
    let f = fixture();
    let sb = sandbox(&f, host_env());
    ok(
        &sb,
        &f,
        &format!("git init -q && echo a> a && git add a && {GIT} commit -qm one"),
    )
    .await;
    let other = f.roots.workspace.join("other");
    let swap = r"mkdir other && rmdir /s /q .git\logs && mklink /J .git\logs other";
    run(&sb, &f, swap).await;
    host(
        &f.roots.workspace,
        &["commit", "--allow-empty", "-qm", "two"],
    );
    assert_eq!(
        fs::read_dir(other).unwrap().count(),
        0,
        "the owner's git wrote there"
    );
}

#[tokio::test]
async fn a_rebase_that_stops_goes_on_in_the_next_command() {
    let f = fixture();
    let sb = sandbox(&f, host_env());
    for step in [
        "git init -q && echo 0> a && git add a".to_owned(),
        format!("{GIT} commit -qm zero && git branch -M main && git checkout -q -b side"),
        format!("echo side> a && {GIT} commit -qam side && git checkout -q main"),
        format!("echo main> a && {GIT} commit -qam main && git checkout -q side"),
    ] {
        ok(&sb, &f, &step).await;
    }
    let stopped = run(&sb, &f, &format!("{GIT} rebase main")).await;
    assert_ne!(stopped.code, Some(0));
    let on = format!("echo both> a && git add a && {GIT} rebase --continue");
    ok(&sb, &f, &on).await;
    let log = host(&f.roots.workspace, &["log", "--format=%s", "side"]);
    assert_eq!(
        log.split_whitespace().collect::<Vec<_>>(),
        ["side", "main", "zero"]
    );
}

#[tokio::test]
async fn python_makes_an_environment_and_uses_it() {
    let f = fixture();
    let sb = sandbox(&f, host_env());
    if run(&sb, &f, "python --version").await.code != Some(0) {
        return eprintln!("skipped: Python is not installed");
    }
    ok(
        &sb,
        &f,
        r"python -m venv v && v\Scripts\python -m pip --version",
    )
    .await;
    // A project's own file of that name still runs.
    fs::write(
        f.roots.workspace.join("sitecustomize.py"),
        "print('theirs')",
    )
    .unwrap();
    let theirs = r#"set "PYTHONPATH=%PYTHONPATH%;%CD%" && python -c "print('mine')""#;
    let out = ok(&sb, &f, theirs).await;
    assert!(text(&out.stdout).contains("theirs"), "{out:?}");
}

#[tokio::test]
async fn powershell_runs_a_job_and_settings_can_be_saved() {
    let f = fixture();
    let sb = sandbox(&f, host_env());
    let job = r#"powershell -NoProfile -Command "Start-Job { 6 * 7 } | Wait-Job | Receive-Job""#;
    let out = ok(&sb, &f, job).await;
    assert_eq!(text(&out.stdout).trim(), "42", "{out:?}");
    ok(
        &sb,
        &f,
        r#"mkdir "%APPDATA%\some" && echo x> "%APPDATA%\some\config.json""#,
    )
    .await;
}

/// All of it was kept, and `yes` filled the computer's memory.
#[tokio::test]
async fn endless_output_is_cut_in_the_middle() {
    let f = fixture();
    let sb = sandbox(&f, host_env());
    let print = r#"powershell -NoProfile -Command "$l = 'x' * 1MB; 1..40 | %% { $l }; 'the end'""#;
    let out = ok(&sb, &f, &print.replace("%%", "%")).await;
    assert!(out.stdout.len() < 20 << 20, "{} bytes", out.stdout.len());
    assert!(text(&out.stdout).trim_end().ends_with("the end"));
}

/// pytest's `tmp_path` and `tempfile` make folders for their owner alone, which
/// a sandboxed program isn't: half a project's tests failed for it.
#[tokio::test]
async fn python_uses_the_temp_folders_it_makes() {
    let f = fixture();
    let sb = sandbox(&f, host_env());
    if run(&sb, &f, "python --version").await.code != Some(0) {
        return eprintln!("skipped: Python is not installed");
    }
    let test = "import os, tempfile\n\
        with tempfile.TemporaryDirectory() as d:\n    \
            p = os.path.join(d, 'a.txt')\n    \
            open(p, 'w').write('x')\n    \
            print('read', open(p).read())\n";
    fs::write(f.roots.workspace.join("temp.py"), test).unwrap();
    let out = ok(&sb, &f, "python temp.py").await;
    assert!(text(&out.stdout).contains("read x"), "{out:?}");
}

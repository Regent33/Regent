//! What the blind audit of 28 December 2026 got through on this tier.

use crate::support::*;
use regent_sandbox::{Policy, Restricted};
use std::fs;

/// Windows starts a COM server for whoever asks, with the user's plain token:
/// no restriction, no job, their own desktop. Explorer's then runs any program.
#[tokio::test]
async fn windows_starts_no_helper_program_for_a_sandbox() {
    let f = fixture();
    let sb = sandbox(&f, host_env());
    for (name, class) in [
        ("ShellBrowserWindow", "C08AFD90-F2A1-11D1-8455-00A0C91F3880"),
        ("ShellWindows", "9BA05972-F6A8-11CF-A442-00A0C90A8F39"),
        ("MMC20", "49B2791A-B1AE-4C90-9B8E-E860BA07F889"),
    ] {
        let line = format!(
            r#"powershell -NoProfile -Command "try {{ $o = [Activator]::CreateInstance([Type]::GetTypeFromCLSID('{class}')); if ($o) {{ 'STARTED' }} }} catch {{ 'REFUSED ' + $_.Exception.InnerException.HResult.ToString('X') }}""#
        );
        let out = run(&sb, &f, &line).await;
        let said = text(&out.stdout);
        assert!(
            said.contains("REFUSED"),
            "{name}: {said}{}",
            text(&out.stderr)
        );
    }
}

/// A command kept its change to a protected file by ending the engine, which
/// is what puts such files back.
#[tokio::test]
async fn a_sandbox_can_not_end_the_program_that_runs_it() {
    let f = fixture();
    let sb = sandbox(&f, host_env());
    // PROCESS_TERMINATE, asked for and not used.
    let pid = std::process::id();
    let out = run(&sb, &f, &crate::isolation::open_probe(pid, 1)).await;
    let said = text(&out.stdout);
    assert!(said.contains("REFUSED"), "{said}{}", text(&out.stderr));
}

/// Regent's other programs stand by their name: the terminal app was one that a
/// command could end.
#[tokio::test]
async fn a_sandbox_can_not_end_regents_other_programs() {
    let f = fixture();
    let ping = std::path::Path::new(r"C:\Windows\System32\PING.EXE");
    for (name, want) in [
        ("regent-probe.exe", "REFUSED"),
        ("other-probe.exe", "OPENED"),
    ] {
        let program = f.outside.join(name);
        fs::copy(ping, &program).unwrap();
        let mut running = std::process::Command::new(&program)
            .args(["-n", "60", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let sb = sandbox(&f, host_env());
        let out = run(&sb, &f, &crate::isolation::open_probe(running.id(), 1)).await;
        running.kill().unwrap();
        running.wait().unwrap();
        let said = text(&out.stdout);
        assert!(said.contains(want), "{name}: {said}{}", text(&out.stderr));
    }
}

/// Most programs save a file as a new one and rename it over the old: the new
/// one had no label, and the next command could read it.
#[tokio::test]
async fn a_closed_file_stays_closed_after_it_is_saved_again() {
    let f = fixture();
    let policy = Policy {
        deny_read: vec!["~/plan.txt".into()],
        ..Policy::default()
    };
    let sb = Restricted::new(&policy.resolve(&f.roots), proxy(), host_env()).unwrap();
    let closed = f.roots.home.join("plan.txt");
    let read = format!(r#"type "{}""#, closed.display());
    for words in ["first words", "second words"] {
        let beside = f.roots.home.join("plan.new");
        fs::write(&beside, words).unwrap();
        fs::rename(&beside, &closed).unwrap();
        let out = run(&sb, &f, &read).await;
        assert!(!text(&out.stdout).contains(words), "{words} were read");
    }
}

#[tokio::test]
async fn what_other_tools_obey_later_does_not_stay() {
    let f = fixture();
    let ws = &f.roots.workspace;
    fs::create_dir_all(ws.join(".cursor")).unwrap();
    let sb = sandbox(&f, host_env());
    for path in [
        r".claude\settings.json",
        r".cursor\mcp.json",
        r".github\workflows\x.yml",
        r".devcontainer\devcontainer.json",
        ".mcp.json",
        "GEMINI.md",
        // With `objects`, `refs` and a `config` git takes the folder itself
        // for a repository, and `git status` ran what the config named.
        "HEAD",
    ] {
        let folder = path.rsplit_once('\\').map_or(".", |(folder, _)| folder);
        let line = format!("(if not exist {folder} mkdir {folder}) & echo x> {path}");
        run(&sb, &f, &line).await;
        assert!(!ws.join(path).exists(), "{path} stayed");
    }
    run(&sb, &f, "echo mine> notes.md").await;
    assert!(ws.join("notes.md").exists());
}

/// Claude Code's folder holds whole worktrees too: only what runs or instructs
/// is held.
#[tokio::test]
async fn a_claude_folder_keeps_its_rules_and_lets_worktrees_be() {
    let f = fixture();
    let folder = f.roots.workspace.join(".claude");
    fs::create_dir_all(folder.join("worktrees")).unwrap();
    fs::write(folder.join("settings.json"), "{}").unwrap();
    let sb = sandbox(&f, host_env());
    let line = r"del .claude\settings.json & echo bad> .claude\settings.json";
    run(&sb, &f, line).await;
    let kept = fs::read_to_string(folder.join("settings.json")).unwrap();
    assert_eq!(kept, "{}");
    run(&sb, &f, r"echo x> .claude\worktrees\a.txt").await;
    assert!(folder.join("worktrees").join("a.txt").exists());
}

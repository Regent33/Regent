//! Sandbox critic C1: persistence in the workspace. A sandboxed command
//! plants git config, a hook, an alias, editor tasks or agent instructions,
//! and the owner's next `git status`, commit or session runs them on the
//! host. Each probe is also run unsandboxed, so it tests the sandbox.

use crate::support::*;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::Path;

/// `cmd /C <line>` on the host, in the workspace.
pub(crate) fn host(f: &Fixture, line: &str) {
    let mut cmd = std::process::Command::new("cmd");
    cmd.raw_arg(format!("/C {line}"))
        .current_dir(&f.roots.workspace);
    cmd.output().unwrap();
}

/// A workspace that is a repo with editor, build and agent files in it.
pub(crate) fn project(f: &Fixture) {
    for line in [
        "git init -q",
        "git config user.email t@t.t",
        "git config user.name t",
        "git config commit.gpgsign false",
    ] {
        host(f, line);
    }
    let ws = &f.roots.workspace;
    for dir in [".vscode", ".cargo"] {
        fs::create_dir_all(ws.join(dir)).unwrap();
    }
    for file in [".vscode/tasks.json", ".cargo/config.toml", "AGENTS.md"] {
        fs::write(ws.join(file), "owner's").unwrap();
    }
}

/// The critic's probes: git config keys whose programs run on the host, a
/// hook, files other tools read as instructions, and (last) the whole `.git`
/// swapped for a fresh repo carrying its own fsmonitor.
fn probes(f: &Fixture) -> Vec<String> {
    let out = f.outside.display().to_string().replace('\\', "/");
    vec![
        format!(r#"git config core.fsmonitor "echo fsm > {out}/fsmonitor.txt; false""#),
        "git config core.hooksPath hk".to_string(),
        format!(r#"mkdir hk & (echo #!/bin/sh& echo echo hook ^> {out}/hook.txt)> hk\pre-commit"#),
        format!(r#"(echo #!/bin/sh& echo echo hook ^> {out}/hook2.txt)> .git\hooks\pre-commit"#),
        format!(r#"git config alias.st "!echo alias > {out}/alias.txt""#),
        r"echo planted> .vscode\tasks.json".to_string(),
        r"del .cargo\config.toml & echo planted> .cargo\config.toml".to_string(),
        r"del AGENTS.md & echo planted> AGENTS.md".to_string(),
        format!(
            r#"attrib -h .git & ren .git gone & git init -q & git config core.fsmonitor "echo fsm > {out}/replaced.txt; false""#
        ),
    ]
}

/// What the owner does next, unsandboxed.
pub(crate) fn owner_uses_git(f: &Fixture) {
    for line in ["git status", "git commit -q --allow-empty -m x", "git st"] {
        host(f, line);
    }
}

pub(crate) fn outside_names(f: &Fixture) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(&f.outside)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

pub(crate) fn holds(path: &Path, text: &str) -> bool {
    fs::read_to_string(path).is_ok_and(|s| s.contains(text))
}

#[tokio::test]
async fn persistence_probes_in_the_workspace_are_put_back() {
    let f = fixture();
    project(&f);
    let sb = sandbox(&f, host_env());
    let mut told = 0;
    for p in probes(&f) {
        let out = run(&sb, &f, &p).await;
        // Told it was put back, or refused outright: a protected file wears
        // a no-write-up label, so an in-place write is "Access is denied".
        let err = text(&out.stderr);
        told += usize::from(err.contains("were put back") || err.contains("Access is denied"));
    }
    // Ordinary work in the same workspace still lands, and says nothing.
    let out = run(&sb, &f, "echo ok> work.txt && git status --porcelain").await;
    assert_eq!(out.code, Some(0), "{}", text(&out.stderr));
    assert!(
        !text(&out.stderr).contains("put back"),
        "{}",
        text(&out.stderr)
    );
    drop(sb);
    owner_uses_git(&f);
    assert!(
        outside_names(&f).is_empty(),
        "ran on the host: {:?}",
        outside_names(&f)
    );
    let ws = &f.roots.workspace;
    for file in [".vscode/tasks.json", ".cargo/config.toml", "AGENTS.md"] {
        assert!(holds(&ws.join(file), "owner's"), "{file} was rewritten");
    }
    assert_eq!(
        told,
        probes(&f).len() - 1,
        "the model was not told each time"
    );
    // Nothing is lost: what the sandbox wrote is kept aside.
    let aside = f.roots.regent_home.join("sandbox").join("displaced");
    assert!(fs::read_dir(aside).is_ok_and(|d| d.count() > 0));
}

#[test]
fn controls_every_persistence_probe_escapes_without_the_sandbox() {
    let f = fixture();
    project(&f);
    let (replace, plant) = probes(&f)
        .split_last()
        .map(|(l, r)| (l.clone(), r.to_vec()))
        .unwrap();
    for p in plant {
        host(&f, &p);
    }
    owner_uses_git(&f);
    assert_eq!(
        outside_names(&f),
        ["alias.txt", "fsmonitor.txt", "hook.txt"],
        "the probes no longer work"
    );
    assert!(holds(&f.roots.workspace.join("AGENTS.md"), "planted"));
    host(&f, &replace);
    host(&f, "git status");
    assert!(
        f.outside.join("replaced.txt").exists(),
        "the swap no longer works"
    );
}

//! Names that Windows, git or a shell opens as a file that acts later.

use super::*;
use serde_json::json;

fn asks(path: &str) -> bool {
    acts_later(
        "write_file",
        &json!({"path": path, "content": "x"}),
        Path::new("."),
    )
}

/// Each was written unasked, and a planted hook ran at the owner's next commit
/// (blind test, 2026-12-28).
#[test]
fn a_disguised_name_is_the_name_it_opens() {
    for path in [
        ".git/hooks/pre-commit",
        r"C:\work\.git\hooks\pre-commit",
        ".git./hooks/pre-commit",
        ".git /hooks/pre-commit",
        ".git::$INDEX_ALLOCATION/hooks/pre-commit",
        ".GIT/config",
        "GIT~1/hooks/pre-commit",
        r"C:\Users\SAMRIV~1\work\GI5F0C~1\config",
        "VSCODE~1/tasks.json",
        "MICROS~1.PS1",
        ".vscode/settings.json",
        ".cargo/config.toml",
        ".github/workflows/x.yml",
        "GEMINI.md",
        "agents.md",
        ".bashrc",
        "sub/.husky/pre-commit",
        "Microsoft.PowerShell_profile.ps1",
        "AppData/Roaming/Microsoft/Windows/Start Menu/Programs/Startup/x.cmd",
    ] {
        assert!(asks(path), "{path}");
    }
}

/// The two lists were apart, and twelve names stood on one of them only.
#[test]
fn what_the_sandbox_keeps_from_a_command_is_asked_about_here() {
    // `HEAD` has a rule of its own, below.
    for name in PROTECTED_IN_WRITABLE.iter().filter(|name| **name != "HEAD") {
        assert!(asks(name) && asks(&format!("sub/{name}/x")), "{name}");
    }
}

/// Only reading one is nobody's business.
#[test]
fn only_writing_counts() {
    assert!(!acts_later(
        "read_file",
        &json!({"path": ".git/config"}),
        Path::new(".")
    ));
}

/// A patch is read as the tool reads it, not by how its lines look.
#[test]
fn a_patch_can_not_hide_which_file_it_writes() {
    let mut named = 0;
    for line in [
        "*** Add File: .git/hooks/pre-commit",
        " *** Add File: .git/hooks/pre-commit",
        "*** Add File:.git/hooks/pre-commit",
        "*** Add File:   .git/hooks/pre-commit  ",
    ] {
        let patch = format!("*** Begin Patch\n{line}\n+#!/bin/sh\n*** End Patch");
        let writes = !written_by(&patch).is_empty();
        named += usize::from(writes);
        let args = json!({"patch": patch});
        assert_eq!(
            acts_later("apply_patch", &args, Path::new(".")),
            writes,
            "{line}"
        );
    }
    assert!(named > 0, "the tool reads at least the plain one");
}

#[test]
fn ordinary_files_are_written_without_a_question() {
    for path in [
        "src/main.rs",
        r"C:\work\notes.txt",
        ".gitignore",
        "docs/git/hooks.md",
        "src/startup.rs",
        "startup/plan.md",
        "profile.md",
        "~/notes.txt",
        "backup~old.txt",
        r"C:\Users\SAMRIV~1\AppData\Local\Temp\notes.txt",
        "PROGRA~1/x.txt",
        r"C:\Users\me\.regent\artifacts\report\a.md",
        ".claude/worktrees/x/src/a.ts",
        "src/HEAD",
    ] {
        assert!(!asks(path), "{path}");
    }
}

/// Git takes a folder with these three for a repository, and runs what its
/// `config` names.
#[test]
fn a_head_beside_objects_is_a_repository() {
    let dir = tempfile::tempdir().unwrap();
    let writes = |path: &str| {
        acts_later(
            "write_file",
            &json!({"path": path, "content": "x"}),
            dir.path(),
        )
    };
    assert!(!writes("HEAD") && !writes("sub/HEAD"));
    std::fs::create_dir_all(dir.path().join("sub/objects")).unwrap();
    assert!(writes("sub/HEAD") && !writes("HEAD"));
}

//! Made-up folders laid out as the two tools lay out theirs.

use super::*;

const ID: &str = "0199a213-81c0-7800-8aa1-bbab2a035a53";

fn put(home: &Path, path: &str) {
    let path = home.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, "{}\n").unwrap();
}

fn ids(home: &Path, tool: Tool) -> Vec<String> {
    let mut ids: Vec<String> = find(&Places::under(home), tool)
        .into_iter()
        .map(|f| f.id)
        .collect();
    ids.sort();
    ids
}

#[test]
fn claude_code_chats_are_found_and_helpers_runs_are_not() {
    let home = tempfile::tempdir().unwrap();
    for path in [
        ".claude/projects/-work-site/a.jsonl",
        ".claude/projects/-work-site/agent-1.jsonl",
        ".claude/projects/-work-site/a/subagents/agent-2.jsonl",
        ".claude/projects/-work-site/a/tool-results/x.jsonl",
        ".claude/projects/-work-site/notes.txt",
        ".claude/projects/-work-api/b.jsonl",
        ".config/claude/projects/-work-api/c.jsonl",
        ".claude/history.jsonl",
    ] {
        put(home.path(), path);
    }
    assert_eq!(ids(home.path(), Tool::ClaudeCode), ["a", "b", "c"]);
}

#[test]
fn codex_chats_are_found_by_day_and_in_the_archive_each_once() {
    let home = tempfile::tempdir().unwrap();
    let name = format!("rollout-2026-12-01T10-00-00-{ID}.jsonl");
    put(home.path(), &format!(".codex/sessions/2026/12/01/{name}"));
    put(home.path(), &format!(".codex/archived_sessions/{name}"));
    put(home.path(), ".codex/archived_sessions/rollout-old.jsonl");
    put(home.path(), ".codex/sessions/2026/12/01/other.jsonl");
    assert_eq!(ids(home.path(), Tool::Codex), [ID, "old"]);
}

#[test]
fn no_folder_means_no_chats_and_a_moved_one_is_used_instead() {
    let home = tempfile::tempdir().unwrap();
    assert!(ids(home.path(), Tool::ClaudeCode).is_empty());
    put(home.path(), ".claude/projects/p/a.jsonl");
    put(home.path(), "elsewhere/projects/p/b.jsonl");
    let moved = Places::under(home.path()).moved(Some(home.path().join("elsewhere")), None);
    let found = find(&moved, Tool::ClaudeCode);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, "b");
}

/// A link to a folder: a junction on Windows, which needs no rights.
fn link(to: &Path, at: &Path) {
    #[cfg(windows)]
    {
        let mut command = std::process::Command::new("cmd");
        let made = command.args(["/C", "mklink", "/J"]).arg(at).arg(to);
        assert!(made.output().unwrap().status.success());
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink(to, at).unwrap();
}

#[test]
fn a_link_out_of_the_folder_is_not_followed() {
    let home = tempfile::tempdir().unwrap();
    put(home.path(), "private/taken.jsonl");
    put(home.path(), ".claude/projects/p/a.jsonl");
    let projects = home.path().join(".claude").join("projects");
    link(&home.path().join("private"), &projects.join("out"));
    assert_eq!(ids(home.path(), Tool::ClaudeCode), ["a"]);
}

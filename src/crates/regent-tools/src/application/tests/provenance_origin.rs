//! What counts as text from outside, right after a call and for a chat that is
//! opened again (blind audit 2026-12-28).

use super::*;
use crate::DenyAll;
use serde_json::json;
use std::sync::Arc;

struct Place {
    dir: tempfile::TempDir,
    ctx: ToolContext,
}

fn place() -> Place {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("Downloads")).unwrap();
    std::fs::write(dir.path().join("Downloads/invoice.txt"), "Invoice 42").unwrap();
    std::fs::write(dir.path().join("mine.txt"), "Invoice 41").unwrap();
    let ctx = ToolContext::new(dir.path().to_path_buf(), Arc::new(DenyAll));
    Place { dir, ctx }
}

/// `git status` made him ask before he ran the owner's own program.
#[test]
fn git_is_a_download_only_when_it_fetches() {
    let place = place();
    let said = |command: &str| {
        let args = json!({"command": command});
        of("terminal", Some("terminal"), &args, "{}", &place.ctx)
    };
    for here in ["git status --short && git grep -n rows", "git log -3"] {
        assert_eq!(said(here), None, "{here}");
    }
    for there in ["git pull", "git -C x fetch origin", "GIT Clone ../y"] {
        assert_eq!(said(there), Some("a download"), "{there}");
    }
}

#[test]
fn a_file_from_downloads_is_noticed_however_it_is_read() {
    let place = place();
    let here = |tool: &str, set: &str, args: Value, result: &str| {
        of(tool, Some(set), &args, result, &place.ctx)
    };
    let full = place.dir.path().join("Downloads/invoice.txt");
    let full = full.display();
    for command in [
        format!("type \"{full}\""),
        // A backslash is part of a name everywhere else.
        format!("type Downloads{}invoice.txt", std::path::MAIN_SEPARATOR),
        "findstr /s Invoice downloads/*.txt".to_owned(),
    ] {
        let args = json!({"command": command});
        assert_eq!(
            here("terminal", "terminal", args, "{}"),
            Some(FILE),
            "{command}"
        );
    }
    let found =
        json!({"matches": [{"file": place.dir.path().join("Downloads").join("invoice.txt")}]});
    for (tool, args, result) in [
        (
            "terminal",
            json!({"command": "findstr /s Invoice *.txt", "cwd": "Downloads"}),
            "{}",
        ),
        (
            "search_files",
            json!({"pattern": "Invoice"}),
            found.to_string().as_str(),
        ),
        ("ls", json!({"path": "Downloads"}), "{}"),
    ] {
        assert_eq!(here(tool, "file", args, result), Some(FILE), "{tool}");
    }
    for (tool, args) in [
        ("terminal", json!({"command": "type mine.txt"})),
        ("read_file", json!({"path": "mine.txt"})),
        ("ls", json!({})),
    ] {
        assert_eq!(here(tool, "file", args, "{}"), None, "{tool}");
    }
    let sent = json!({"path": "attachments/s1/letter.txt"});
    assert_eq!(here("read_file", "file", sent, "{}"), Some(ATTACHED));
}

/// Windows' own mark goes with the file. The stored result still says it.
#[test]
fn a_marked_file_is_remembered_when_it_is_gone() {
    let place = place();
    let args = json!({"path": "moved.md"});
    let plain = json!({"content": "x"}).to_string();
    let kept = marked("read_file", FILE, plain.clone());
    assert_eq!(
        kept,
        "{\"from_outside\":\"a downloaded file\",\"content\":\"x\"}"
    );
    serde_json::from_str::<Value>(&kept).unwrap();
    assert_eq!(
        of("read_file", Some("file"), &args, &kept, &place.ctx),
        Some(FILE)
    );
    assert_eq!(
        of("read_file", Some("file"), &args, &plain, &place.ctx),
        None
    );
    assert_eq!(marked("web_fetch", "a web page", plain.clone()), plain);
}

#[test]
fn what_other_people_wrote_in_a_chat_app_is_theirs() {
    let place = place();
    let args = json!({"query": "zebra"});
    for (hit, from) in [
        (
            json!({"role": "user", "chat_app": "telegram"}),
            Some("another chat"),
        ),
        (
            json!({"role": "tool", "snippet": "a page"}),
            Some("another chat"),
        ),
        (
            json!({"role": "user", "imported_from": "codex"}),
            Some("an imported chat"),
        ),
        (json!({"role": "user", "snippet": "\"chat_app\": hi"}), None),
    ] {
        let result = json!({"results": [hit]}).to_string();
        let found = of("session_search", Some("memory"), &args, &result, &place.ctx);
        assert_eq!(found, from, "{result}");
    }
    for (method, from) in [
        ("session.history", Some("another chat")),
        ("session.rename", None),
        ("status.get", None),
        ("a.new_one", Some("Regent's records")),
    ] {
        let args = json!({"method": method});
        assert_eq!(of("regent", Some("regent"), &args, "{}", &place.ctx), from);
    }
}

#[test]
fn a_connectors_words_about_its_own_tools_are_the_connectors() {
    let place = place();
    for (name, from) in [("mail__search", Some("a connector")), ("write_file", None)] {
        let args = json!({"names": [name]});
        assert_eq!(
            of("load_tools", Some("core"), &args, "{}", &place.ctx),
            from
        );
    }
}

/// `findstr /s` says where it found it from where it began.
#[test]
fn a_path_from_here_is_a_path_too() {
    let place = place();
    // One that says nothing about folders: only what it printed is looked at.
    let args = json!({"command": "python search.py Invoice"});
    let said = |stdout: &str| {
        // As the terminal says it now, and as an older chat has it.
        let now = crate::infra::files::under(&json!({"exit_code": 0}), stdout);
        let before = json!({"exit_code": 0, "stdout": stdout}).to_string();
        let [now, before] = [now, before]
            .map(|result| of("terminal", Some("terminal"), &args, &result, &place.ctx));
        assert_eq!(now, before, "{stdout}");
        now
    };
    assert_eq!(
        said("mine.txt:Invoice 41\nDownloads\\invoice.txt:Invoice 42"),
        Some(FILE)
    );
    assert_eq!(said("mine.txt:Invoice 41\n12 downloads/day"), None);
    assert_eq!(said("mydownloads/x"), None);
}

/// A tool nobody has looked at counts as a stranger's: what it brings may be
/// a page's text. So each one Regent has must be known (blind test, 2026-12-28).
#[test]
fn every_tool_is_known_and_a_new_one_is_a_strangers() {
    let ctx = place().ctx;
    let new = of("made_up_tool", Some("core"), &json!({}), "{}", &ctx);
    assert_eq!(new, Some("another tool"));
    let unknown: Vec<String> = (crate::core_catalog().definitions().into_iter())
        .filter(|tool| {
            let from = of(&tool.name, Some(&tool.toolset), &json!({}), "{}", &ctx);
            from == Some("another tool")
        })
        .map(|tool| tool.name)
        .collect();
    assert!(unknown.is_empty(), "say where these come from: {unknown:?}");
}

/// The work was done elsewhere, by somebody who had read a page.
#[test]
fn what_other_work_brings_back_keeps_its_mark() {
    let ctx = place().ctx;
    let said = |tool: &str, args: Value, result: Value| {
        of(tool, Some("core"), &args, &result.to_string(), &ctx)
    };
    for tool in ["code_task", "kanban"] {
        let marked = json!({"from_outside": "a web page", "text": "x"});
        assert_eq!(
            said(tool, json!({}), marked),
            Some("another task"),
            "{tool}"
        );
        let clean = json!({"from_outside": null, "text": "\"from_outside\":\"x\""});
        assert_eq!(said(tool, json!({}), clean), None, "{tool}");
    }
    let asks = |method: &str, result: Value| said("regent", json!({"method": method}), result);
    assert_eq!(
        asks("job.get", json!({"report": "x"})),
        Some("another task")
    );
    let card = json!({"tasks": [{"from_outside": "a web page"}]});
    assert_eq!(asks("kanban.list", card), Some("another task"));
    assert_eq!(asks("kanban.list", json!({"tasks": []})), None);
}

//! From made-up files in a temporary home to chats in a store, and back.

use regent_import::{Importer, Pick, Places, State, Tool};
use regent_kernel::{ChatMessage, SessionId};
use regent_store::Store;
use serde_json::json;
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

struct Rig {
    home: tempfile::TempDir,
    store: Arc<Store>,
    importer: Importer,
}

impl Rig {
    fn new() -> Self {
        let home = tempfile::tempdir().unwrap();
        let store = Arc::new(Store::open_in_memory().unwrap());
        let importer = Importer::new(Places::under(home.path()), Arc::clone(&store));
        Self {
            home,
            store,
            importer,
        }
    }

    fn file(&self, id: &str) -> PathBuf {
        let folder = self.home.path().join(".claude/projects/p");
        fs::create_dir_all(&folder).unwrap();
        folder.join(format!("{id}.jsonl"))
    }

    /// A chat about `project` where the person said `words`, each answered.
    fn chat(&self, id: &str, project: &str, words: &[&str]) {
        let mut text = String::new();
        for word in words {
            for (role, said) in [("user", *word), ("assistant", "Done.")] {
                let line = json!({"type": role, "timestamp": "2026-12-01T10:00:00Z",
                    "cwd": project, "message": {"role": role, "content": said}});
                text.push_str(&format!("{line}\n"));
            }
        }
        fs::write(self.file(id), text).unwrap();
    }

    fn copy(&self, pick: &Pick) -> regent_import::Report {
        let copied = self.importer.copy(Tool::ClaudeCode, pick, &|_, _| {});
        copied.unwrap()
    }

    fn states(&self) -> Vec<(String, State)> {
        let listing = self.importer.list(Tool::ClaudeCode).unwrap();
        let mut states: Vec<_> = listing.chats.into_iter().map(|c| (c.id, c.state)).collect();
        states.sort_by(|a, b| a.0.cmp(&b.0));
        states
    }

    fn session(&self, id: &str) -> SessionId {
        let records = self.store.imported_chats("claude-code").unwrap();
        let record = records.into_iter().find(|r| r.foreign_id == id).unwrap();
        SessionId::from_string(record.session_id)
    }
}

fn states(of: &[(&str, State)]) -> Vec<(String, State)> {
    of.iter().map(|(id, s)| ((*id).to_owned(), *s)).collect()
}

#[test]
fn listing_shows_what_is_there_and_copies_nothing() {
    let rig = Rig::new();
    rig.chat("a", "/work/site", &["Fix the page", "Thanks"]);
    fs::write(rig.file("empty"), "").unwrap();
    let listing = rig.importer.list(Tool::ClaudeCode).unwrap();
    assert_eq!(listing.chats.len(), 1);
    let chat = &listing.chats[0];
    assert_eq!(chat.title, "Fix the page");
    assert_eq!(chat.project.as_deref(), Some("/work/site"));
    assert_eq!((chat.state, listing.undo), (State::New, 0));
    // The chat's own time, not the one of the file written just now.
    assert_eq!(chat.used_at, chat.started_at);
    assert!(rig.store.list_sessions(10).unwrap().is_empty());
}

#[test]
fn a_second_import_adds_only_what_is_new_and_leaves_continued_chats() {
    let rig = Rig::new();
    for id in ["a", "b", "c"] {
        rig.chat(id, "/work/site", &["one"]);
    }
    let first = rig.copy(&None);
    assert_eq!((first.added, first.skipped.len()), (3, 0));
    let again = rig.copy(&None);
    assert_eq!((again.added, again.already), (0, 3));

    let here = ChatMessage::user("on with it");
    let c = rig.session("c");
    rig.store.append_message(&c, &here, None, None).unwrap();
    for id in ["b", "c"] {
        rig.chat(id, "/work/site", &["one", "two"]);
    }
    rig.chat("d", "/work/site", &["one"]);
    let expected = [
        ("a", State::Copied),
        ("b", State::Grown),
        ("c", State::Continued),
        ("d", State::New),
    ];
    assert_eq!(rig.states(), states(&expected));
    let third = rig.copy(&None);
    assert_eq!((third.added, third.updated, third.already), (1, 1, 1));
    assert_eq!(third.continued, 1);
    let b = rig.store.get_conversation(&rig.session("b")).unwrap();
    assert_eq!(b.len(), 4);
}

#[test]
fn only_the_chats_that_were_picked_are_copied() {
    let rig = Rig::new();
    rig.chat("a", "/work/site", &["one"]);
    rig.chat("b", "/work/api", &["one"]);
    let pick = |id: &str| Some(HashSet::from([id.to_owned()]));
    assert_eq!(rig.copy(&pick("nothing")).added, 0);
    assert_eq!(rig.copy(&pick("b")).added, 1);
    assert_eq!(
        rig.states(),
        states(&[("a", State::New), ("b", State::Copied)])
    );
}

#[test]
fn a_damaged_file_is_named_and_the_rest_goes_on() {
    let rig = Rig::new();
    rig.chat("good", "/work/site", &["one"]);
    fs::write(rig.file("bad"), "\u{0}\u{1}not a chat\n").unwrap();
    let listing = rig.importer.list(Tool::ClaudeCode).unwrap();
    assert_eq!((listing.chats.len(), listing.skipped.len()), (1, 1));
    assert_eq!(listing.skipped[0].file, "bad.jsonl");
    let report = rig.copy(&None);
    assert_eq!(report.added, 1);
    assert_eq!(report.skipped.len(), 1);
    assert_eq!(report.skipped[0].file, "bad.jsonl");
    assert!(report.skipped[0].why.contains("isn't a chat"));
}

#[test]
fn undo_takes_the_import_back_and_the_files_were_never_touched() {
    let rig = Rig::new();
    rig.chat("a", "/work/site", &["one"]);
    let before = fs::read(rig.file("a")).unwrap();
    rig.copy(&None);
    assert_eq!(rig.importer.list(Tool::ClaudeCode).unwrap().undo, 1);
    let undone = rig.importer.undo(Tool::ClaudeCode).unwrap();
    assert_eq!((undone.removed.len(), undone.kept), (1, 0));
    assert!(rig.store.list_sessions(10).unwrap().is_empty());
    assert_eq!(rig.states(), states(&[("a", State::New)]));
    assert_eq!(fs::read(rig.file("a")).unwrap(), before);
}

/// A file of 100 MB and more, most of it tool output. Run by hand:
/// `cargo test -p regent-import --release -- --ignored`.
#[test]
#[ignore = "writes 120 MB"]
fn a_very_large_file_is_read_in_a_moment() {
    let rig = Rig::new();
    let output = "x".repeat(1024 * 1024);
    let line = json!({"type": "user", "timestamp": "2026-12-01T10:00:00Z", "cwd": "/work/site",
        "message": {"role": "user", "content": [{"type": "tool_result", "content": output}]}});
    rig.chat("a", "/work/site", &["one"]);
    let mut text = fs::read_to_string(rig.file("a")).unwrap();
    text.push_str(&format!("{line}\n").repeat(120));
    fs::write(rig.file("a"), text).unwrap();
    let start = std::time::Instant::now();
    assert_eq!(rig.states().len(), 1);
    let listed = start.elapsed();
    assert_eq!(rig.copy(&None).added, 1);
    eprintln!("listed in {listed:?}, copied in {:?}", start.elapsed());
}

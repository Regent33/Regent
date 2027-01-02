//! A save that came from outside runs once the owner says yes, and not before.

use super::*;
use regent_graph::MemoryTarget;
use regent_skills::FsSkillRepository;
use serde_json::json;

struct Home {
    store: Arc<Store>,
    graph: GraphMemory,
    skills: SkillLibrary,
    held: HeldCalls,
    _dir: tempfile::TempDir,
}

fn home() -> Home {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open_in_memory().unwrap());
    Home {
        graph: GraphMemory::new(Arc::clone(&store)),
        skills: SkillLibrary::new(Arc::new(FsSkillRepository::new(dir.path()).unwrap())),
        held: HeldCalls::new(Arc::clone(&store)),
        store,
        _dir: dir,
    }
}

impl Home {
    fn rows(&self) -> Vec<PendingWriteRow> {
        self.store.list_pending_writes(500).unwrap()
    }
    fn approve(&self, row: &PendingWriteRow) -> Result<Kept, String> {
        run_held(row, &self.graph, &self.store, &self.skills)
    }
}

#[test]
fn each_kind_of_save_waits_reads_plainly_and_runs_when_approved() {
    let home = home();
    let calls = [
        (
            "memory",
            json!({"action": "add", "target": "memory", "content": "The ferry leaves at nine"}),
            "The ferry leaves at nine",
        ),
        (
            "update_persona",
            json!({"action": "append", "target": "user.habits", "text": "Takes the ferry"}),
            "user.habits (append): Takes the ferry",
        ),
        (
            "skill_manage",
            json!({"action": "create", "name": "ferry", "description": "Book it.", "body": "Go."}),
            "New skill \"ferry\": Book it.\n\nGo.",
        ),
    ];
    for (tool, args, _) in &calls {
        home.held.hold(tool, args, "a web page").unwrap();
        // The same wish twice waits once.
        home.held.hold(tool, args, "a web page").unwrap();
    }
    let rows = home.rows();
    assert_eq!(rows.len(), 3);
    assert!(home.graph.entries(MemoryTarget::Memory).unwrap().is_empty());
    assert!(home.skills.view("ferry").is_err());

    for (tool, _, words) in &calls {
        let row = rows.iter().find(|row| row.name == *tool).unwrap();
        assert_eq!(held_in_words(row).as_deref(), Some(*words));
        home.approve(row).unwrap();
    }
    assert_eq!(home.graph.entries(MemoryTarget::Memory).unwrap().len(), 1);
    assert_eq!(home.skills.view("ferry").unwrap().body.trim(), "Go.");
    let habits = home.store.get_persona("about.habits").unwrap();
    assert!(habits.contains("ferry"), "{habits}");
}

#[test]
fn a_save_that_fails_says_why_and_no_other_tool_can_be_run_this_way() {
    let home = home();
    let bad = json!({"action": "patch", "name": "nope", "old_text": "a", "new_text": "b"});
    home.held.hold("skill_manage", &bad, "a web page").unwrap();
    home.held
        .hold("terminal", &json!({"command": "whoami"}), "a web page")
        .unwrap();
    for row in home.rows() {
        assert!(home.approve(&row).is_err(), "{}", row.name);
    }
}

#[test]
fn a_page_can_not_flood_the_list() {
    let home = home();
    for n in 0..MOST {
        let add = json!({"action": "add", "target": "memory", "content": n.to_string()});
        home.held.hold("memory", &add, "a web page").unwrap();
    }
    let more = json!({"action": "add", "target": "memory", "content": "one more"});
    assert!(home.held.hold("memory", &more, "a web page").is_err());
    let long = json!({"content": "x".repeat(LONGEST)});
    assert!(home.held.hold("memory", &long, "a web page").is_err());
    assert_eq!(home.rows().len(), MOST);
}

#[test]
fn a_note_comes_back_as_something_read_and_is_never_in_the_prompt() {
    let home = home();
    home.held
        .note("The ferry leaves at nine", "a web page", false)
        .unwrap();
    let found = GraphMemory::render_recall(&home.graph.retrieve("ferry", 5).unwrap());
    assert!(found.contains("| web_content |"), "{found}");
    assert!(!home.graph.render_prompt_block().unwrap().contains("ferry"));
    assert!(home.graph.entries(MemoryTarget::Memory).unwrap().is_empty());
}

/// "Remember this website" is no wish for three months.
#[test]
fn what_they_asked_to_remember_is_not_forgotten() {
    for for_good in [true, false] {
        let home = home();
        let site = "Favorite website: Hacker News, https://news.ycombinator.com";
        home.held.note(site, "the screen", for_good).unwrap();
        let found = home.graph.retrieve("my favorite website", 5).unwrap();
        assert_eq!(found[0].node.content, site);
        assert_eq!(found[0].node.ttl_expires_at.is_none(), for_good);
    }
}

/// The owner pressed Approve and the note came back on the list, again and
/// again: 2,191 of 2,200 bytes were in use.
#[test]
fn a_full_memory_still_keeps_what_the_owner_approved() {
    let mut home = home();
    home.graph = GraphMemory::new(Arc::clone(&home.store)).with_budgets(10, 10);
    let add = json!({"action": "add", "target": "memory", "content": "The ferry leaves at nine"});
    home.held.hold("memory", &add, "a web page").unwrap();
    assert_eq!(home.approve(&home.rows()[0]), Ok(Kept::ToLookUp));
    assert_eq!(home.graph.retrieve("ferry", 5).unwrap().len(), 1);
}

/// The question belongs under the chat it came from, not only in Settings,
/// where seven of them waited for days and then went (2026-12-27).
#[test]
fn a_save_that_waits_says_which_chat_it_came_from() {
    let home = home();
    let told = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let count = Arc::clone(&told);
    let chat = Arc::new(OnceLock::from("sess_1".to_owned()));
    let held = HeldCalls::new(Arc::clone(&home.store)).for_chat(
        chat,
        Arc::new(move || {
            count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }),
    );
    let args = json!({"action": "add", "target": "user", "content": "Lives by the sea"});
    held.hold("memory", &args, "the screen").unwrap();
    held.hold("memory", &args, "the screen").unwrap();
    assert_eq!(home.rows()[0].session_id.as_deref(), Some("sess_1"));
    assert_eq!(told.load(std::sync::atomic::Ordering::Relaxed), 1);
}

/// "Start task 7" could be any of them.
#[test]
fn a_task_is_known_by_what_it_is_about() {
    let home = home();
    let task = home
        .store
        .create_task("7", "main", "Invoices", "Send them all.");
    task.unwrap();
    let says = home.held.known_as("7").unwrap();
    assert_eq!(says, "Invoices (for nobody yet)\n\nSend them all.");
    assert_eq!(home.held.known_as("8"), None);
}

/// Approved days later, a note about a project still goes to that project.
#[test]
fn a_note_that_waited_goes_to_its_own_project() {
    let home = home();
    let note =
        json!({"action": "add", "target": "project", "content": "Port 4870", "folder": "d:/shop"});
    home.held.hold("memory", &note, "a web page").unwrap();
    home.approve(&home.rows()[0]).unwrap();
    let notes = |folder: &str| home.graph.render_project_notes(folder).unwrap();
    assert!(notes("d:/shop").contains("Port 4870") && notes("d:/bank").is_empty());
}

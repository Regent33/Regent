//! Which calls start something, or change it for good.

use super::*;
use crate::application::provenance::describe;
use serde_json::json;

/// A card for an agent starts work that nobody watches; one for nobody only
/// lies there (blind test, 2026-12-28).
#[test]
fn starting_an_agent_or_changing_a_setting_is_asked_about() {
    let asks = |tool: &str, args: Value| {
        kept(tool, &args, false, false).is_some_and(|(keep, _)| keep == Keep::Ask)
    };
    for args in [
        json!({"action": "create", "title": "Go", "assignee": "reader"}),
        json!({"action": "assign", "id": "1", "assignee": "reader"}),
        json!({"action": "reject", "id": "1", "description": "again"}),
    ] {
        assert!(asks("kanban", args.clone()), "{args}");
    }
    for args in [
        json!({"action": "create", "title": "Go"}),
        json!({"action": "create", "title": "Go", "assignee": " "}),
        json!({"action": "list"}),
    ] {
        assert!(!asks("kanban", args.clone()), "{args}");
    }
    for method in [
        "kanban.start",
        "model.set",
        "cron.remove",
        "agents.remove",
        "a.new_one",
    ] {
        assert!(
            asks("regent", json!({"method": method, "params": {}})),
            "{method}"
        );
    }
    for method in ["kanban.list", "status.get"] {
        assert!(!asks("regent", json!({"method": method})), "{method}");
    }
}

/// A page had a backup job removed, and nobody was asked.
#[test]
fn taking_a_job_away_is_asked_about_too() {
    let asks = |tool: &str, args: Value| kept(tool, &args, false, false).is_some();
    assert!(asks(
        "schedule_task",
        json!({"action": "remove", "id": "job_1"})
    ));
    assert!(asks("reminder", json!({"action": "cancel", "id": "job_1"})));
    assert!(!asks("schedule_task", json!({"action": "list"})));
    let says = describe("schedule_task", &json!({"action": "remove", "id": "job_1"}));
    assert_eq!(says, "remove job_1");
}

/// "Which keys do I have? GROQ_API_KEY?" is no leave to delete it (blind test,
/// 2026-12-29).
#[test]
fn the_deed_is_compared_with_the_thing() {
    let text = |tool: &str, args: Value| kept(tool, &args, false, false).unwrap().1;
    let gone = json!({"action": "delete", "name": "GROQ_API_KEY"});
    assert!(text("manage_keys", gone).contains("delete"));
    let gone = json!({"method": "agents.remove", "params": {"name": "writer"}});
    assert!(text("regent", gone).contains("remove"));
    let set = json!({"method": "agents.set", "params": {"name": "writer"}});
    assert_eq!(text("regent", set).trim(), "writer");
    let told = json!({"method": "kanban.tell", "params": {"id": "task_1", "text": "hurry up"}});
    assert_eq!(text("regent", told), "hurry up");
    let forget = json!({"action": "remove", "target": "user", "old_text": "Ana lives in Davao"});
    assert!(text("memory", forget).starts_with("forget"));
}

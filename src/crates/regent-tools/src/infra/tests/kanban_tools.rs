//! Unit tests for `kanban_tools` (extracted for the file-size rule; same
//! module tree via #[path] — `use super::*` still sees the parent).

use super::*;

fn store() -> Arc<Store> {
    Arc::new(Store::open_in_memory().unwrap())
}

fn id_of(create_result: &str) -> String {
    serde_json::from_str::<Value>(create_result).unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[test]
fn create_claim_submit_approve_review_flow() {
    let store = store();
    let created = run_kanban_action(
        &store,
        "alpha",
        "worker-1",
        &json!({"action": "create", "title": "ship it", "description": "the thing"}),
    );
    let id = id_of(&created);

    let listed = run_kanban_action(&store, "alpha", "worker-1", &json!({"action": "list"}));
    let v: Value = serde_json::from_str(&listed).unwrap();
    assert_eq!(v["count"], 1);
    assert_eq!(v["tasks"][0]["status"], "todo");

    let claimed = run_kanban_action(
        &store,
        "alpha",
        "worker-1",
        &json!({"action": "claim", "id": id}),
    );
    assert!(claimed.contains("\"claimed\":true"));

    // Finished work goes to review first — not straight to done.
    let submitted = run_kanban_action(
        &store,
        "alpha",
        "worker-1",
        &json!({"action": "submit", "id": id}),
    );
    assert!(submitted.contains("\"status\":\"in_review\""));
    assert!(
        run_kanban_action(
            &store,
            "alpha",
            "worker-1",
            &json!({"action": "list", "status": "done"})
        )
        .contains("\"count\":0")
    );

    // Reviewer approves → done.
    let approved = run_kanban_action(
        &store,
        "alpha",
        "reviewer",
        &json!({"action": "approve", "id": id}),
    );
    assert!(approved.contains("\"status\":\"done\""));
    assert!(
        run_kanban_action(
            &store,
            "alpha",
            "worker-1",
            &json!({"action": "list", "status": "todo"})
        )
        .contains("\"count\":0")
    );
}

#[test]
fn approve_requires_review_and_reject_sends_back() {
    let store = store();
    let id = id_of(&run_kanban_action(
        &store,
        "alpha",
        "w1",
        &json!({"action": "create", "title": "t"}),
    ));
    run_kanban_action(&store, "alpha", "w1", &json!({"action": "claim", "id": id}));

    // Can't approve straight from in_progress — review is mandatory.
    let premature = run_kanban_action(
        &store,
        "alpha",
        "rev",
        &json!({"action": "approve", "id": id}),
    );
    assert!(premature.contains("\"success\":false"));

    run_kanban_action(
        &store,
        "alpha",
        "w1",
        &json!({"action": "submit", "id": id}),
    );
    // Reviewer rejects → back to in_progress for rework.
    let rejected = run_kanban_action(
        &store,
        "alpha",
        "rev",
        &json!({"action": "reject", "id": id}),
    );
    assert!(rejected.contains("\"status\":\"in_progress\""));
    assert!(
        run_kanban_action(
            &store,
            "alpha",
            "w1",
            &json!({"action": "list", "status": "in_progress"})
        )
        .contains("\"count\":1")
    );
}

#[test]
fn claim_is_single_winner_through_the_tool() {
    let store = store();
    let id = id_of(&run_kanban_action(
        &store,
        "alpha",
        "w1",
        &json!({"action": "create", "title": "t"}),
    ));
    let first = run_kanban_action(&store, "alpha", "w1", &json!({"action": "claim", "id": id}));
    let second = run_kanban_action(&store, "alpha", "w2", &json!({"action": "claim", "id": id}));
    assert!(first.contains("\"claimed\":true"));
    assert!(second.contains("\"claimed\":false"));
}

#[test]
fn bad_input_is_a_tool_error() {
    let store = store();
    assert!(run_kanban_action(&store, "a", "w", &json!({"action": "create"})).contains("error"));
    assert!(run_kanban_action(&store, "a", "w", &json!({"action": "nope"})).contains("error"));
}

/// A chat model asked to "use this agent" tried `assign`, an action the tool
/// didn't have, and did the work itself (2026-12-16). A task now goes to a
/// named agent on create or later, and a name that isn't an agent is refused
/// with the real names, never left on a card nobody works.
#[test]
fn a_task_goes_to_a_named_agent_on_create_or_later() {
    let store = store();
    store
        .upsert_agent("UIBuilder", "Builds UIs", "Design UIs", None, None)
        .unwrap();
    let made = run_kanban_action(
        &store,
        "default",
        "w",
        &json!({"action": "create", "title": "Regent site", "assignee": "UIBuilder"}),
    );
    let task = store.find_task(&id_of(&made)).unwrap().unwrap();
    assert_eq!(
        (task.assignee.as_deref(), task.status.as_str()),
        (Some("UIBuilder"), "todo")
    );

    let later = id_of(&run_kanban_action(
        &store,
        "default",
        "w",
        &json!({"action": "create", "title": "Logo"}),
    ));
    let assigned = run_kanban_action(
        &store,
        "default",
        "w",
        &json!({"action": "assign", "id": later, "assignee": "UIBuilder"}),
    );
    assert!(assigned.contains("\"success\":true"), "{assigned}");
    assert_eq!(
        store
            .find_task(&later)
            .unwrap()
            .unwrap()
            .assignee
            .as_deref(),
        Some("UIBuilder")
    );

    let unknown = run_kanban_action(
        &store,
        "default",
        "w",
        &json!({"action": "create", "title": "x", "assignee": "UI Builder"}),
    );
    assert!(
        unknown.contains("error") && unknown.contains("UIBuilder"),
        "{unknown}"
    );
    assert_eq!(
        store.list_tasks("default", None).unwrap().len(),
        2,
        "a refused create makes no card"
    );
}

#[test]
fn done_cards_go_into_the_archive_without_a_question_and_out_of_the_list() {
    let store = store();
    let run = |args: Value| run_kanban_action(&store, "alpha", "me", &args);
    let id = id_of(&run(json!({"action": "create", "title": "Order flour"})));
    let stays = id_of(&run(json!({"action": "create", "title": "Call Ana"})));
    let said = run(json!({"action": "archive", "ids": [id, "task_nobody"]}));
    assert!(
        said.contains("\"archived\":1") && said.contains("task_nobody"),
        "{said}"
    );
    let listed = run(json!({"action": "list"}));
    assert!(listed.contains(&stays) && !listed.contains(&id), "{listed}");
    assert_eq!(store.archived_cards("alpha").unwrap()[0].id, id);
    assert!(run(json!({"action": "archive"})).contains("needs ids"));
}

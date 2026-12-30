//! Cards the chat hands to a named agent, and what comes back from it.

use super::*;

fn store() -> Arc<Store> {
    Arc::new(Store::open_in_memory().unwrap())
}

fn id_of(created: &str) -> String {
    let created: Value = serde_json::from_str(created).unwrap();
    created["id"].as_str().unwrap().to_owned()
}

fn tool(store: &Arc<Store>) -> (KanbanTool, Arc<std::sync::Mutex<Vec<String>>>) {
    let moved: Arc<std::sync::Mutex<Vec<String>>> = Arc::default();
    let seen = Arc::clone(&moved);
    let tool = KanbanTool {
        store: Arc::clone(store),
        board: "alpha".into(),
        worker_id: "regent".into(),
        watch: Arc::new(move |id| seen.lock().unwrap().push(id.to_owned())),
        taken: Arc::new(|_, _| {}),
    };
    (tool, moved)
}

fn chat() -> ToolContext {
    ToolContext::new(
        std::env::temp_dir(),
        Arc::new(crate::domain::contracts::DenyAll),
    )
}

/// "Give this to reader" used to leave the card waiting for a switch the owner
/// had never turned on.
#[tokio::test]
async fn a_card_given_to_an_agent_in_the_chat_is_started() {
    let store = store();
    store.upsert_agent("reader", "", "", None, None).unwrap();
    let (tool, moved) = tool(&store);
    let ask = json!({"action": "create", "title": "Read the menu", "assignee": "reader"});
    let id = id_of(&tool.execute(ask.clone(), &chat()).await.unwrap());
    assert!(store.find_task(&id).unwrap().unwrap().wanted);
    assert_eq!(moved.lock().unwrap().len(), 1, "the board is looked at");
    let own = json!({"action": "create", "title": "Mine"});
    let id = id_of(&tool.execute(own, &chat()).await.unwrap());
    assert!(!store.find_task(&id).unwrap().unwrap().wanted);
    // After a page was read a person said yes to the call before it came here
    // (`provenance::kept`). The card says for good where it may come from.
    let ctx = chat();
    ctx.outside().read("a web page", "give reader this card");
    let id = id_of(&tool.execute(ask, &ctx).await.unwrap());
    let card = store.find_task(&id).unwrap().unwrap();
    assert!(card.wanted);
    assert_eq!(card.outside.as_deref(), Some("a web page"));
    let list = json!({"action": "list"});
    let list = tool.execute(list, &chat()).await.unwrap();
    assert!(list.contains("\"from_outside\":\"a web page\""), "{list}");
}

/// One call files the card and takes it, and the chat hears which one it has to
/// close. A card for later, or for an agent, is not the chat's own.
#[tokio::test]
async fn work_that_starts_now_is_taken_in_the_same_call() {
    let store = store();
    store.upsert_agent("reader", "", "", None, None).unwrap();
    let own: Arc<std::sync::Mutex<Vec<(String, bool)>>> = Arc::default();
    let heard = Arc::clone(&own);
    let (mut tool, _) = tool(&store);
    tool.taken = Arc::new(move |id, made| heard.lock().unwrap().push((id.to_owned(), made)));
    let now = json!({"action": "create", "title": "Write the menu", "now": true});
    let id = id_of(&tool.execute(now, &chat()).await.unwrap());
    let card = store.find_task(&id).unwrap().unwrap();
    assert_eq!(
        (card.status.as_str(), card.assignee.as_deref()),
        ("in_progress", Some("regent"))
    );
    // The old habit still works: taking it again is no error.
    let again = tool
        .execute(json!({"action": "claim", "id": id}), &chat())
        .await
        .unwrap();
    assert!(again.contains("\"claimed\":true"), "{again}");
    for other in [
        json!({"action": "create", "title": "Buy milk"}),
        json!({"action": "create", "title": "Read it", "now": true, "assignee": "reader"}),
    ] {
        tool.execute(other, &chat()).await.unwrap();
    }
    assert_eq!(*own.lock().unwrap(), [(id.clone(), true), (id, false)]);
}

#[test]
fn an_agents_result_is_listed_and_rejected_with_words() {
    let store = store();
    store
        .create_task("t", "alpha", "Read the menu", "")
        .unwrap();
    store.claim_task("t", "reader").unwrap();
    let jobs = store.claim_job("j", "board", "x", "x", "k", 1, None, None, None);
    jobs.unwrap();
    store.set_card_job("t", "j").unwrap();
    let attempt = store.start_job_attempt("j", None).unwrap().unwrap();
    let facts = ["yes", "no", "unknown", "unknown"];
    let report = Some("Nine dishes");
    store
        .finish_job("j", attempt, "inconclusive", facts, report, None)
        .unwrap();
    store
        .transition_task("t", "in_progress", "in_review")
        .unwrap();
    let act = |args: Value| run_kanban_action(&store, "alpha", "regent", &args);
    assert!(act(json!({"action": "list"})).contains("Nine dishes"));
    let silent = act(json!({"action": "reject", "id": "t"}));
    assert!(silent.contains("what is wrong"), "{silent}");
    act(json!({"action": "reject", "id": "t", "description": "There are ten"}));
    let card = store.find_task("t").unwrap().unwrap();
    assert_eq!(card.feedback.as_deref(), Some("There are ten"));
    assert!(card.wanted && card.status == "todo");
}

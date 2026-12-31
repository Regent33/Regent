//! A card's way over the board (ADR-054).

use crate::{KanbanTaskRow, Store};

const B: &str = "default";

fn store() -> Store {
    let store = Store::open_in_memory().unwrap();
    for (id, agent) in [
        ("a", Some("reader")),
        ("b", Some("reader")),
        ("c", Some("clerk")),
        ("d", None),
    ] {
        store.create_card((id, B), (id, ""), agent, true).unwrap();
    }
    store
}

fn ids(cards: &[KanbanTaskRow]) -> Vec<&str> {
    cards.iter().map(|c| c.id.as_str()).collect()
}

/// Gives a card a run in the state `state`, last heard of `ago` seconds ago.
fn run(store: &Store, card: &str, state: &str, ago: f64) {
    let job = format!("job_{card}");
    store
        .with_write(|tx| {
            tx.execute(
                "INSERT INTO jobs (id, kind, label, idempotency_key, state, result, last_activity, created_at, updated_at)
                 VALUES (?1, 'board', 'x', ?1, ?2, 'all done', 'read_file menu.md', 0, ?3)",
                rusqlite::params![job, state, crate::now_epoch() - ago],
            )
        })
        .unwrap();
    store.set_card_job(card, &job).unwrap();
}

/// Sets back when a card was last moved.
fn claimed(store: &Store, card: &str, ago: f64) {
    let at = crate::now_epoch() - ago;
    let sql = "UPDATE kanban_tasks SET updated_at = ?2 WHERE id = ?1";
    store
        .with_write(|tx| tx.execute(sql, rusqlite::params![card, at]))
        .unwrap();
}

#[test]
fn every_free_agent_gets_one_card_and_a_busy_one_waits() {
    let store = store();
    // "d" has nobody: the owner's own to-do, until they start it.
    assert_eq!(ids(&store.next_cards(B, true).unwrap()), ["a", "c"]);
    assert!(store.want_card("d").unwrap());
    assert_eq!(ids(&store.next_cards(B, true).unwrap()), ["a", "c", "d"]);
    assert!(store.claim_task("a", "regent").unwrap());
    run(&store, "a", "running", 0.0);
    assert_eq!(
        ids(&store.next_cards(B, true).unwrap()),
        ["c", "d"],
        "reader is at work"
    );
    let a = store.find_task("a").unwrap().unwrap();
    assert!(a.running && a.by_owner);
    assert_eq!(a.activity.as_deref(), Some("read_file menu.md"));
}

#[test]
fn while_agents_do_not_work_by_themselves_only_a_started_card_runs() {
    let store = store();
    assert!(store.next_cards(B, false).unwrap().is_empty());
    assert!(store.want_card("b").unwrap());
    assert_eq!(ids(&store.next_cards(B, false).unwrap()), ["b"]);
    assert!(store.claim_task("b", "regent").unwrap());
    assert!(!store.want_card("b").unwrap(), "it is being worked on");
    store.set_task_status("b", "todo").unwrap();
    assert!(
        store.next_cards(B, false).unwrap().is_empty(),
        "one start is one run"
    );
}

#[test]
fn sent_back_it_starts_again_with_the_words_and_the_last_result() {
    let store = store();
    assert!(
        !store.send_card_back("a", "no", true).unwrap(),
        "nothing to send back yet"
    );
    store.claim_task("a", "regent").unwrap();
    run(&store, "a", "inconclusive", 0.0);
    store
        .transition_task("a", "in_progress", "in_review")
        .unwrap();
    let words = "Keep the French names";
    assert!(store.send_card_back("a", words, true).unwrap());
    let next = store.next_cards(B, false).unwrap();
    assert_eq!(
        ids(&next),
        ["a"],
        "also while agents don't work by themselves"
    );
    assert_eq!(next[0].feedback.as_deref(), Some("Keep the French names"));
    assert_eq!(next[0].result.as_deref(), Some("all done"));
    assert!(next[0].by_owner);
    assert!(store.leave_card("a").unwrap(), "not now after all");
    assert!(store.next_cards(B, false).unwrap().is_empty());
    store.set_task_status("a", "in_review").unwrap();
    assert!(store.send_card_back("a", "Shorter", false).unwrap());
    let card = store.find_task("a").unwrap().unwrap();
    assert!(!card.by_owner, "a model wrote into it");
}

#[test]
fn a_card_whose_run_was_lost_is_shown_and_not_left_in_progress() {
    let store = store();
    for (card, state, ago) in [
        ("a", "interrupted", 90.0),
        ("c", "running", 90.0),
        ("d", "inconclusive", 1.0),
    ] {
        store.claim_task(card, "regent").unwrap();
        run(&store, card, state, ago);
        claimed(&store, card, 100.0);
    }
    assert_eq!(store.block_lost_cards(60.0).unwrap(), 1);
    let status = |id: &str| store.find_task(id).unwrap().unwrap().status;
    assert_eq!(
        [status("a"), status("c"), status("d")],
        ["blocked", "in_progress", "in_progress"]
    );
    store.set_task_status("a", "in_progress").unwrap();
    assert_eq!(store.block_lost_cards(60.0).unwrap(), 0, "a person does it");
    store.set_task_status("a", "blocked").unwrap();
    assert!(store.want_card("a").unwrap(), "and can be started again");
    assert!(store.drop_card("a").unwrap());
    assert!(store.find_task("a").unwrap().is_none());
}

#[test]
fn a_deleted_agents_waiting_cards_are_not_done_by_somebody_else() {
    let store = store();
    store.upsert_agent("reader", "", "", None, None).unwrap();
    store.claim_task("a", "regent").unwrap();
    store.remove_agent("reader").unwrap();
    let status = |id: &str| store.find_task(id).unwrap().unwrap().status;
    assert_eq!([status("a"), status("b")], ["in_progress", "blocked"]);
}

/// "Regent has a tendency to create stale tasks" (owner, 2026-12-26): what a
/// chat files for its own work never outlives the turn as "working on it".
#[test]
fn a_chats_own_card_ends_with_its_turn() {
    let store = Store::open_in_memory().unwrap();
    store.ensure_board("b").unwrap();
    let card = |id: &str| {
        store.create_task(id, "b", id, "").unwrap();
        store.claim_task(id, "regent").unwrap();
    };
    let status = |id: &str| store.find_task(id).unwrap().map(|card| card.status);
    for id in ["done", "gone", "older"] {
        card(id);
    }
    assert!(
        store
            .settle_own_card("done", Some("Folded."), true)
            .unwrap()
    );
    assert!(store.settle_own_card("gone", None, true).unwrap());
    assert!(store.settle_own_card("older", None, false).unwrap());
    assert_eq!(status("done").as_deref(), Some("done"));
    assert_eq!(status("gone"), None);
    assert_eq!(status("older").as_deref(), Some("todo"));
    // One that somebody moved meanwhile stays where they put it.
    assert!(!store.settle_own_card("older", Some("x"), false).unwrap());
    // Left behind by a Regent that was closed.
    card("left");
    assert_eq!(
        store.close_left_cards(60.0).unwrap(),
        0,
        "maybe still at it"
    );
    assert_eq!(store.close_left_cards(-1.0).unwrap(), 1);
    let left = store.find_task("left").unwrap().unwrap();
    assert_eq!(left.status, "blocked", "nobody knows if it was finished");
    assert!(left.error.unwrap().contains("closed"));
}

#[test]
fn a_card_can_be_corrected_in_part() {
    let store = store();
    let was = store.find_task("a").unwrap().unwrap();
    assert!(
        store
            .edit_card("a", (Some("Buy oat milk"), None), true)
            .unwrap()
    );
    let card = store.find_task("a").unwrap().unwrap();
    assert_eq!(card.title, "Buy oat milk");
    assert_eq!(card.description, was.description);
    assert!(card.by_owner);
    assert!(
        store
            .edit_card("a", (None, Some("Two bottles")), false)
            .unwrap()
    );
    let card = store.find_task("a").unwrap().unwrap();
    assert_eq!(card.title, "Buy oat milk");
    assert_eq!(card.description, "Two bottles");
    assert!(!card.by_owner, "a model wrote into it");
    assert!(!store.edit_card("nope", (Some("x"), None), true).unwrap());
}

#[test]
fn a_card_in_the_archive_is_off_the_board_and_comes_back_as_it_was() {
    let store = store();
    store.set_task_status("c", "done").unwrap();
    store.want_card("a").unwrap();
    for id in ["a", "c"] {
        assert!(store.archive_card(id, true).unwrap());
    }
    assert!(
        !store.archive_card("a", true).unwrap(),
        "it is there already"
    );
    assert_eq!(ids(&store.list_tasks(B, None).unwrap()), ["b", "d"]);
    assert_eq!(ids(&store.archived_cards(B).unwrap()).len(), 2);
    // No agent picks it up, whoever asks for it.
    assert_eq!(ids(&store.next_cards(B, true).unwrap()), ["b"]);
    assert!(!store.claim_task("a", "reader").unwrap());
    assert!(!store.want_card("a").unwrap());

    assert!(store.archive_card("c", false).unwrap());
    assert_eq!(ids(&store.list_tasks(B, Some("done")).unwrap()), ["c"]);
    // Started once, put away, put back: it waits again.
    assert!(store.archive_card("a", false).unwrap());
    let back = store.find_task("a").unwrap().unwrap();
    assert_eq!((back.status.as_str(), back.wanted), ("todo", false));
    assert_eq!(back.assignee.as_deref(), Some("reader"));
}

#[test]
fn a_card_an_agent_works_on_stays_on_the_board() {
    let store = store();
    store.claim_task("a", "reader").unwrap();
    run(&store, "a", "running", 0.0);
    assert!(!store.archive_card("a", true).unwrap());
    assert_eq!(store.list_tasks(B, None).unwrap().len(), 4);
}

//! A card whose work a background job does.

use crate::Store;

fn store(card: &str, job: Option<&str>) -> Store {
    let store = Store::open_in_memory().unwrap();
    store.ensure_board("b").unwrap();
    store.create_task(card, "b", "The tower", "").unwrap();
    store.claim_task(card, "regent").unwrap();
    if let Some(job) = job {
        store.set_card_job(card, job).unwrap();
    }
    store
}

fn at(store: &Store, id: &str) -> (String, Option<String>) {
    let card = store.find_task(id).unwrap().unwrap();
    (card.status, card.error)
}

#[test]
fn the_end_of_the_job_moves_its_card_and_nothing_else_does() {
    let store = store("c", Some("j"));
    assert!(!store.settle_own_card("c", Some("x"), true).unwrap());
    assert_eq!(at(&store, "c").0, "in_progress", "the chat has only spoken");
    let now = store.settle_job_card("j", false).unwrap();
    assert_eq!(now, Some(("c".to_owned(), "in_review".to_owned())));
    assert_eq!(store.settle_job_card("another", false).unwrap(), None);
}

#[test]
fn a_card_the_job_blocked_stays_blocked_and_says_why() {
    let store = store("c", Some("j"));
    assert!(store.block_card("c", Some("Blender said no")).unwrap());
    let now = store.settle_job_card("j", false).unwrap();
    assert_eq!(now, Some(("c".to_owned(), "blocked".to_owned())));
    assert_eq!(at(&store, "c").1.as_deref(), Some("Blender said no"));
    // Started again and stopped by hand: the old reason is not the new one.
    store.set_task_status("c", "blocked").unwrap();
    assert_eq!(at(&store, "c").1, None);
}

#[test]
fn a_failed_job_blocks_its_card() {
    let store = store("c", Some("j"));
    store.settle_job_card("j", true).unwrap();
    assert_eq!(at(&store, "c").0, "blocked");
}

#[test]
fn a_second_card_of_the_same_name_is_found_while_the_first_is_at_work() {
    let store = store("c", None);
    let found = |title: &str| store.card_at_work("b", title).unwrap();
    assert_eq!(found("The tower").as_deref(), Some("c"));
    assert_eq!(found("Another"), None);
    store.set_task_status("c", "done").unwrap();
    assert_eq!(found("The tower"), None);
}

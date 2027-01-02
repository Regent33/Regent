//! A project's own notes: kept apart from every other project's, and bounded.

use regent_graph::{AddOutcome, GraphError, GraphMemory, MemoryTarget, Shelf};
use regent_store::Store;
use std::sync::Arc;

fn graph() -> GraphMemory {
    GraphMemory::new(Arc::new(Store::open_in_memory().unwrap()))
}

#[test]
fn a_session_is_given_its_own_projects_notes_and_no_others() {
    let graph = graph();
    let (shop, bank) = (Shelf::of_project("d:/shop"), Shelf::of_project("d:/bank"));
    assert_eq!(
        graph.render_project_notes("d:/shop").unwrap(),
        "",
        "nothing costs nothing"
    );
    graph
        .add_entry(shop, "tests need `docker compose up` first")
        .unwrap();
    graph.add_entry(bank, "money is in whole cents").unwrap();
    graph
        .add_entry(MemoryTarget::Memory, "the user has two screens")
        .unwrap();
    let notes = graph.render_project_notes("d:/shop").unwrap();
    assert!(
        notes.contains("docker compose") && !notes.contains("cents"),
        "{notes}"
    );
    let block = graph.render_prompt_block().unwrap();
    assert!(
        block.contains("two screens") && !block.contains("docker"),
        "{block}"
    );
    // The same words about two projects are two notes.
    assert_eq!(
        graph
            .add_entry(bank, "tests need `docker compose up` first")
            .unwrap(),
        AddOutcome::Added
    );
    assert_eq!(
        graph
            .add_entry(shop, "tests need `docker compose up` first")
            .unwrap(),
        AddOutcome::Duplicate
    );

    graph
        .replace_entry(shop, "docker", "tests run without docker now")
        .unwrap();
    assert_eq!(
        graph.entries(shop).unwrap(),
        ["tests run without docker now"]
    );
    assert_eq!(
        graph.entries(bank).unwrap().len(),
        2,
        "another project's was changed"
    );
    graph.remove_entry(shop, "without docker").unwrap();
    assert!(graph.entries(shop).unwrap().is_empty());
}

#[test]
fn a_projects_notes_stay_short() {
    let graph = graph();
    let shop = Shelf::of_project("d:/shop");
    let mut full = Ok(AddOutcome::Added);
    for n in 0..40 {
        full = graph.add_entry(shop, &format!("note {n}: {}", "where it lives ".repeat(6)));
        if full.is_err() {
            break;
        }
    }
    assert!(
        matches!(full, Err(GraphError::BudgetExceeded { .. })),
        "{full:?}"
    );
    assert!(graph.render_project_notes("d:/shop").unwrap().len() < 2_400);
}

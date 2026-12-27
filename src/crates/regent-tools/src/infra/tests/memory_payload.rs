//! A3 (2026-10-24): about a quarter of live `memory add` calls arrived with no
//! payload at all — `{"target":"memory","action":"add"}` — because the schema
//! required only `action` + `target`. The payload is now required by shape,
//! and each error names what THIS call lacked so the retry can be right.

use super::*;

fn graph() -> GraphMemory {
    GraphMemory::new(Arc::new(Store::open_in_memory().unwrap()))
}

fn run(graph: &GraphMemory, args: Value) -> String {
    run_memory_action(graph, &args, false)
}

#[test]
fn schema_requires_content() {
    assert_eq!(
        memory_definition().parameters["required"],
        json!(["action", "target", "content"])
    );
    // The description shows a complete call, payload included (A3).
    let description = memory_definition().description;
    assert!(description.contains("memory(action='add', target='memory', content="));
}

#[test]
fn add_without_content_names_the_field() {
    let graph = graph();
    for args in [
        json!({"action": "add", "target": "memory"}),
        // Recorded live with the leading spaces: trimmed before matching.
        json!({"action": "  add", "target": "user"}),
    ] {
        let out = run(&graph, args);
        assert!(out.contains("this add call had no `content`"), "{out}");
    }
}

#[test]
fn blank_content_is_an_error() {
    let graph = graph();
    let out = run(
        &graph,
        json!({"action": "add", "target": "memory", "content": "   "}),
    );
    assert!(out.contains("error"), "{out}");
    assert!(graph.entries(MemoryTarget::Memory).unwrap().is_empty());
}

#[test]
fn remove_matches_by_content() {
    let graph = graph();
    run(
        &graph,
        json!({"action": "add", "target": "memory", "content": "uses fly.io"}),
    );
    let out = run(
        &graph,
        json!({"action": "remove", "target": "memory", "content": "fly.io"}),
    );
    assert!(out.contains("removed"), "{out}");
    assert!(graph.entries(MemoryTarget::Memory).unwrap().is_empty());
}

#[test]
fn legacy_remove_with_old_text_still_works() {
    let graph = graph();
    run(
        &graph,
        json!({"action": "add", "target": "memory", "content": "uses fly.io"}),
    );
    let out = run(
        &graph,
        json!({"action": "remove", "target": "memory", "old_text": "fly.io"}),
    );
    assert!(out.contains("removed"), "{out}");
}

#[test]
fn blank_remove_never_matches_an_entry() {
    // An empty needle is a substring of every entry: with one entry stored,
    // it would have removed it.
    let graph = graph();
    run(
        &graph,
        json!({"action": "add", "target": "memory", "content": "uses fly.io"}),
    );
    let out = run(
        &graph,
        json!({"action": "remove", "target": "memory", "content": " ", "old_text": ""}),
    );
    assert!(out.contains("remove needs `content`"), "{out}");
    assert_eq!(graph.entries(MemoryTarget::Memory).unwrap().len(), 1);
}

#[test]
fn replace_names_whichever_field_is_missing() {
    let graph = graph();
    let no_old = run(
        &graph,
        json!({"action": "replace", "target": "memory", "content": "Railway"}),
    );
    assert!(no_old.contains("had no `old_text`"), "{no_old}");
    let no_new = run(
        &graph,
        json!({"action": "replace", "target": "memory", "old_text": "fly.io"}),
    );
    assert!(no_new.contains("had no `content`"), "{no_new}");
}

#[test]
fn unknown_action_lists_valid_ones() {
    let graph = graph();
    for action in [
        "create",
        "view",
        "get",
        // An XML tool-call fragment leaked into the value, recorded live.
        "remove\n</parameter=remove>\n<parameter=target>\nmemory",
    ] {
        let out = run(&graph, json!({"action": action, "target": "memory"}));
        assert!(out.contains("unknown action"), "{action}: {out}");
        assert!(out.contains("add, replace or remove"), "{out}");
        assert!(out.contains("memory_search"), "{out}");
    }
    // No target either: the action is still what gets named.
    let out = run(&graph, json!({"action": "view"}));
    assert!(out.contains("unknown action 'view'"), "{out}");
}

#[test]
fn add_with_neither_target_nor_content_names_both() {
    // One retry should fix both, as it does for update_persona.
    let out = run(&graph(), json!({"action": "add"}));
    assert!(out.contains("had no `target`"), "{out}");
    assert!(out.contains("had no `content`"), "{out}");
}

#[test]
fn remove_falls_back_to_old_text_when_content_matches_nothing() {
    // The schema now asks for `content`; a model trained on the old shape
    // fills it with something and still names the entry in `old_text`.
    let graph = graph();
    run(
        &graph,
        json!({"action": "add", "target": "memory", "content": "uses fly.io"}),
    );
    let out = run(
        &graph,
        json!({"action": "remove", "target": "memory",
               "content": "deploy host note", "old_text": "fly.io"}),
    );
    assert!(out.contains("removed"), "{out}");
    assert!(graph.entries(MemoryTarget::Memory).unwrap().is_empty());
}

#[test]
fn a_non_string_payload_is_named_as_such() {
    let graph = graph();
    for content in [json!(["a", "b"]), json!(42)] {
        let out = run(
            &graph,
            json!({"action": "add", "target": "memory", "content": content}),
        );
        assert!(out.contains("`content` must be a string"), "{out}");
    }
    assert!(graph.entries(MemoryTarget::Memory).unwrap().is_empty());
}

#[test]
fn missing_target_names_the_field() {
    let out = run(&graph(), json!({"action": "add", "content": "x"}));
    assert!(out.contains("had no `target`"), "{out}");
}

#[test]
fn review_schema_is_add_only_and_requires_content() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    let graph = Arc::new(GraphMemory::new(Arc::clone(&store)));
    let mut catalog = ToolCatalog::new();
    register_review_memory_tools(&mut catalog, graph, store).unwrap();
    let def = catalog
        .definitions()
        .into_iter()
        .find(|d| d.name == "memory")
        .unwrap();
    assert_eq!(
        def.parameters["properties"]["action"]["enum"],
        json!(["add"])
    );
    let required = def.parameters["required"].as_array().unwrap();
    assert!(required.contains(&json!("content")), "{required:?}");
    // The reviewer sees this description, so it shows the complete call too.
    assert!(
        def.description
            .contains("memory(action='add', target='memory', content="),
        "{}",
        def.description
    );
}

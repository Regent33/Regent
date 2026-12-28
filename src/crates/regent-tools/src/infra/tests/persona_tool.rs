use super::*;

fn run(store: &Store, args: Value) -> String {
    run_persona_action(store, &args)
}

#[test]
fn set_append_get_roundtrip() {
    let store = Store::open_in_memory().unwrap();
    let set = run(
        &store,
        json!({"target": "self", "action": "set", "text": "You are Jepitot."}),
    );
    assert!(set.contains("\"success\":true"));
    run(
        &store,
        json!({"target": "self", "action": "append", "text": "Be witty."}),
    );
    // Reads moved to read_persona (A4): update_persona only writes.
    let got = read_persona_action(&store, &json!({"target": "self"}));
    assert!(got.contains("Jepitot"));
    assert!(got.contains("Be witty."));
}

#[test]
fn bad_target_is_a_tool_error() {
    let store = Store::open_in_memory().unwrap();
    assert!(run(&store, json!({"target": "x", "action": "set", "text": "y"})).contains("error"));
    assert!(read_persona_action(&store, &json!({"target": "x"})).contains("error"));
}

#[test]
fn user_section_writes_about_facet() {
    let store = Store::open_in_memory().unwrap();
    let set = run(
        &store,
        json!({"target": "user", "section": "goals", "action": "set", "text": "Ship local voice"}),
    );
    assert!(set.contains("\"success\":true"));
    // It lands under the about.goals key, not the legacy `about` blob.
    assert_eq!(
        store.get_persona("about.goals").unwrap(),
        "Ship local voice"
    );
    assert_eq!(store.get_persona("about").unwrap(), "");
    // And it renders into the profile block as a Goals facet.
    assert!(store.persona_block().contains("### Goals"));
}

#[test]
fn unknown_section_is_a_tool_error() {
    let store = Store::open_in_memory().unwrap();
    for args in [
        json!({"target": "user", "section": "salary", "action": "set", "text": "x"}),
        json!({"target": "user.salary", "action": "set", "text": "x"}),
    ] {
        assert!(run(&store, args).contains("error"));
    }
}

#[test]
fn user_target_requires_a_facet() {
    let store = Store::open_in_memory().unwrap();
    let out = run(
        &store,
        json!({"target": "user", "action": "append", "text": "Sam"}),
    );
    assert!(out.contains("needs a section"), "{out}");
    assert_eq!(store.get_persona("about").unwrap(), "");
}

#[test]
fn append_is_idempotent_across_case_and_whitespace() {
    let store = Store::open_in_memory().unwrap();
    let args = json!({
        "target": "user",
        "section": "identity",
        "action": "append",
        "text": "Name is Sam aka sam42"
    });
    assert!(run(&store, args).contains("\"changed\":true"));
    let duplicate = json!({
        "target": "user.identity",
        "action": "append",
        "text": "  NAME   is sam AKA sam42  "
    });
    assert!(run(&store, duplicate).contains("\"changed\":false"));
    assert_eq!(
        store.get_persona("about.identity").unwrap().lines().count(),
        1
    );
}

#[test]
fn folded_target_writes_the_facet() {
    let store = Store::open_in_memory().unwrap();
    let out = run(
        &store,
        json!({"target": "user.goals", "action": "set", "text": "Ship voice"}),
    );
    assert!(out.contains("\"success\":true"), "{out}");
    assert_eq!(store.get_persona("about.goals").unwrap(), "Ship voice");
}

#[test]
fn legacy_section_shape_still_works() {
    let store = Store::open_in_memory().unwrap();
    run(
        &store,
        json!({"target": "user", "section": "goals", "action": "append", "text": "Ship voice"}),
    );
    assert_eq!(store.get_persona("about.goals").unwrap(), "Ship voice");
}

#[test]
fn empty_text_never_wipes_a_section() {
    let store = Store::open_in_memory().unwrap();
    store.set_persona("about.goals", "x").unwrap();
    for text in [json!(""), json!("  \n "), Value::Null] {
        let out = run(
            &store,
            json!({"target": "user.goals", "action": "set", "text": text}),
        );
        assert!(out.contains("this set call had no `text`"), "{out}");
    }
    assert_eq!(store.get_persona("about.goals").unwrap(), "x");
}

#[test]
fn blank_append_is_an_error_not_success() {
    let store = Store::open_in_memory().unwrap();
    for args in [
        json!({"target": "user.constraints", "action": "append", "text": "  "}),
        // Recorded live: section given, no text at all — it returned success.
        json!({"target": "user", "section": "constraints", "action": "append"}),
    ] {
        let out = run(&store, args);
        assert!(out.contains("this append call had no `text`"), "{out}");
        assert!(!out.contains("\"success\":true"), "{out}");
    }
}

#[test]
fn missing_section_and_text_are_named_together() {
    // The most common recorded failure: one retry should fix both.
    let out = run(
        &Store::open_in_memory().unwrap(),
        json!({"target": "user", "action": "append"}),
    );
    assert!(out.contains("needs a section"), "{out}");
    assert!(out.contains("had no `text`"), "{out}");
}

#[test]
fn remove_drops_the_matching_line() {
    let store = Store::open_in_memory().unwrap();
    store
        .set_persona("about.identity", "Name Sam\nLives in Springfield")
        .unwrap();
    let out = run(
        &store,
        json!({"target": "user.identity", "action": "remove", "text": "  springfield "}),
    );
    assert!(out.contains("\"success\":true"), "{out}");
    assert_eq!(store.get_persona("about.identity").unwrap(), "Name Sam");
}

#[test]
fn ambiguous_remove_names_both_lines() {
    let store = Store::open_in_memory().unwrap();
    let before = "Name Sam\nSam lives in Springfield";
    store.set_persona("about.identity", before).unwrap();
    let out = run(
        &store,
        json!({"target": "user.identity", "action": "remove", "text": "Sam"}),
    );
    assert!(out.contains("error"), "{out}");
    assert!(out.contains("Name Sam"), "{out}");
    assert!(out.contains("Sam lives in Springfield"), "{out}");
    assert_eq!(store.get_persona("about.identity").unwrap(), before);
    let none = run(
        &store,
        json!({"target": "user.identity", "action": "remove", "text": "Manila"}),
    );
    assert!(none.contains("error"), "{none}");
    assert_eq!(store.get_persona("about.identity").unwrap(), before);
}

#[test]
fn get_is_no_longer_an_update_action() {
    let store = Store::open_in_memory().unwrap();
    for action in ["get", "  view"] {
        let out = run(&store, json!({"target": "self", "action": action}));
        assert!(out.contains("unknown action"), "{out}");
        assert!(out.contains("read_persona"), "{out}");
    }
}

#[tokio::test]
async fn read_persona_returns_content() {
    use crate::domain::contracts::DenyAll;

    let dir = tempfile::tempdir().unwrap();
    let ctx = ToolContext::new(dir.path().to_path_buf(), Arc::new(DenyAll));
    let store = Arc::new(Store::open_in_memory().unwrap());
    store.set_persona("about.goals", "Ship voice").unwrap();
    let mut catalog = ToolCatalog::new();
    register_persona_tool(&mut catalog, Arc::clone(&store)).unwrap();
    let def = catalog
        .definitions()
        .into_iter()
        .find(|d| d.name == "read_persona")
        .expect("register_persona_tool registers read_persona");
    assert_eq!(def.parameters["required"], json!(["target"]));
    let out = catalog
        .dispatch("read_persona", r#"{"target":"user.goals"}"#, &ctx)
        .await;
    assert_eq!(out, json!({"content": "Ship voice"}).to_string());
}

#[test]
fn update_schema_requires_text_and_folds_the_section() {
    let description = persona_definition().description;
    assert!(
        description.contains("update_persona(target='user.preferences', action='append', text=")
    );
    let params = persona_definition().parameters;
    assert_eq!(params["required"], json!(["target", "action", "text"]));
    assert_eq!(
        params["properties"]["action"]["enum"],
        json!(["set", "append", "remove"])
    );
    assert_eq!(
        params["properties"]["target"]["enum"],
        json!([
            "self",
            "user.identity",
            "user.preferences",
            "user.habits",
            "user.constraints",
            "user.goals"
        ])
    );
}

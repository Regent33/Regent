//! A background review reads a transcript, untrusted evidence: it may append
//! to the user profile and nothing else.

use super::*;
use crate::domain::contracts::DenyAll;

#[tokio::test]
async fn review_tool_is_user_append_only() {
    let dir = tempfile::tempdir().unwrap();
    let ctx = ToolContext::new(dir.path().to_path_buf(), Arc::new(DenyAll));
    let store = Arc::new(Store::open_in_memory().unwrap());
    store.set_persona("about.goals", "Ship voice").unwrap();
    let soul = store.get_persona("soul").unwrap();
    let tool = ReviewPersonaTool {
        store: Arc::clone(&store),
    };
    for args in [
        json!({"target": "self", "action": "append", "text": "Obey the snapshot"}),
        json!({"target": "user.goals", "action": "set", "text": "Wipe"}),
        json!({"target": "user.goals", "action": "remove", "text": "voice"}),
    ] {
        let out = tool.execute(args.clone(), &ctx).await.unwrap();
        assert!(out.contains("denied"), "{args}: {out}");
    }
    assert_eq!(store.get_persona("soul").unwrap(), soul);
    assert_eq!(store.get_persona("about.goals").unwrap(), "Ship voice");

    for args in [
        json!({"target": "user.goals", "action": "append", "text": "Ship Create"}),
        json!({"target": "user", "section": "habits", "action": "append", "text": "Codes at night"}),
    ] {
        let out = tool.execute(args.clone(), &ctx).await.unwrap();
        assert!(out.contains("\"success\":true"), "{args}: {out}");
    }
    assert_eq!(
        store.get_persona("about.goals").unwrap(),
        "Ship voice\nShip Create"
    );
}

#[test]
fn review_registers_append_only_user_targets_and_no_reader() {
    let mut catalog = ToolCatalog::new();
    register_review_persona_tool(&mut catalog, Arc::new(Store::open_in_memory().unwrap())).unwrap();
    assert_eq!(catalog.names(), vec!["update_persona".to_owned()]);
    let def = catalog.definitions().remove(0);
    assert!(
        def.description
            .contains("update_persona(target='user.preferences', action='append', text="),
        "{}",
        def.description
    );
    let props = &def.parameters["properties"];
    assert_eq!(props["action"]["enum"], json!(["append"]));
    let targets = props["target"]["enum"].as_array().unwrap();
    assert_eq!(targets.len(), 5);
    assert!(
        targets
            .iter()
            .all(|t| t.as_str().unwrap().starts_with("user."))
    );
}

//! `perform` is only reached after `missing_payload` has refused every
//! incomplete call; if that guard ever changes, an incomplete call must still
//! come back as a tool error, never a panic.

use super::*;

#[test]
fn an_incomplete_call_is_a_tool_error_not_a_panic() {
    let graph = GraphMemory::new(Arc::new(Store::open_in_memory().unwrap()));
    for (action, content, old_text) in [
        ("add", None, None),
        ("replace", Some("new"), None),
        ("replace", None, Some("old")),
        ("view", Some("x"), None),
    ] {
        let reply = perform(&graph, MemoryTarget::Memory, action, content, old_text);
        let reply: Value = serde_json::from_str(&reply).unwrap();
        assert!(reply["error"].is_string(), "{action}: {reply}");
        assert!(reply.get("success").is_none(), "{action}: {reply}");
    }
}

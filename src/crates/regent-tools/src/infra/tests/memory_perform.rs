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
        let reply = perform(
            &graph,
            MemoryTarget::Memory.into(),
            action,
            content,
            old_text,
        );
        let reply: Value = serde_json::from_str(&reply).unwrap();
        assert!(reply["error"].is_string(), "{action}: {reply}");
        assert!(reply.get("success").is_none(), "{action}: {reply}");
    }
}

/// The model can't write into another project's notes, and a chat from outside
/// not into any.
#[tokio::test]
async fn a_project_note_belongs_to_the_sessions_own_folder() {
    use crate::domain::contracts::{DenyAll, ToolExecutor};
    let store = Arc::new(Store::open_in_memory().unwrap());
    let graph = Arc::new(GraphMemory::new(store));
    let tool = MemoryTool {
        graph: Arc::clone(&graph),
    };
    let dir = tempfile::tempdir().unwrap();
    let ctx = ToolContext::new(dir.path().to_path_buf(), Arc::new(DenyAll));
    let args =
        json!({"action": "add", "target": "project", "content": "Port 4870", "folder": "d:/bank"});
    let said = tool.execute(args.clone(), &ctx).await.unwrap();
    assert!(said.contains("saved"), "{said}");
    assert_eq!(graph.render_project_notes("d:/bank").unwrap(), "");
    let own = crate::infra::project::name_of(dir.path());
    assert!(
        graph
            .render_project_notes(&own)
            .unwrap()
            .contains("Port 4870")
    );
    let said = tool.execute(args, &ctx.untrusted()).await.unwrap();
    assert!(said.contains("error"), "{said}");
}

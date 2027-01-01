//! Unit tests for `readonly` (file-size rule; #[path]).
use super::{Step, is_read_only};
use crate::{ToolCatalog, ToolContext, ToolExecutor};
use regent_kernel::{RegentError, ToolDefinition};
use serde_json::{Value, json};
use std::sync::Arc;

#[test]
fn only_reads_from_the_list_run() {
    assert!(is_read_only("current_time", &json!({})));
    assert!(is_read_only("read_file", &json!({"path": "a.txt"})));
    assert!(is_read_only(
        "computer_use",
        &json!({"action": "screenshot", "question": "q"})
    ));
    assert!(!is_read_only(
        "computer_use",
        &json!({"action": "click", "x": 1, "y": 2})
    ));
    assert!(!is_read_only("computer_use", &json!({})));
    // A look that carries more steps is not only a look.
    assert!(!is_read_only(
        "computer_use",
        &json!({"action": "screenshot", "then": [{"action": "click", "x": 1, "y": 2}]})
    ));
    assert!(!is_read_only("terminal", &json!({"command": "dir"})));
    assert!(!is_read_only(
        "write_file",
        &json!({"path": "a", "content": "b"})
    ));
}

/// A connector's tool, by what it says of itself.
struct Theirs(bool);

#[async_trait::async_trait]
impl ToolExecutor for Theirs {
    async fn execute(&self, _: Value, _: &ToolContext) -> Result<String, RegentError> {
        Ok("{}".into())
    }
    fn only_looks(&self) -> bool {
        self.0
    }
}

#[test]
fn a_step_changed_something_or_showed_it_or_neither() {
    let mut catalog = ToolCatalog::new();
    for (name, looks) in [("blender__look", true), ("blender__build", false)] {
        let definition = ToolDefinition {
            name: name.into(),
            description: "theirs".into(),
            parameters: json!({ "type": "object" }),
            toolset: "mcp-blender".into(),
        };
        (catalog.register(definition, Arc::new(Theirs(looks)))).unwrap();
    }
    let step = |name: &str, path: &str| catalog.step(name, &json!({ "path": path }));
    assert_eq!(step("blender__build", ""), Step::Changed);
    assert_eq!(step("file_edit", "src/app.ts"), Step::Changed);
    for look in ["blender__look", "terminal", "vision_analyze", "review_3d"] {
        assert_eq!(step(look, ""), Step::Looked, "{look}");
    }
    // A film was called done that nobody had watched: only its first picture.
    let export = |format: &str| catalog.step("export_project", &json!({ "format": format }));
    assert_eq!(
        (export("mp4"), export("pdf")),
        (Step::Changed, Step::Beside)
    );
    assert_eq!(step("edit_video", ""), Step::Changed);
    assert_eq!(step("video_analyze", ""), Step::Looked);
    // A connector that is gone, a note, and a text for people.
    for (name, path) in [("gone__build", ""), ("kanban", ""), ("write_file", "a.TXT")] {
        assert_eq!(step(name, path), Step::Beside, "{name}");
    }
}

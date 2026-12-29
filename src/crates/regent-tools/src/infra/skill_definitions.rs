//! The JSON schemas the model sees for the skill tools. Split from
//! `skill_tools.rs` (file-size rule); same module tree via #[path].

use regent_kernel::ToolDefinition;
use serde_json::json;

pub(super) fn list_definition() -> ToolDefinition {
    ToolDefinition {
        name: "skills_list".into(),
        description: "List available skills (name + description). Load a matching one with \
                      skill_view before doing the task it covers."
            .into(),
        parameters: json!({"type": "object", "properties": {}}),
        toolset: "skills".into(),
    }
}

pub(super) fn view_definition() -> ToolDefinition {
    ToolDefinition {
        name: "skill_view".into(),
        description: "Load a skill's full instructions (read it completely), or one of its \
                      reference files via path."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "name": {"type": "string"},
                "path": {"type": "string", "description": "Optional reference file inside the skill."}
            },
            "required": ["name"]
        }),
        toolset: "skills".into(),
    }
}

pub(super) fn manage_definition() -> ToolDefinition {
    ToolDefinition {
        name: "skill_manage".into(),
        description: "Maintain the skill library: create (name, description ≤60 chars ending \
                      with a period, body), patch (old_text→new_text, unique match), or archive. \
                      Prefer patching an existing skill over creating a narrow new one."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "action": {"type": "string", "enum": ["create", "patch", "archive"]},
                "name": {"type": "string"},
                "description": {"type": "string"},
                "body": {"type": "string"},
                "old_text": {"type": "string"},
                "new_text": {"type": "string"}
            },
            "required": ["action", "name"]
        }),
        toolset: "skills".into(),
    }
}

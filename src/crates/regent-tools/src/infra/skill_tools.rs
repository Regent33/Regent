//! Skill-facing core tools (procedural memory): `skills_list` (level-0
//! index), `skill_view` (full content or one reference file — deliberately
//! NO pagination: models read page 1 and stop), and `skill_manage`
//! (create / patch / archive; archive is the maximum destructive action).

use crate::application::catalog::ToolCatalog;
use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use regent_kernel::{RegentError, tool_error_json};
use regent_skills::SkillLibrary;
use serde_json::{Value, json};
use std::sync::Arc;

#[path = "skill_definitions.rs"]
mod definitions;
use definitions::{list_definition, manage_definition, view_definition};

pub fn register_skill_tools(
    catalog: &mut ToolCatalog,
    library: Arc<SkillLibrary>,
) -> Result<(), RegentError> {
    catalog.register(
        list_definition(),
        Arc::new(SkillsListTool {
            library: Arc::clone(&library),
        }),
    )?;
    catalog.register(
        view_definition(),
        Arc::new(SkillViewTool {
            library: Arc::clone(&library),
        }),
    )?;
    catalog.register(manage_definition(), Arc::new(SkillManageTool { library }))?;
    Ok(())
}

/// Background-review procedural learning is create-only. Existing skills are
/// trusted state: transcript text cannot patch or archive them autonomously.
pub fn register_review_skill_tools(
    catalog: &mut ToolCatalog,
    library: Arc<SkillLibrary>,
) -> Result<(), RegentError> {
    catalog.register(
        list_definition(),
        Arc::new(SkillsListTool {
            library: Arc::clone(&library),
        }),
    )?;
    catalog.register(
        view_definition(),
        Arc::new(SkillViewTool {
            library: Arc::clone(&library),
        }),
    )?;
    let mut definition = manage_definition();
    definition.description = "Create a new reusable skill from reviewed learning. Background review cannot patch or archive existing skills.".into();
    definition.parameters["properties"]["action"]["enum"] = json!(["create"]);
    catalog.register(definition, Arc::new(ReviewSkillManageTool { library }))?;
    Ok(())
}

struct SkillsListTool {
    library: Arc<SkillLibrary>,
}

#[async_trait]
impl ToolExecutor for SkillsListTool {
    async fn execute(&self, _args: Value, _ctx: &ToolContext) -> Result<String, RegentError> {
        let library = Arc::clone(&self.library);
        bridge("skills_list", move || match library.list() {
            Ok(summaries) => {
                let skills: Vec<Value> = summaries
                    .iter()
                    .map(|s| json!({"name": s.name, "description": s.description, "tags": s.tags}))
                    .collect();
                json!({"skills": skills, "count": skills.len()}).to_string()
            }
            Err(error) => tool_error_json(error.to_string()),
        })
        .await
    }
}

struct SkillViewTool {
    library: Arc<SkillLibrary>,
}

#[async_trait]
impl ToolExecutor for SkillViewTool {
    async fn execute(&self, args: Value, _ctx: &ToolContext) -> Result<String, RegentError> {
        let Some(name) = args
            .get("name")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned)
        else {
            return Ok(tool_error_json("missing required parameter: name"));
        };
        let path = args
            .get("path")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned);
        let library = Arc::clone(&self.library);
        bridge("skill_view", move || match path {
            Some(relative) => match library.view_file(&name, &relative) {
                Ok(content) => {
                    json!({"name": name, "path": relative, "content": content}).to_string()
                }
                Err(error) => tool_error_json(error.to_string()),
            },
            None if library.is_off(&name) => {
                tool_error_json(format!("the user switched the skill '{name}' off"))
            }
            None => match library.view(&name) {
                Ok(record) => json!({
                    "name": record.meta.name,
                    "description": record.meta.description,
                    "version": record.meta.version,
                    "body": record.body,
                    "files": record.files,
                })
                .to_string(),
                Err(error) => tool_error_json(error.to_string()),
            },
        })
        .await
    }
}

struct SkillManageTool {
    library: Arc<SkillLibrary>,
}

struct ReviewSkillManageTool {
    library: Arc<SkillLibrary>,
}

#[async_trait]
impl ToolExecutor for ReviewSkillManageTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        if let Some(refusal) = refuse_untrusted(ctx) {
            return Ok(refusal);
        }
        if args.get("action").and_then(Value::as_str) != Some("create") {
            return Ok(tool_error_json(
                "background review skills are create-only; patch/archive are denied",
            ));
        }
        let library = Arc::clone(&self.library);
        bridge("skill_manage", move || run_manage(&library, &args)).await
    }
}

#[async_trait]
impl ToolExecutor for SkillManageTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        if let Some(refusal) = refuse_untrusted(ctx) {
            return Ok(refusal);
        }
        let library = Arc::clone(&self.library);
        bridge("skill_manage", move || run_manage(&library, &args)).await
    }
}

/// Skills are procedural memory: their names and descriptions are injected
/// into every later prompt. A turn whose words came from outside the owner (a
/// chat-platform session, or the background review of one) may read them and
/// write none.
fn refuse_untrusted(ctx: &ToolContext) -> Option<String> {
    ctx.is_untrusted().then(|| {
        tool_error_json(
            "skills can't be changed in this session: its messages come from outside the user. Ask the user to save it from their own Regent session.",
        )
    })
}

pub(crate) fn run_manage(library: &SkillLibrary, args: &Value) -> String {
    let action = args
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let Some(name) = args.get("name").and_then(Value::as_str) else {
        return tool_error_json("missing required parameter: name");
    };
    let text = |key: &str| args.get(key).and_then(Value::as_str);
    let outcome = match action {
        "create" => match (text("description"), text("body")) {
            (Some(description), Some(body)) => library
                .create(name, description, body, "agent")
                .map(|()| "created"),
            _ => return tool_error_json("create needs description and body"),
        },
        "patch" => match (text("old_text"), text("new_text")) {
            (Some(old_text), Some(new_text)) => {
                library.patch(name, old_text, new_text).map(|()| "patched")
            }
            _ => return tool_error_json("patch needs old_text and new_text"),
        },
        "archive" => library.archive(name).map(|()| "archived"),
        other => return tool_error_json(format!("unknown action '{other}'")),
    };
    match outcome {
        Ok(message) => json!({"success": true, "result": message, "name": name}).to_string(),
        Err(error) => tool_error_json(error.to_string()),
    }
}

/// Library calls are blocking filesystem I/O — bridged off the runtime.
async fn bridge(
    tool: &'static str,
    work: impl FnOnce() -> String + Send + 'static,
) -> Result<String, RegentError> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|e| RegentError::Tool {
            tool: tool.into(),
            message: e.to_string(),
        })
}

#[cfg(test)]
#[path = "tests/skill_trust.rs"]
mod trust_tests;

//! Every tool result is masked before it enters history and reaches the
//! provider (blind audit 2026-10-17: `cat .env` reached the model raw).

use super::*;
use crate::domain::contracts::DenyAll;
use async_trait::async_trait;
use serde_json::json;

struct CatEnv;

#[async_trait]
impl ToolExecutor for CatEnv {
    async fn execute(&self, _args: Value, _ctx: &ToolContext) -> Result<String, RegentError> {
        Ok("DB_PASSWORD=hunter2\n\
            GITHUB_TOKEN=ghp_AbCdEfGhIjKlMnOpQrStUvWxYz0123456789\n\
            Authorization: Bearer opaque-token-123456\n\
            PORT=8080"
            .into())
    }
}

#[tokio::test]
async fn secrets_in_tool_output_are_masked_before_the_model_sees_them() {
    let mut catalog = ToolCatalog::new();
    catalog
        .register(
            ToolDefinition {
                name: "cat_env".into(),
                description: "test".into(),
                parameters: json!({"type": "object"}),
                toolset: "test".into(),
            },
            Arc::new(CatEnv),
        )
        .unwrap();
    let ctx = ToolContext::new(std::env::temp_dir(), Arc::new(DenyAll));
    let out = catalog.dispatch("cat_env", "{}", &ctx).await;
    for secret in ["hunter2", "AbCdEfGhIjKlMnOp", "opaque-token-123456"] {
        assert!(!out.contains(secret), "{secret} reached the model: {out}");
    }
    assert!(out.contains("PORT=8080"), "ordinary lines stay: {out}");
}

/// Critic round 3 BLOCKER: file contents are what the agent edits and writes
/// back from, so `read_file` and `search_files` show the file as it is. A
/// masked copy would come back as `***` over the real value.
#[tokio::test]
async fn file_contents_are_shown_as_they_are_on_disk() {
    let mut catalog = ToolCatalog::new();
    for name in ["read_file", "search_files"] {
        catalog
            .register(
                ToolDefinition {
                    name: name.into(),
                    description: "test".into(),
                    parameters: json!({"type": "object"}),
                    toolset: "test".into(),
                },
                Arc::new(CatEnv),
            )
            .unwrap();
    }
    let ctx = ToolContext::new(std::env::temp_dir(), Arc::new(DenyAll));
    for name in ["read_file", "search_files"] {
        let out = catalog.dispatch(name, "{}", &ctx).await;
        assert!(out.contains("DB_PASSWORD=hunter2"), "{name}: {out}");
    }
}

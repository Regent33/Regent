//! A masked secret is never written back over the real one (critic round 3
//! BLOCKER). Every write path refuses `NAME=***`-shaped content; the file on
//! disk is left as it was.

use super::*;
use crate::domain::contracts::DenyAll;
use crate::infra::apply_patch::ApplyPatchTool;
use crate::infra::file_edit::FileEditTool;
use serde_json::json;
use std::sync::Arc;

#[tokio::test]
async fn no_write_path_puts_a_masked_secret_on_disk() {
    let dir = tempfile::tempdir().unwrap();
    let env = dir.path().join(".env");
    std::fs::write(&env, "DB_PASSWORD=hunter2\nPORT=8080\n").unwrap();
    let ctx = ToolContext::new(dir.path().to_path_buf(), Arc::new(DenyAll));

    let write = WriteFileTool
        .execute(
            json!({"path": ".env", "content": "DB_PASSWORD=***\nPORT=9000\n"}),
            &ctx,
        )
        .await
        .unwrap();
    let edit = FileEditTool
        .execute(
            json!({"path": ".env", "old_string": "PORT=8080", "new_string": "PORT=9000\nAPI_KEY=***"}),
            &ctx,
        )
        .await
        .unwrap();
    let patch = ApplyPatchTool
        .execute(
            json!({"patch": "*** Begin Patch\n*** Update File: .env\n@@\n-PORT=8080\n+TOKEN=***\n*** End Patch"}),
            &ctx,
        )
        .await
        .unwrap();
    for out in [write, edit, patch] {
        assert!(out.contains("masked secret"), "{out}");
    }
    assert_eq!(
        std::fs::read_to_string(&env).unwrap(),
        "DB_PASSWORD=hunter2\nPORT=8080\n",
        "the real secret is untouched"
    );
}

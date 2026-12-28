//! What a program connected over MCP can and can't do.

use super::*;
use serde_json::json;

fn offered(disabled: &[String]) -> ToolCatalog {
    let mut catalog = core_catalog_from_env().unwrap();
    withhold(&mut catalog, disabled);
    catalog
}

#[test]
fn a_client_gets_no_screen_camera_or_apps_nor_what_the_owner_switched_off() {
    let names = offered(&["web_fetch".to_owned()]).names();
    for name in NOT_OFFERED.into_iter().chain(["web_fetch"]) {
        assert!(!names.iter().any(|tool| tool == name), "{name}");
    }
    assert!(names.iter().any(|tool| tool == "read_file"), "{names:?}");
}

#[tokio::test]
async fn a_client_reads_its_own_folder_and_runs_nothing_on_this_computer() {
    let (folder, outside) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let (mine, owners) = (folder.path().join("a.txt"), outside.path().join("b.txt"));
    std::fs::write(&mine, "in the folder").unwrap();
    std::fs::write(&owners, "the owner's words").unwrap();
    let catalog = offered(&[]);
    let ctx = client_context(folder.path().to_owned());
    let read = async |path: &std::path::Path| {
        let args = json!({"path": path.to_string_lossy()}).to_string();
        catalog.dispatch("read_file", &args, &ctx).await
    };

    assert!(read(&mine).await.contains("in the folder"));
    let refused = read(&owners).await;
    assert!(refused.contains("outside this session"), "{refused}");
    let args = json!({"command": "echo hello"}).to_string();
    let shell = catalog.dispatch("terminal", &args, &ctx).await;
    assert!(shell.contains("unavailable"), "{shell}");
}

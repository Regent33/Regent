//! Unit tests for `create_ops`: what an export tells the page, and who it
//! tells it about. No browser is needed (the HTML export does not open one).

use super::run_export;
use regent_media::application::export_project::ProjectExport;
use regent_media::application::project::write;
use serde_json::Value;
use std::path::Path;

const MOCKUP: &str = r#"{"kind":"mockup","width":640,"height":360}"#;

fn project(root: &Path, slug: &str) {
    let page = format!("<section data-screen=\"A\">{slug}</section>");
    write(root, Some(slug), slug, &page, MOCKUP, &[]).unwrap();
}

async fn export_events(root: &Path, slugs: &[(&str, &str)]) -> Vec<Value> {
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<String>();
    let [(sa, ja), (sb, jb)] = *slugs else {
        panic!("two exports")
    };
    let what = || ProjectExport::parse("html", None, None);
    tokio::join!(
        run_export(root, sa, ja, what(), tx.clone()),
        run_export(root, sb, jb, what(), tx.clone())
    );
    drop(tx);
    let mut events = Vec::new();
    while let Some(line) = rx.recv().await {
        events.push(serde_json::from_str::<Value>(&line).unwrap());
    }
    events
}

#[tokio::test]
async fn rpc_export_progress_is_tagged_with_its_slug() {
    let home = tempfile::tempdir().unwrap();
    project(home.path(), "alpha");
    project(home.path(), "beta");
    let events = export_events(home.path(), &[("alpha", "job-1"), ("beta", "job-2")]).await;

    for (slug, job) in [("alpha", "job-1"), ("beta", "job-2")] {
        let mine: Vec<&Value> = events
            .iter()
            .filter(|e| e["params"]["job"] == job)
            .collect();
        assert!(
            mine.iter().all(|e| e["params"]["slug"] == slug),
            "{slug}: {mine:?}"
        );
        let methods: Vec<&str> = mine.iter().map(|e| e["method"].as_str().unwrap()).collect();
        assert_eq!(
            methods,
            [
                "create.export.progress",
                "create.export.progress",
                "create.export.done"
            ],
            "{slug}"
        );
        let done = mine.last().unwrap();
        let file = done["params"]["paths"][0].as_str().unwrap();
        assert!(file.contains(slug) && file.ends_with(".html"), "{file}");
        assert!(done["params"].get("error").is_none());
        let fractions: Vec<f64> = mine
            .iter()
            .filter_map(|e| e["params"]["fraction"].as_f64())
            .collect();
        assert_eq!(fractions, [0.0, 1.0]);
    }
    // Nothing crossed: no event names a project it did not export.
    assert!(events.iter().all(|e| {
        let (slug, job) = (&e["params"]["slug"], &e["params"]["job"]);
        (slug == "alpha" && job == "job-1") || (slug == "beta" && job == "job-2")
    }));
}

#[tokio::test]
async fn a_failed_export_says_why_on_its_own_job() {
    let home = tempfile::tempdir().unwrap();
    project(home.path(), "gamma");
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<String>();
    // A mockup has no video; a missing project is named; a bad format never starts.
    let video = ProjectExport::parse("mp4", None, None);
    run_export(home.path(), "gamma", "job-7", video, tx.clone()).await;
    run_export(
        home.path(),
        "missing",
        "job-8",
        ProjectExport::parse("pdf", None, None),
        tx.clone(),
    )
    .await;
    drop(tx);
    let mut done = Vec::new();
    while let Some(line) = rx.recv().await {
        let v: Value = serde_json::from_str(&line).unwrap();
        if v["method"] == "create.export.done" {
            done.push(v["params"].clone());
        }
    }
    assert_eq!(done.len(), 2);
    assert!(
        done[0]["error"]
            .as_str()
            .unwrap()
            .contains("use PNG or PDF"),
        "{done:?}"
    );
    assert_eq!(done[0]["job"], "job-7");
    assert!(
        done[1]["error"].as_str().unwrap().contains("missing"),
        "{done:?}"
    );
    assert!(done.iter().all(|d| d.get("paths").is_none()));
}

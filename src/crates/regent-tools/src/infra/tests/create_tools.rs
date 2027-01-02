//! The Create tools: argument checks, the result shape, rollback and the
//! preview preset. The engine itself is tested in `regent-media`. Tests that
//! need a browser (or ffmpeg) skip when the machine has none.

use super::export_tool::ExportProjectTool;
use super::project_tool::CreateProjectTool;
use crate::domain::contracts::{ApprovalDecision, ApprovalHandler, ToolExecutor};
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use regent_media::infra::browser::discover_browser;
use regent_media::resolve_ffmpeg;
use serde_json::{Value, json};
use std::sync::Arc;

struct Yes;

#[async_trait]
impl ApprovalHandler for Yes {
    async fn request(&self, _: &str, _: &str, _: &str) -> ApprovalDecision {
        ApprovalDecision::Approve
    }
}

fn session() -> (tempfile::TempDir, ToolContext) {
    let home = tempfile::tempdir().unwrap();
    let artifacts = home.path().join("artifacts");
    std::fs::create_dir_all(&artifacts).unwrap();
    let ctx =
        ToolContext::new(home.path().to_path_buf(), Arc::new(Yes)).with_artifacts_dir(artifacts);
    (home, ctx)
}

async fn call(tool: &dyn ToolExecutor, args: Value, ctx: &ToolContext) -> String {
    tool.execute(args, ctx).await.unwrap()
}

fn json_of(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|e| panic!("{e}: {text}"))
}

fn browser() -> bool {
    let found = discover_browser().is_ok();
    if !found {
        eprintln!("skipped: no Chrome/Edge/Chromium found");
    }
    found
}

fn motion(extra: Value) -> Value {
    let mut args = json!({
        "title": "Logo sting",
        "kind": "motion",
        "html": "<!doctype html><body style=\"background:#123\"><h1>hi</h1>",
        "composition": {"width": 320, "height": 180, "fps": 10, "duration_s": 3},
    });
    args.as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    args
}

#[tokio::test(flavor = "multi_thread")]
async fn create_project_result_starts_with_the_slug() {
    if !browser() {
        return;
    }
    let (home, ctx) = session();
    let text = call(&CreateProjectTool, motion(json!({})), &ctx).await;
    assert!(text.starts_with(r#"{"slug":"logo-sting","#), "{text}");
    let v = json_of(&text);
    assert_eq!(v["version"], json!(1));
    assert!(v.get("page_errors").is_none(), "{v}");
    let poster = std::path::PathBuf::from(v["poster"].as_str().unwrap());
    assert!(poster.is_file() && poster.starts_with(home.path()));
    // A truncated summary still carries the slug.
    assert!(text[..40].contains("logo-sting"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_page_that_throws_fails_the_call_and_the_last_version_stays() {
    if !browser() {
        return;
    }
    let (_home, ctx) = session();
    let first = json_of(&call(&CreateProjectTool, motion(json!({})), &ctx).await);
    let slug = first["slug"].as_str().unwrap();
    let bad = motion(json!({
        "slug": slug,
        "html": "<body><script>throw new Error('boom here')</script>",
    }));
    let v = json_of(&call(&CreateProjectTool, bad, &ctx).await);
    let message = v["error"].as_str().unwrap();
    assert!(
        message.contains("boom here") && message.contains("previous version"),
        "{v}"
    );
    let dir = std::path::PathBuf::from(first["dir"].as_str().unwrap());
    let html = std::fs::read_to_string(dir.join("index.html")).unwrap();
    assert!(
        html.contains("<h1>hi</h1>"),
        "the working page is still there"
    );
    // A brand-new project that throws leaves nothing behind.
    let fresh = motion(json!({"title": "Never", "html": "<script>throw new Error('x')</script>"}));
    assert!(json_of(&call(&CreateProjectTool, fresh, &ctx).await)["error"].is_string());
    assert!(!dir.parent().unwrap().join("never").exists());
}

#[tokio::test]
async fn bad_input_is_named_before_anything_is_written() {
    let (home, ctx) = session();
    let cases = [
        (
            motion(json!({"composition": "{not json"})),
            "not valid JSON",
        ),
        (
            motion(json!({"composition": {"kind": "mockup", "width": 320, "height": 180}})),
            "make them match",
        ),
        (
            motion(
                json!({"composition": {"width": 321, "height": 180, "fps": 10, "duration_s": 3}}),
            ),
            "even",
        ),
        (
            motion(json!({"kind": "mockup", "composition": {"width": 320, "height": 180}})),
            "data-screen",
        ),
        (
            motion(json!({"assets": [{"path": "../x.png", "base64": "AAAA"}]})),
            "asset",
        ),
        (
            motion(json!({"assets": [{"path": "assets/x.png", "base64": "***"}]})),
            "base64",
        ),
        (
            motion(json!({"surprise": 1})),
            "invalid create_project arguments",
        ),
    ];
    for (args, expect) in cases {
        let v = json_of(&call(&CreateProjectTool, args, &ctx).await);
        assert!(
            v["error"].as_str().is_some_and(|e| e.contains(expect)),
            "{expect}: {v}"
        );
    }
    assert!(
        !home.path().join("artifacts/create").exists(),
        "nothing was written"
    );
}

#[tokio::test]
async fn export_project_names_an_unknown_project_and_format() {
    let (_home, ctx) = session();
    let v = json_of(
        &call(
            &ExportProjectTool,
            json!({"slug": "nope", "format": "pdf"}),
            &ctx,
        )
        .await,
    );
    assert!(v["error"].as_str().unwrap().contains("nope"), "{v}");
    let v = json_of(
        &call(
            &ExportProjectTool,
            json!({"slug": "nope", "format": "exe"}),
            &ctx,
        )
        .await,
    );
    assert!(
        v["error"].as_str().unwrap().contains("must be one of"),
        "{v}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn export_project_preview_preset_is_small() {
    if !browser() || resolve_ffmpeg().is_none() {
        eprintln!("skipped: needs a browser and ffmpeg");
        return;
    }
    let (_home, ctx) = session();
    let wide = motion(json!({
        "composition": {"width": 1920, "height": 1080, "fps": 60, "duration_s": 8},
    }));
    let made = json_of(&call(&CreateProjectTool, wide, &ctx).await);
    let slug = made["slug"].as_str().unwrap();
    let ask = json!({"slug": slug, "format": "mp4", "preset": "preview"});
    let v = json_of(&call(&ExportProjectTool, ask, &ctx).await);
    assert_eq!(v["paths"].as_array().map(Vec::len), Some(1), "{v}");
    let p = &v["probe"];
    assert!(
        p["width"]
            .as_u64()
            .unwrap()
            .max(p["height"].as_u64().unwrap())
            <= 1280,
        "{v}"
    );
    // The whole 8 s, in no more frames than 5 s at 30 fps.
    assert_eq!(
        (p["fps"].as_f64(), p["frames"].as_u64()),
        (Some(18.0), Some(144)),
        "{v}"
    );
}

#[test]
fn the_create_tools_register_in_the_media_toolset() {
    let mut catalog = crate::application::catalog::ToolCatalog::default();
    super::register_create_tools(&mut catalog).unwrap();
    let defs = catalog.definitions();
    let names: Vec<_> = defs.iter().map(|d| d.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "create_project",
            "export_project",
            "find_sounds",
            "setup_sounds"
        ]
    );
    assert!(defs.iter().all(|d| d.toolset == "media"));
}

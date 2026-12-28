//! Assets by path (`from`): copied through the same jail as `read_file`. A
//! path outside it, or a chat platform naming the owner's files, is refused
//! before anything is written.

use super::project_tool::CreateProjectTool;
use crate::domain::contracts::{DenyAll, ToolExecutor};
use crate::domain::entities::{CHAT_ARTIFACTS, ToolContext};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn args(from: &str) -> Value {
    json!({
        "title": "Clips", "kind": "motion", "html": "<!doctype html><p>hi</p>",
        "composition": {"width": 320, "height": 180, "fps": 10, "duration_s": 1},
        "assets": [{"path": "assets/logo.png", "from": from}],
    })
}

async fn call(ctx: &ToolContext, args: Value) -> Value {
    let text = CreateProjectTool.execute(args, ctx).await.unwrap();
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{e}: {text}"))
}

/// A session jailed to `home/work`, its artifacts in `home/artifacts`.
fn jailed(home: &Path) -> (PathBuf, ToolContext) {
    let work = home.join("work");
    std::fs::create_dir_all(&work).unwrap();
    let ctx = ToolContext::new_sandboxed(work.clone(), work.clone(), Arc::new(DenyAll))
        .with_artifacts_dir(home.join("artifacts"));
    (work, ctx)
}

#[tokio::test(flavor = "multi_thread")]
async fn an_asset_from_a_path_is_copied_through_the_jail() {
    let home = tempfile::tempdir().unwrap();
    let (work, ctx) = jailed(home.path());
    std::fs::write(work.join("logo.png"), [1u8, 2, 3, 4]).unwrap();
    let v = call(&ctx, args("logo.png")).await;
    assert_eq!(v["slug"], "clips", "{v}");
    let dir = PathBuf::from(v["dir"].as_str().unwrap());
    assert_eq!(
        std::fs::read(dir.join("assets/logo.png")).unwrap(),
        [1, 2, 3, 4]
    );
    assert!(
        v.get("imported").is_none(),
        "a picture is copied as it is: {v}"
    );
    let store = home.path().join("artifacts/create");
    let left: Vec<_> = std::fs::read_dir(&store)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(left, ["clips"], "no scratch folder is left behind");
}

/// `sound:<id>` reads from the installed CC0 pack, by id, and nothing else.
#[tokio::test(flavor = "multi_thread")]
async fn a_sound_from_the_pack_comes_in_by_id() {
    let home = tempfile::tempdir().unwrap();
    let (_work, ctx) = jailed(home.path());
    let ctx = ctx.with_regent_home(home.path().to_path_buf());
    let pack = home.path().join("media/sounds/v1");
    std::fs::create_dir_all(pack.join("jingle")).unwrap();
    std::fs::write(pack.join("jingle/win.ogg"), b"OggS").unwrap();
    let index = r#"{"version":1,"sounds":[{"id":"jingle/win","file":"jingle/win.ogg","tags":["jingle"],"seconds":2}]}"#;
    std::fs::write(pack.join("index.json"), index).unwrap();
    let mut a = args("sound:jingle/win");
    a["assets"][0]["path"] = "assets/win.ogg".into();
    let v = call(&ctx, a).await;
    let dir = PathBuf::from(v["dir"].as_str().unwrap_or_else(|| panic!("{v}")));
    assert_eq!(std::fs::read(dir.join("assets/win.ogg")).unwrap(), b"OggS");
    let v = call(&ctx, args("sound:../../secret")).await;
    assert!(v["error"].as_str().unwrap().contains("no sound"), "{v}");
}

#[tokio::test]
async fn a_path_outside_the_jail_is_refused() {
    let home = tempfile::tempdir().unwrap();
    let (_work, ctx) = jailed(home.path());
    let secret = home.path().join("secret.png");
    std::fs::write(&secret, b"not yours").unwrap();
    for from in ["../secret.png", &secret.to_string_lossy()] {
        let v = call(&ctx, args(from)).await;
        let error = v["error"].as_str().unwrap_or_default();
        assert!(
            error.contains("outside this session's workspace"),
            "{from}: {v}"
        );
    }
    assert!(
        !home.path().join("artifacts/create").exists(),
        "nothing written"
    );

    // A chat platform naming one of the owner's project files.
    let owner = home.path().join("artifacts/create/pricing/assets");
    std::fs::create_dir_all(&owner).unwrap();
    std::fs::write(owner.join("a.png"), b"owner's").unwrap();
    let area = home.path().join("artifacts").join(CHAT_ARTIFACTS);
    std::fs::create_dir_all(&area).unwrap();
    let chat = ToolContext::new_sandboxed(
        home.path().to_path_buf(),
        home.path().to_path_buf(),
        Arc::new(DenyAll),
    )
    .with_regent_home(home.path().to_path_buf())
    .with_artifacts_dir(area.clone())
    .untrusted();
    let v = call(&chat, args(&owner.join("a.png").to_string_lossy())).await;
    assert!(v["error"].is_string(), "{v}");
    assert!(!area.join("create/clips").exists(), "nothing written: {v}");
}

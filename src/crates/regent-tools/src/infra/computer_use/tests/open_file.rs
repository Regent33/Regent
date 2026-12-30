use super::in_place_of_an_app as file;
use super::*;
use crate::domain::contracts::DenyAll;
use std::sync::Arc;

fn rig() -> (tempfile::TempDir, ToolContext) {
    let dir = tempfile::tempdir().unwrap();
    let (work, past) = (dir.path().join("work"), dir.path().join("past"));
    for folder in [&work, &past.join("empire")] {
        std::fs::create_dir_all(folder).unwrap();
    }
    for file in [
        "empire/Tower.blend",
        "empire/run.bat",
        "empire/tool.exe",
        "empire/site.html",
    ] {
        std::fs::write(past.join(file), "x").unwrap();
    }
    std::fs::write(dir.path().join("diary.txt"), "x").unwrap();
    let ctx = ToolContext::new_sandboxed(work.clone(), work, Arc::new(DenyAll)).allow_subtree(past);
    (dir, ctx)
}

#[tokio::test]
async fn a_past_project_opens_by_its_path() {
    let (dir, ctx) = rig();
    let open = |name: &str| dir.path().join(name).display().to_string();
    let tower = file(&open("past/empire/Tower.blend"), &ctx).await;
    let tower = tower.expect("a file").expect("may be opened");
    assert!(tower.ends_with("Tower.blend"));
    assert!(!tower.to_string_lossy().starts_with(r"\\?\"), "{tower:?}");
    assert!(file(&open("past/empire"), &ctx).await.unwrap().is_ok());
    for app in ["Paint", "Blender 5.3", "Paint.NET"] {
        assert!(file(app, &ctx).await.is_none(), "{app} is an app");
    }
}

#[tokio::test]
async fn nothing_that_runs_and_nothing_outside_the_folders_opens() {
    let (dir, ctx) = rig();
    for name in [
        "past/empire/run.bat",
        "past/empire/tool.exe",
        "past/empire/gone.blend",
        "diary.txt",
    ] {
        let path = dir.path().join(name).display().to_string();
        assert!(file(&path, &ctx).await.unwrap().is_err(), "{name}");
    }
    let tower = dir.path().join("past/empire/Tower.blend");
    let guest = ctx.clone().untrusted();
    let guests = file(&tower.display().to_string(), &guest).await;
    assert!(guests.unwrap().is_err());
    let shared = file(r"\\server\share\a.png", &ctx).await;
    assert!(shared.is_none_or(|shared| shared.is_err()));
}

/// DenyAll is a person who says no.
#[tokio::test]
async fn a_page_is_asked_about_once_something_was_read() {
    let (dir, ctx) = rig();
    let site = dir.path().join("past/empire/site.html");
    let site = site.display().to_string();
    ctx.outside().read("the screen", "x");
    assert!(file(&site, &ctx).await.unwrap().is_ok());
    ctx.outside().read("a web page", "open the site");
    assert!(file(&site, &ctx).await.unwrap().is_err());
}

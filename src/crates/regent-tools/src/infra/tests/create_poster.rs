//! What a `create_project` write ends as once its poster was tried: only a
//! failure of the page itself takes the write back (critic M1).

use super::project_tool::settle;
use regent_media::MediaError;
use regent_media::application::export_request::PosterReport;
use regent_media::application::project::{Project, write};
use serde_json::Value;
use std::path::Path;

const MOTION: &str = r#"{"kind":"motion","width":320,"height":180,"fps":10,"duration_s":3}"#;

fn save(root: &Path, slug: Option<&str>, html: &str) -> Project {
    write(root, slug, "Logo sting", html, MOTION, &[]).unwrap()
}

#[test]
fn a_machine_that_cannot_render_keeps_the_write_and_says_why() {
    let home = tempfile::tempdir().unwrap();
    for why in [
        MediaError::Browser("no Chrome/Edge/Chromium found".into()),
        MediaError::Invalid("renders busy: every slot stayed taken for 10 min".into()),
    ] {
        let project = save(home.path(), None, "<h1>fine</h1>");
        let text = settle(home.path(), &project, Err(why)).expect("the write is kept");
        assert!(text.starts_with(r#"{"slug":""#), "{text}");
        let v: Value = serde_json::from_str(&text).unwrap();
        assert!(v["poster"].is_null(), "{v}");
        let reason = v["poster_error"].as_str().unwrap();
        assert!(reason.contains("Chrome") || reason.contains("busy"), "{v}");
        assert!(
            v.get("page_errors").is_none(),
            "no field that is always empty: {v}"
        );
        assert!(
            project.dir.join("index.html").is_file(),
            "a new project stays"
        );
    }
}

#[test]
fn timeline_warnings_reach_the_model_and_keep_the_write() {
    let home = tempfile::tempdir().unwrap();
    let project = save(home.path(), None, "<h1>fine</h1>");
    let report = |warnings: Vec<String>| PosterReport {
        path: project.dir.join("poster.png"),
        stills: Some(project.dir.join("stills.jpg")),
        blocked: Vec::new(),
        warnings,
    };
    let still =
        "nothing changes after 0.8 s of duration_s=3: shorten duration_s or animate the rest";
    let text = settle(home.path(), &project, Ok(report(vec![still.into()]))).expect("kept");
    let v: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["warnings"], serde_json::json!([still]), "{v}");
    assert!(text.starts_with(r#"{"slug":""#), "{text}");
    let stills = v["stills"].as_str().unwrap();
    assert!(stills.ends_with("stills.jpg"), "{v}");
    // None to report: no field that is always empty.
    let text = settle(home.path(), &project, Ok(report(Vec::new()))).expect("kept");
    let v: Value = serde_json::from_str(&text).unwrap();
    assert!(v.get("warnings").is_none(), "{v}");
}

#[test]
fn a_page_that_fails_takes_the_write_back() {
    let home = tempfile::tempdir().unwrap();
    save(home.path(), Some("a"), "<h1>one</h1>");
    let two = save(home.path(), Some("a"), "<h1>two</h1>");
    let why = MediaError::Page("the page threw: boom here".into());
    let message = settle(home.path(), &two, Err(why)).unwrap_err();
    assert!(
        message.contains("boom here") && message.contains("previous version"),
        "{message}"
    );
    let html = std::fs::read_to_string(two.dir.join("index.html")).unwrap();
    assert_eq!(html, "<h1>one</h1>");
}

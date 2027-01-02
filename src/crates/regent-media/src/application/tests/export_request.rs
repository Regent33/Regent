use super::*;
use crate::application::export_project::tests::{browser, make};
use crate::domain::export::VideoCodec;

#[test]
fn the_words_become_an_export() {
    let ok = |f, c, p| ProjectExport::parse(f, c, p).unwrap();
    assert_eq!(ok("html", None, None), ProjectExport::Html);
    assert_eq!(ok(" PDF ", None, None), ProjectExport::Pdf);
    assert_eq!(ok("poster", None, None), ProjectExport::Poster);
    assert_eq!(
        ok("mp4", Some("h265"), None),
        ProjectExport::Video(ExportFormat::Mp4(VideoCodec::H265))
    );
    assert_eq!(
        ok("mov", None, None),
        ProjectExport::Video(ExportFormat::Mov)
    );
    // The preview preset decides the shape; the format is not consulted.
    assert_eq!(ok("png", None, Some("preview")), ProjectExport::Preview);
    for (f, c, p) in [
        ("exe", None, None),
        ("pdf", Some("h264"), None),
        ("mp4", Some("av1"), None),
        ("mp4", None, Some("tiny")),
    ] {
        assert!(ProjectExport::parse(f, c, p).is_err(), "{f} {c:?} {p:?}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_poster_reports_what_the_lockdown_refused() {
    let _env = crate::infra::test_support::env_read().await;
    if !browser() {
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let page = "<body style=\"background:#00f\"><img src=\"https://tracker.example/p.png\">x";
    let comp = r#"{"kind":"motion","width":64,"height":48,"fps":10,"duration_s":1}"#;
    let project = make(home.path(), "blocked", page, comp, &[]);
    let report = make_poster(&project).await.expect("poster");
    assert_eq!(report.path, project.dir.join("poster.png"));
    assert!(
        report.blocked.iter().any(|u| u.contains("tracker.example")),
        "{:?}",
        report.blocked
    );
}

/// The Create page says of every kept warning that the preview may differ from
/// the export, which an empty frame is no reason for.
#[tokio::test(flavor = "multi_thread")]
async fn an_empty_frame_is_told_to_the_model_and_not_kept_for_the_page() {
    let _env = crate::infra::test_support::env_read().await;
    if !browser() {
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let page = "<!doctype html><style>body{margin:0;background:#024;animation:b 4s linear}\
                @keyframes b{to{background:#fff}}</style>";
    let comp = r#"{"kind":"motion","width":320,"height":180,"fps":10,"duration_s":4}"#;
    let project = make(home.path(), "empty", page, comp, &[]);
    let report = make_poster(&project).await.expect("poster");
    assert!(
        report.warnings[0].contains("empty"),
        "{:?}",
        report.warnings
    );
    assert!(report.stills.is_some_and(|s| s.is_file()));
    let kept = crate::application::project::get(home.path(), &project.slug).unwrap();
    assert!(kept.warnings.is_empty(), "{:?}", kept.warnings);
}

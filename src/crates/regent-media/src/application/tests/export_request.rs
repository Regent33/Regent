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

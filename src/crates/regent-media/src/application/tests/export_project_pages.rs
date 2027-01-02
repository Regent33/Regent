//! The exports that open the page in a browser. Each test skips (never fails)
//! on a machine with no browser, or no ffmpeg where it needs one.

use super::tests::{MOCKUP, MOTION, PROTOTYPE, browser, make, no_progress, screens};
use super::*;
use crate::application::output::slot;
use crate::infra::ffmpeg_path::resolve_ffmpeg;
use crate::infra::probe_run::probe;
use regex::Regex;

fn pdf_pages(pdf: &[u8]) -> (usize, Vec<(f64, f64)>) {
    let text = String::from_utf8_lossy(pdf);
    let pages = Regex::new(r"/Type\s*/Page[^s]")
        .unwrap()
        .find_iter(&text)
        .count();
    let boxes = Regex::new(r"/MediaBox\s*\[\s*0\s+0\s+([\d.]+)\s+([\d.]+)")
        .unwrap()
        .captures_iter(&text)
        .map(|c| (c[1].parse().unwrap(), c[2].parse().unwrap()))
        .collect();
    (pages, boxes)
}

#[tokio::test(flavor = "multi_thread")]
async fn pdf_has_one_page_per_screen_at_the_exact_size() {
    let _env = crate::infra::test_support::env_read().await;
    if !browser() {
        return;
    }
    let home = tempfile::tempdir().unwrap();
    // A mockup, and a prototype whose later screens are hidden on screen.
    for (slug, comp, hide) in [("pdf-a", MOCKUP, false), ("pdf-b", MOCKUP, true)] {
        let p = make(home.path(), slug, &screens(hide), comp, &[]);
        let paths = export(&p, ProjectExport::Pdf, no_progress)
            .await
            .expect("exports");
        let (pages, boxes) = pdf_pages(&std::fs::read(&paths[0]).unwrap());
        assert_eq!(pages, 3, "{slug}");
        // 640 x 360 CSS px is 480 x 270 pt.
        assert!(
            boxes
                .iter()
                .all(|(w, h)| (w - 480.0).abs() < 1.0 && (h - 270.0).abs() < 1.0),
            "{boxes:?}"
        );
    }
    let proto = make(home.path(), "pdf-c", &screens(true), PROTOTYPE, &[]);
    let paths = export(&proto, ProjectExport::Pdf, no_progress)
        .await
        .unwrap();
    let (pages, boxes) = pdf_pages(&std::fs::read(&paths[0]).unwrap());
    assert_eq!(pages, 3);
    assert!(
        boxes
            .iter()
            .all(|(w, h)| (w - 240.0).abs() < 1.0 && (h - 135.0).abs() < 1.0),
        "{boxes:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn png_writes_one_file_per_screen() {
    let _env = crate::infra::test_support::env_read().await;
    if !browser() {
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let p = make(home.path(), "png", &screens(true), PROTOTYPE, &[]);
    let paths = export(&p, ProjectExport::Png, no_progress)
        .await
        .expect("exports");
    let names: Vec<_> = paths
        .iter()
        .map(|p| p.file_name().unwrap().to_str().unwrap().to_owned())
        .collect();
    assert_eq!(names, ["Home.png", "Pricing-page.png", "Team_Info.png"]);
    // Critic M8: each PNG export is a timestamped folder of its own, so a
    // second one never replaces the first.
    let folder = paths[0].parent().unwrap();
    assert_eq!(folder.parent(), Some(p.dir.join("exports").as_path()));
    let stem = folder.file_name().unwrap().to_str().unwrap();
    assert!(stem.starts_with("png-") && stem.len() >= 19, "{stem}");
    assert!(paths.iter().all(|f| f.parent() == Some(folder)));
    let again = export(&p, ProjectExport::Png, no_progress).await.unwrap();
    assert_ne!(again[0].parent(), Some(folder));
    assert!(paths.iter().all(|f| f.is_file()), "the first export stays");
    for (path, red_green_blue) in paths.iter().zip([[255, 0, 0], [0, 255, 0], [0, 0, 255]]) {
        let img = image::open(path).unwrap().to_rgb8();
        assert_eq!(img.dimensions(), (320, 180));
        assert_eq!(
            img.get_pixel(160, 90).0,
            red_green_blue,
            "{}",
            path.display()
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_poster_is_written_and_a_page_that_throws_is_named() {
    let _env = crate::infra::test_support::env_read().await;
    if !browser() {
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let ok = make(
        home.path(),
        "poster",
        "<body style=\"background:#00f\">x",
        MOTION,
        &[],
    );
    // Critic M3: the poster export is an export. The project's own poster.png
    // is made only by a write, under its hold, so an export that began before
    // an edit can't put the old page's poster over the new one.
    std::fs::write(ok.dir.join("poster.png"), b"the write's poster").unwrap();
    let paths = export(&ok, ProjectExport::Poster, no_progress)
        .await
        .expect("poster");
    assert_eq!(paths.len(), 1);
    assert_eq!(paths[0].parent(), Some(ok.dir.join("exports").as_path()));
    assert!(
        paths[0].to_string_lossy().ends_with("-poster.png"),
        "{paths:?}"
    );
    assert_eq!(
        std::fs::read(ok.dir.join("poster.png")).unwrap(),
        b"the write's poster"
    );
    assert_eq!(
        image::open(&paths[0]).unwrap().to_rgb8().dimensions(),
        (320, 180)
    );

    let later = "<body><script>setTimeout(() => { throw new Error('late boom'); }, 50)</script>";
    let bad = make(home.path(), "later", later, MOTION, &[]);
    let e = export(&bad, ProjectExport::Poster, no_progress)
        .await
        .unwrap_err();
    assert!(e.to_string().contains("late boom"), "{e}");
    let early = "<body><script>throw new Error('early boom')</script>";
    let bad = make(home.path(), "early", early, MOTION, &[]);
    let e = export(&bad, ProjectExport::Poster, no_progress)
        .await
        .unwrap_err();
    assert!(e.to_string().contains("early boom"), "{e}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_prototype_walkthrough_lasts_two_seconds_per_screen() {
    let _env = crate::infra::test_support::env_read().await;
    if !browser() || resolve_ffmpeg().is_none() {
        eprintln!("skipped: needs a browser and ffmpeg");
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let p = make(home.path(), "walk", &screens(true), PROTOTYPE, &[]);
    let fmt = ExportFormat::parse("mp4", None).unwrap();
    let paths = export(&p, ProjectExport::Video(fmt), no_progress)
        .await
        .expect("exports");
    let report = probe(&paths[0]).await.unwrap();
    assert_eq!((report.width, report.height), (320, 180));
    assert_eq!(report.fps, 30.0);
    assert!(
        (report.duration_s() - 6.0).abs() < 0.1,
        "{}",
        report.duration_s()
    );
    assert_eq!(report.frames, 180);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_preview_is_small_whole_and_leaves_the_project_alone() {
    let _env = crate::infra::test_support::env_read().await;
    if !browser() || resolve_ffmpeg().is_none() {
        eprintln!("skipped: needs a browser and ffmpeg");
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let wide = r#"{"kind":"motion","width":1920,"height":1080,"fps":60,"duration_s":8}"#;
    let p = make(
        home.path(),
        "prev",
        "<body style=\"background:#123\">x",
        wide,
        &[],
    );
    let before = std::fs::read_to_string(p.dir.join("composition.json")).unwrap();
    let paths = export(&p, ProjectExport::Preview, no_progress)
        .await
        .expect("exports");
    let report = probe(&paths[0]).await.unwrap();
    assert!(
        report.width.max(report.height) <= 1280,
        "{}x{}",
        report.width,
        report.height
    );
    // All 8 s of it, in no more frames than 5 s at 30 fps.
    assert!((report.duration_s() - 8.0).abs() < 0.1, "{report:?}");
    assert!(report.frames <= 150 && report.fps >= 18.0, "{report:?}");
    assert_eq!(
        std::fs::read_to_string(p.dir.join("composition.json")).unwrap(),
        before
    );
}

/// Lead review I3, after Task 4: a chat-platform export renders in the
/// strangers' own slot, so it runs even while the owner's two are taken.
#[tokio::test(flavor = "multi_thread")]
async fn an_untrusted_export_never_takes_the_owners_slots() {
    let _env = crate::infra::test_support::env_read().await;
    if !browser() || resolve_ffmpeg().is_none() {
        eprintln!("skipped: needs a browser and ffmpeg");
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let page = "<body style=\"background:#123\">x";
    let p = make(home.path(), "busy", page, MOTION, &[]);
    let owner = (slot(false).await.unwrap(), slot(false).await.unwrap());
    let fmt = ExportFormat::parse("mp4", None).unwrap();
    let run = export_for(&p, ProjectExport::Video(fmt), no_progress, true);
    let done = tokio::time::timeout(std::time::Duration::from_secs(60), run).await;
    drop(owner);
    assert!(matches!(done, Ok(Ok(_))), "waited on the owner: {done:?}");
}

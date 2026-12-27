//! Browser-gated: small pages that follow the clock, reveal something once,
//! or stop early, each through the poster's walk.

use super::*;
use crate::application::export_project::tests::browser;
use std::time::Instant;

const COMP: &str = r#"{"kind":"motion","width":320,"height":180,"fps":10,"duration_s":4}"#;
const BOX: &str = "<!doctype html><style>body{margin:0;background:#111}\
    #b{width:40px;height:40px;background:#e33}</style><div id=b></div>";
/// The red box crosses the frame over the whole 4 s.
const TO_THE_END: &str =
    "<style>#b{animation:go 4s linear both}@keyframes go{to{transform:translateX(260px)}}</style>";

fn png_with(changed: u32) -> Vec<u8> {
    let mut img = image::RgbaImage::from_pixel(320, 180, image::Rgba([0, 0, 0, 255]));
    for i in 0..changed {
        img.put_pixel(i % 320, i / 320, image::Rgba([255, 255, 255, 255]));
    }
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

#[test]
fn edge_noise_is_the_same_picture_and_a_real_change_is_not() {
    let base = png_with(0);
    // The 4K acceptance page re-rasters 33 text-edge pixels between captures.
    assert!(same_picture(&base, &png_with(33)));
    // A phone frame coming in (thousands of pixels at this size) is a change.
    assert!(!same_picture(&base, &png_with(2000)));
    assert!(!same_picture(&base, b"not a png"));
}

/// The warnings for `html` as a 320x180, 4 s motion, or `None` with no browser.
async fn warnings_for(html: &str) -> Option<Vec<String>> {
    let _env = crate::infra::test_support::env_read().await;
    if !browser() {
        return None;
    }
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("composition.json"), COMP).unwrap();
    std::fs::write(dir.path().join("index.html"), html).unwrap();
    let comp = Composition::load(dir.path()).unwrap();
    let checked = poster_checked(dir.path(), &comp).await.expect("a poster");
    let poster = image::load_from_memory(&checked.png).unwrap();
    assert_eq!((poster.width(), poster.height()), (320, 180), "full size");
    Some(checked.warnings)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_page_on_the_clock_has_no_warnings() {
    // CSS keyframes and a delayed element.animate: both follow the clock.
    let html = format!(
        "{BOX}{TO_THE_END}<div id=c style='width:20px;height:20px;background:#3e3'></div>\
         <script>document.getElementById('c').animate([{{opacity:0}},{{opacity:1}}],\
         {{duration:3000,delay:500,fill:'both'}})</script>"
    );
    let Some(warnings) = warnings_for(&html).await else {
        return;
    };
    assert!(warnings.is_empty(), "{warnings:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_timeout_that_toggles_a_style_is_one_shot() {
    // The owner's page in small: a box a timeout reveals once (its CSS
    // transition animates it), while the red box moves to the end.
    let html = format!(
        "{BOX}{TO_THE_END}<div id=p style='width:20px;height:20px;background:#ee3;opacity:0'></div>\
         <script>setTimeout(() => {{ const p = document.getElementById('p');\
         p.style.transition = 'opacity .2s'; p.style.opacity = '1'; }}, 500)</script>"
    );
    let Some(warnings) = warnings_for(&html).await else {
        return;
    };
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].contains("one-shot"), "{warnings:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_motion_that_stops_early_is_flagged_as_still() {
    // A half-second entrance in a 4 s motion, then nothing.
    let html = format!(
        "{BOX}<style>#b{{animation:go .5s linear both}}\
         @keyframes go{{from{{transform:translateX(260px)}}}}</style>"
    );
    let Some(warnings) = warnings_for(&html).await else {
        return;
    };
    assert_eq!(
        warnings,
        ["nothing changes after 0.8 s of duration_s=4: shorten duration_s or animate the rest"]
    );
}

/// The checks must not double `create_project` on a 4K page.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "renders two 4K posters; run by hand with --ignored --nocapture"]
async fn a_4k_poster_with_its_checks_costs_well_under_double() {
    let _env = crate::infra::test_support::env_read().await;
    if !browser() {
        return;
    }
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/accept-4k");
    let comp = Composition::load(&dir).unwrap();
    let started = Instant::now();
    pages::poster(&dir, &comp).await.unwrap();
    let plain = started.elapsed();
    let started = Instant::now();
    let checked = poster_checked(&dir, &comp).await.unwrap();
    let with_checks = started.elapsed();
    println!(
        "4K poster {plain:?}, with checks {with_checks:?}: {:?}",
        checked.warnings
    );
    assert!(with_checks < plain * 2, "{with_checks:?} vs {plain:?}");
}

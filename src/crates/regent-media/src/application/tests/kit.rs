//! The Create kit: every project has it, and its helpers play on the clock.
use super::*;
use crate::application::session::PageSession;
use crate::infra::browser::discover_browser;
use crate::infra::kit;

const MOTION: &str = r#"{"kind":"motion","width":640,"height":360,"fps":30,"duration_s":2}"#;

const PAGE: &str = r#"<!doctype html><html><head>
<link rel="stylesheet" href="kit/regent.css"><script src="kit/regent.js"></script></head>
<body><div class="stage">
<div id="a" style="position:absolute;left:0;top:0;width:10px;height:10px"></div>
<h1 id="h" class="title" data-in="fade" style="--at:1s;--for:1s">Built to serve</h1>
<p id="n"></p><p id="late">later</p></div>
<script>
Regent.animate('#a', {transform: ['translateX(0px)', 'translateX(600px)']}, {at: 0, for: 1, ease: 'linear'});
window.parts = Regent.split('#h', 'word').length;
Regent.count('#n', 0, 100, {at: 0, for: 1});
Regent.show('#late', 1, 1.5, 0.1);
</script></body></html>"#;

#[test]
fn every_project_gets_the_kit_and_a_rewrite_refreshes_it() {
    let home = tempfile::tempdir().unwrap();
    let p = write(home.path(), Some("demo"), "Demo", PAGE, MOTION, &[]).unwrap();
    let css = p.dir.join("kit/regent.css");
    assert_eq!(std::fs::read_to_string(&css).unwrap(), kit::CSS);
    let js = std::fs::read_to_string(p.dir.join("kit/regent.js")).unwrap();
    assert_eq!(js, kit::JS);
    std::fs::write(&css, "stale").unwrap();
    write(home.path(), Some("demo"), "Demo", PAGE, MOTION, &[]).unwrap();
    assert_eq!(std::fs::read_to_string(&css).unwrap(), kit::CSS);
}

/// The kit must not need the network or another library: it is Regent's own.
#[test]
fn the_kit_loads_nothing_from_outside() {
    for text in [kit::CSS, kit::JS] {
        assert!(!text.contains("http://") && !text.contains("https://"));
        assert!(!text.contains("@import") && !text.to_lowercase().contains("gsap"));
    }
}

/// Smooth scrolling runs on real time, which the clock cannot seek, so a
/// scrub right after a link click would show a half-scrolled frame.
#[test]
fn the_kit_never_scrolls_on_real_time() {
    assert!(!kit::CSS.contains("scroll-behavior: smooth"));
    assert!(!kit::JS.contains("smooth"));
}

/// Archivo ships in the kit, so a project looks the same on every PC and
/// needs no network for its default face.
#[tokio::test(flavor = "multi_thread")]
async fn the_kit_font_loads_offline() {
    let _env = crate::infra::test_support::env_read().await;
    if discover_browser().is_err() {
        eprintln!("skipped: no Chrome/Edge/Chromium found");
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let p = write(home.path(), Some("demo"), "Demo", PAGE, MOTION, &[]).unwrap();
    assert!(
        p.dir.join("kit/OFL-archivo.txt").is_file(),
        "the licence travels"
    );
    let s = PageSession::open(&p.dir, &p.comp).await.expect("opens");
    let loaded = "[...document.fonts].some(f => f.family.replace(/\"/g, '') === 'Archivo' \
                  && f.status === 'loaded')";
    assert_eq!(s.eval(loaded).await.unwrap(), true);
    assert!(s.blocked().is_empty(), "{:?}", s.blocked());
}

/// Lead review I6: seek to 1.5 s, then back to 0.5 s, and every helper is
/// where it was at 0.5 s.
#[tokio::test(flavor = "multi_thread")]
async fn kit_helpers_scrub_backward() {
    let _env = crate::infra::test_support::env_read().await;
    if discover_browser().is_err() {
        eprintln!("skipped: no Chrome/Edge/Chromium found");
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let p = write(home.path(), Some("demo"), "Demo", PAGE, MOTION, &[]).unwrap();
    let s = PageSession::open(&p.dir, &p.comp).await.expect("opens");
    let num = |v: serde_json::Value| v.as_f64().unwrap();
    let probe = r#"[document.getElementById('a').getBoundingClientRect().left,
        +document.getElementById('n').textContent,
        +getComputedStyle(document.getElementById('late')).opacity,
        +getComputedStyle(document.getElementById('h')).opacity]"#;
    s.seek(1500.0).await.unwrap();
    let ahead = s.eval(probe).await.unwrap();
    assert_eq!(num(ahead[1].clone()), 100.0, "count: done at 1.5 s");
    s.seek(500.0).await.unwrap();
    let back = s.eval(probe).await.unwrap();
    let (x, n) = (num(back[0].clone()), num(back[1].clone()));
    assert!((x - 300.0).abs() <= 2.0, "animate: x = {x} back at 0.5 s");
    assert!((n - 88.0).abs() <= 1.0, "count: {n} back at 0.5 s");
    assert_eq!(num(back[2].clone()), 0.0, "show: hidden again at 0.5 s");
    assert_eq!(num(back[3].clone()), 0.0, "data-in: before --at again");
}

#[tokio::test(flavor = "multi_thread")]
async fn kit_helpers_land_where_the_clock_says() {
    let _env = crate::infra::test_support::env_read().await;
    if discover_browser().is_err() {
        eprintln!("skipped: no Chrome/Edge/Chromium found");
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let p = write(home.path(), Some("demo"), "Demo", PAGE, MOTION, &[]).unwrap();
    let s = PageSession::open(&p.dir, &p.comp).await.expect("opens");
    assert!(s.page_errors().is_empty(), "{:?}", s.page_errors());
    let num = |v: serde_json::Value| v.as_f64().unwrap();
    let opacity = |id: &str| format!("+getComputedStyle(document.getElementById('{id}')).opacity");
    let left = "document.getElementById('a').getBoundingClientRect().left";

    s.seek(500.0).await.unwrap();
    let x = num(s.eval(left).await.unwrap());
    assert!((x - 300.0).abs() <= 2.0, "animate: x = {x} at 0.5 s");
    // The count eases out: 1 - (1 - 0.5)^3 = 0.875.
    let n = num(s
        .eval("+document.getElementById('n').textContent")
        .await
        .unwrap());
    assert!((n - 88.0).abs() <= 1.0, "count: {n} at 0.5 s");
    let h = num(s.eval(&opacity("h")).await.unwrap());
    assert_eq!(h, 0.0, "data-in waits for --at");
    let late = num(s.eval(&opacity("late")).await.unwrap());
    assert_eq!(late, 0.0, "show: hidden before 1 s");
    let parts = num(s.eval("window.parts").await.unwrap());
    assert_eq!(parts, 3.0, "split: three words");

    s.seek(1250.0).await.unwrap();
    let late = num(s.eval(&opacity("late")).await.unwrap());
    assert_eq!(late, 1.0, "show: visible at 1.25 s");
    let h = num(s.eval(&opacity("h")).await.unwrap());
    assert!(h > 0.0 && h < 1.0, "data-in: mid-fade at 1.25 s, got {h}");

    s.seek(1900.0).await.unwrap();
    let late = num(s.eval(&opacity("late")).await.unwrap());
    assert_eq!(late, 0.0, "show: hidden after 1.5 s");
    // 0.9 s into a 1 s ease-out fade: all but finished, never past 1.
    let h = num(s.eval(&opacity("h")).await.unwrap());
    assert!(
        h > 0.99 && h <= 1.0,
        "data-in near its end at 1.9 s, got {h}"
    );
}

/// How bright each frame of `script`'s two scenes is round their cut at 1 s,
/// 0 to 255: two bright grounds over a black page.
async fn brightness_at_the_cut(script: &str) -> Option<Vec<f64>> {
    let _env = crate::infra::test_support::env_read().await;
    if discover_browser().is_err() {
        eprintln!("skipped: no Chrome/Edge/Chromium found");
        return None;
    }
    let page = format!(
        "<!doctype html><script src=\"kit/regent.js\"></script>\
         <style>body{{margin:0;background:#000}} section{{position:absolute;inset:0;opacity:0}}</style>\
         <section id=\"a\" style=\"background:#fff\"></section>\
         <section id=\"b\" style=\"background:#fd0\"></section><script>{script}</script>"
    );
    let home = tempfile::tempdir().unwrap();
    let p = write(home.path(), Some("cut"), "Cut", &page, MOTION, &[]).unwrap();
    let s = PageSession::open(&p.dir, &p.comp).await.expect("opens");
    let mut seen = Vec::new();
    for frame in 15..45 {
        s.seek(f64::from(frame) * 1000.0 / 30.0).await.unwrap();
        let png = s.capture_small(64).await.unwrap();
        let grey = image::load_from_memory(&png).unwrap().to_luma8();
        let sum: u64 = grey.pixels().map(|p| u64::from(p.0[0])).sum();
        seen.push(sum as f64 / f64::from(grey.width() * grey.height()));
    }
    Some(seen)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_cut_never_dips_into_the_background() {
    // White is 255 bright, the yellow 211; the page behind them is 0.
    let hard = "Regent.show('#a', 0, 1); Regent.show('#b', 1);";
    let Some(seen) = brightness_at_the_cut(hard).await else {
        return;
    };
    assert!(seen[..15].iter().all(|b| *b > 250.0), "scene one: {seen:?}");
    assert!(
        seen[15..].iter().all(|b| (200.0..220.0).contains(b)),
        "scene two: {seen:?}"
    );
    // A dissolve: only the next scene fades, over one that stays as long.
    let dissolve = "Regent.show('#a', 0, 1.3); Regent.show('#b', 1, undefined, 0.3);";
    let seen = brightness_at_the_cut(dissolve).await.unwrap();
    assert!(seen.iter().all(|b| *b > 200.0), "{seen:?}");
    assert!(
        seen.iter().any(|b| (215.0..250.0).contains(b)),
        "it blends: {seen:?}"
    );
    // Asked for, the fade to the page behind is still there.
    let breath = "Regent.show('#a', 0, 1, 0.3); Regent.show('#b', 1, undefined, 0.3);";
    let seen = brightness_at_the_cut(breath).await.unwrap();
    assert!(seen.iter().any(|b| *b < 20.0), "{seen:?}");
}

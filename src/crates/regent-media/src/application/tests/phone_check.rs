//! Browser-gated: a small vertical film walked like a real one. A blank scene,
//! words under the apps' buttons and small letters are named with numbers, and
//! the nine stills come back as one picture.

use super::*;
use crate::application::export_project::tests::browser;

async fn checked(html: &str) -> Option<Checked> {
    let _env = crate::infra::test_support::env_read().await;
    if !browser() {
        return None;
    }
    let dir = tempfile::tempdir().unwrap();
    let comp = r#"{"kind":"motion","width":540,"height":960,"fps":10,"duration_s":10}"#;
    std::fs::write(dir.path().join("composition.json"), comp).unwrap();
    std::fs::write(dir.path().join("index.html"), html).unwrap();
    crate::infra::kit::install(dir.path()).unwrap();
    let comp = Composition::load(dir.path()).unwrap();
    Some(poster_checked(dir.path(), &comp).await.expect("a poster"))
}

const HEAD: &str = "<!doctype html><link rel=stylesheet href='kit/regent.css'>\
    <script src='kit/regent.js'></script><style>section{position:absolute;inset:0}\
    p{position:absolute;margin:0;line-height:1;white-space:nowrap}</style>";

#[tokio::test(flavor = "multi_thread")]
async fn a_blank_scene_is_named_and_seen_on_the_sheet() {
    // Scene two, from 4 s to 7 s, never got its content.
    let html = format!(
        "{HEAD}<section id=a style='background:#07c'><div id=m style='width:90px;height:90px;\
         background:#fff'></div></section><section id=b style='background:#111'></section>\
         <section id=c style='background:#c40'><div id=n style='width:90px;height:90px;\
         background:#fff'></div></section><script>Regent.show('#a',0,4);Regent.show('#b',4,7);\
         Regent.show('#c',7);Regent.animate('#m,#n',{{transform:['none','translateX(400px)']}},\
         {{for:10,ease:'linear'}})</script>"
    );
    let Some(seen) = checked(&html).await else {
        return;
    };
    assert_eq!(seen.looks.len(), 1, "{:?}", seen.looks);
    assert!(
        seen.looks[0].contains("at 4.6, 6.1 s: "),
        "{:?}",
        seen.looks
    );
    let sheet = image::load_from_memory(&seen.stills.expect("a sheet"))
        .unwrap()
        .to_rgb8();
    // Three across: scene two fills the middle of the middle row (4.6 s).
    let (w, h) = sheet.dimensions();
    let at = |col: u32, row: u32| {
        sheet
            .get_pixel((2 * col + 1) * w / 6, (2 * row + 1) * h / 6)
            .0
    };
    assert!(at(1, 1).iter().all(|c| *c < 40), "{:?}", at(1, 1));
    assert!(
        at(0, 0)[2] > 150 && at(2, 2)[0] > 150,
        "{:?} {:?}",
        at(0, 0),
        at(2, 2)
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn words_a_phone_covers_or_makes_too_small_are_named() {
    // 540 wide: 27.5 px is the least, and words belong between 134 and 624 down.
    let html = format!(
        "{HEAD}<section id=s style='background:#035'>\
         <p id=ok style='top:300px;left:60px;font-size:40px'>Every note, one place</p>\
         <p style='top:800px;left:60px;font-size:40px'>Get it today</p>\
         <p style='top:400px;left:60px;font-size:40px;transform:scale(.5)'>Free for a month</p>\
         <p style='top:20px;left:60px;font-size:40px;opacity:0'>Not there yet</p>\
         <p style='top:20px;left:600px;font-size:40px'>Out of the frame</p>\
         <p style='top:20px;left:60px;font-size:9px' aria-hidden=true>decoration</p>\
         <div style='position:absolute;top:200px;left:60px;height:60px;width:400px;overflow:hidden'>\
         <p style='top:700px;font-size:40px'>Further down a list</p></div>\
         <svg viewBox='0 0 100 100' style='position:absolute;top:430px;left:60px;width:200px'>\
         <text y=50 font-size=8>Chart label</text></svg></section>\
         <script>Regent.split('#ok');Regent.animate('#s',{{backgroundColor:['#003','#37f']}},\
         {{for:10,ease:'linear'}})</script>"
    );
    let Some(seen) = checked(&html).await else {
        return;
    };
    let [covered, small] = seen.looks.as_slice() else {
        panic!("two faults: {:?}", seen.looks);
    };
    assert!(
        covered.ends_with("there: \"Get it today\" 217 px too low at 0 s"),
        "{covered}"
    );
    assert!(
        small.contains("\"Free for a month\" 40 px at 0 s"),
        "{small}"
    );
    assert!(small.contains("\"Chart label\" 32 px at 0 s"), "{small}");
    assert!(
        !small.contains("decoration") && !small.contains("more"),
        "{small}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_scene_made_for_a_phone_passes() {
    let html = "<!doctype html><link rel=stylesheet href='kit/regent.css'><script \
        src='kit/regent.js'></script><section class='fill for-phone stack' id=s>\
        <h1 class=display>Every note, one place</h1><p class=body>It finds what you wrote, \
        also when you forgot where.</p><p class=caption>Free for a month</p>\
        <div style='flex:1'></div><p><span class=pill>Get it today</span></p></section>\
        <script>Regent.animate('#s',{backgroundColor:['#003','#37f']},{for:10})</script>";
    let Some(seen) = checked(html).await else {
        return;
    };
    assert!(seen.looks.is_empty(), "{:?}", seen.looks);
}

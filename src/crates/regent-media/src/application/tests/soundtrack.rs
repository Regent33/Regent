//! The master, through a real render: its loudness and peak on the finished
//! file, and a bed that stays as loud beside a loud moment as far from it.
//! Needs a browser and ffmpeg; skipped without them.

use crate::application::hearing::{hear, hear_film};
use crate::application::render::{render, sound_tests};
use crate::domain::export::{ExportFormat, VideoCodec};
use crate::infra::ffmpeg_path::resolve_ffmpeg;
use sound_tests::{level, project, ready};
use std::path::PathBuf;

/// A 10 s film with these `audio` tracks, each file made by `lavfi`.
async fn film(files: &[(&str, &str)], audio: &str) -> (tempfile::TempDir, PathBuf) {
    let src = project("undefined");
    for (name, wave) in files {
        let made = std::process::Command::new(resolve_ffmpeg().unwrap())
            .args(["-v", "error", "-f", "lavfi", "-i", wave])
            .arg(src.path().join(name))
            .status()
            .unwrap();
        assert!(made.success(), "{wave}");
    }
    let comp = format!(
        r#"{{"kind":"motion","width":320,"height":180,"fps":10,"duration_s":10,"audio":[{audio}]}}"#
    );
    std::fs::write(src.path().join("composition.json"), comp).unwrap();
    let out = src.path().join("film.mp4");
    render(src.path(), ExportFormat::Mp4(VideoCodec::H264), &out)
        .await
        .expect("renders");
    (src, out)
}

#[tokio::test(flavor = "multi_thread")]
async fn the_master_is_loud_enough_and_does_not_pump() {
    let _env = crate::infra::test_support::env_read().await;
    if !ready() {
        return;
    }
    // A soft bed for 10 s, and something loud from 4 s to 6 s.
    let files = [
        ("bed.wav", "sine=f=80:d=10,volume=0.25"),
        ("loud.wav", "anoisesrc=d=2:a=0.5:seed=1,highpass=f=1000"),
    ];
    let tracks = r#"{"file":"bed.wav"},{"file":"loud.wav","start_s":4}"#;
    let (_src, out) = film(&files, tracks).await;
    let heard = hear(&out, 10.0).await.unwrap();
    assert!((heard.lufs + 14.0).abs() <= 1.0, "{heard:?}");
    assert!(heard.peak_db < -1.0, "{heard:?}");
    assert!(heard.silences.is_empty(), "{heard:?}");
    let bed = [1.0, 2.5, 7.0, 8.5].map(|at| level(&out, at, 1.0, 80));
    let spread =
        bed.iter().copied().fold(f64::MIN, f64::max) - bed.iter().copied().fold(f64::MAX, f64::min);
    assert!(spread < 1.0, "the bed moves by {spread:.1} dB: {bed:?}");
}

/// Short clicks and nothing else can't be as loud as a song without being
/// crushed: they stay clicks, and the numbers say how loud they are.
#[tokio::test(flavor = "multi_thread")]
async fn a_few_clicks_are_not_crushed_into_a_song() {
    let _env = crate::infra::test_support::env_read().await;
    if !ready() {
        return;
    }
    let files = [("click.wav", "sine=f=900:d=0.05,volume=0.8")];
    let (_src, out) = film(&files, r#"{"file":"click.wav","start_s":2}"#).await;
    let heard = hear(&out, 10.0).await.unwrap();
    assert!(heard.peak_db < -1.0 && heard.peak_db > -8.0, "{heard:?}");
    assert!(heard.silences.len() == 2, "before and after it: {heard:?}");
}

/// The bed the `create` skill offers, as it stands there: loud enough, never
/// silent, and each of its cuts has its sound.
#[tokio::test(flavor = "multi_thread")]
async fn the_bed_in_the_skill_works_and_its_cuts_are_on_the_beat() {
    let _env = crate::infra::test_support::env_read().await;
    if !ready() {
        return;
    }
    let skill =
        include_str!("../../../../regent-skills/skills/create/references/clips-and-sound.md");
    let skill = skill.replace("\r\n", "\n");
    let bed = &skill[skill.find("<script>\nconst BPM").expect("the bed")..];
    let bed = &bed[..bed.find("</script>").unwrap()];
    let scenes: String = ["#07c", "#fc0", "#eee", "#0a6", "#222"]
        .iter()
        .enumerate()
        .map(|(i, c)| format!("<section id=s{} style='background:{c}'></section>", i + 1))
        .collect();
    let dir = tempfile::tempdir().unwrap();
    let html = format!(
        "<!doctype html><script src='kit/regent.js'></script>\
         <style>section{{position:absolute;inset:0}}</style>{scenes}{bed}</script>"
    );
    std::fs::write(dir.path().join("index.html"), html).unwrap();
    let comp = r#"{"kind":"motion","width":320,"height":180,"fps":30,"duration_s":12}"#;
    std::fs::write(dir.path().join("composition.json"), comp).unwrap();
    crate::infra::kit::install(dir.path()).unwrap();
    let out = dir.path().join("film.mp4");
    render(dir.path(), ExportFormat::Mp4(VideoCodec::H264), &out)
        .await
        .expect("renders");
    let film = hear_film(&out, 12.0).await.unwrap();
    assert!(film.faults.is_empty(), "{film:?}");
    assert!(
        (film.heard.lufs + 14.0).abs() <= 1.0 && film.heard.peak_db < -1.0,
        "{film:?}"
    );
    let at: Vec<f64> = film.cuts.iter().map(|c| c.at_s).collect();
    assert_eq!(at, [2.0, 4.0, 7.0, 10.0]);
    assert!(
        film.cuts
            .iter()
            .all(|c| c.sound_off_s.unwrap().abs() <= 0.03),
        "{film:?}"
    );
}

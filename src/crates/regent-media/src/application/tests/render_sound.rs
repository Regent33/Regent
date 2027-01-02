//! Sound made in the page (`window.__regentSound`): mixed like a file, and
//! refused in plain words, before any frame, when it is too long, throws or
//! is not an AudioBuffer. Needs a browser and ffmpeg; skipped without them.

use super::*;
use crate::domain::export::VideoCodec;
use crate::infra::browser::discover_browser;
use crate::infra::ffmpeg_path::{resolve_ffmpeg, resolve_ffprobe};

pub(crate) fn ready() -> bool {
    let ok =
        discover_browser().is_ok() && resolve_ffmpeg().is_some() && resolve_ffprobe().is_some();
    if !ok {
        eprintln!("skipped: needs a browser and ffmpeg");
    }
    ok
}

/// A 2 s motion whose page makes `sound` (the body of `__regentSound`).
pub(crate) fn project(sound: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("composition.json"),
        r#"{"kind":"motion","width":320,"height":180,"fps":10,"duration_s":2}"#,
    )
    .unwrap();
    // Moving, and not tiny: at 64x48 a screenshot can wait 20-120 s for a frame.
    let html = format!(
        "<style>div{{width:8px;height:8px;background:#fc0;animation:m 2s linear forwards}}\
         @keyframes m{{to{{transform:translateX(300px)}}}}</style><div></div>\
         <script>window.__regentSound = {sound};</script>"
    );
    std::fs::write(dir.path().join("index.html"), html).unwrap();
    dir
}

/// A tone of `secs` seconds from `OfflineAudioContext`.
fn tone(secs: u32) -> String {
    format!(
        "async () => {{ const c = new OfflineAudioContext(2, 48000 * {secs}, 48000); \
         const o = c.createOscillator(); o.frequency.value = 1000; o.connect(c.destination); \
         o.start(); return c.startRendering(); }}"
    )
}

/// The mean level (dB) of `out`'s sound from `from` for `len` seconds, in the
/// band around `hz`: what is heard there, not only how long the track is
/// (critic I9: `apad,atrim` makes every soundtrack the right length).
pub(crate) fn level(out: &Path, from: f64, len: f64, hz: u32) -> f64 {
    let band = format!("bandpass=f={hz}:width_type=q:w=4,volumedetect");
    let run = std::process::Command::new(resolve_ffmpeg().unwrap())
        .args([
            "-hide_banner",
            "-ss",
            &from.to_string(),
            "-t",
            &len.to_string(),
            "-i",
        ])
        .arg(out)
        .args(["-map", "0:a:0", "-af", &band, "-f", "null", "-"])
        .output()
        .unwrap();
    let log = String::from_utf8_lossy(&run.stderr);
    log.lines()
        .find_map(|l| l.split("mean_volume: ").nth(1))
        .and_then(|v| v.trim_end_matches(" dB").trim().parse().ok())
        .unwrap_or_else(|| panic!("no level for {from}+{len} s: {log}"))
}

async fn mp4(dir: &Path) -> (PathBuf, Result<RenderReport, MediaError>, tempfile::TempDir) {
    let dst = tempfile::tempdir().unwrap();
    let out = dst.path().join("a.mp4");
    let done = render(dir, ExportFormat::Mp4(VideoCodec::H264), &out).await;
    (out, done, dst)
}

#[tokio::test(flavor = "multi_thread")]
async fn page_sound_is_mixed_and_probed() {
    let _env = crate::infra::test_support::env_read().await;
    if !ready() {
        return;
    }
    let src = project(&tone(2));
    let (out, done, _dst) = mp4(src.path()).await;
    let report = done.expect("renders");
    assert!(report.probe.unwrap().has_audio);
    let audio = std::process::Command::new(resolve_ffprobe().unwrap())
        .args(["-v", "error", "-select_streams", "a:0"])
        .args([
            "-show_entries",
            "stream=codec_name,duration",
            "-of",
            "csv=p=0",
        ])
        .arg(&out)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&audio.stdout);
    let (codec, secs) = text.trim().split_once(',').unwrap();
    assert_eq!(codec, "aac", "{text}");
    let secs: f64 = secs.parse().unwrap();
    assert!((secs - 2.0).abs() < 0.1, "{secs} s of sound");
    // The tone is really there, not 2 s of padded silence.
    let tone = level(&out, 0.2, 1.6, 1000);
    assert!(tone > -30.0, "the page's tone is at {tone} dB");
}

#[tokio::test(flavor = "multi_thread")]
async fn page_sound_over_the_cap_is_refused_before_any_frame() {
    let _env = crate::infra::test_support::env_read().await;
    if !ready() {
        return;
    }
    let src = project(&tone(121));
    let (out, done, dst) = mp4(src.path()).await;
    let err = done.unwrap_err();
    assert!(matches!(err, MediaError::Page(_)), "{err}");
    assert!(err.to_string().contains("120 s"), "{err}");
    assert!(!out.exists());
    assert_eq!(
        std::fs::read_dir(dst.path()).unwrap().count(),
        0,
        "no partial file"
    );
}

/// The whole graph through a real ffmpeg: an in-point, fades, a 0.5 s bed
/// looped to the end and ducked under a voice, then the master. Measured by
/// band: the voice is 300 Hz, the bed 80 Hz.
#[tokio::test(flavor = "multi_thread")]
async fn a_looped_ducked_bed_renders_to_the_length() {
    let _env = crate::infra::test_support::env_read().await;
    if !ready() {
        return;
    }
    let src = project("undefined");
    for (name, wave) in [
        ("voice.wav", "sine=f=300:d=3"),
        ("bed.wav", "sine=f=80:d=0.5"),
    ] {
        let made = std::process::Command::new(resolve_ffmpeg().unwrap())
            .args(["-v", "error", "-f", "lavfi", "-i", wave])
            .arg(src.path().join(name))
            .status()
            .unwrap();
        assert!(made.success());
    }
    let comp = r#"{"kind":"motion","width":320,"height":180,"fps":10,"duration_s":2,"audio":[
        {"file":"voice.wav","start_s":0.5,"from_s":1,"to_s":2,"fade_in_s":0.2,"fade_out_s":0.2},
        {"file":"bed.wav","loop":true,"duck":true,"volume":0.5,"fade_out_s":0.5}]}"#;
    std::fs::write(src.path().join("composition.json"), comp).unwrap();
    let (out, done, _dst) = mp4(src.path()).await;
    assert!(done.expect("renders").probe.unwrap().has_audio);
    let audio = std::process::Command::new(resolve_ffprobe().unwrap())
        .args(["-v", "error", "-select_streams", "a:0", "-show_entries"])
        .args(["stream=duration", "-of", "csv=p=0"])
        .arg(&out)
        .output()
        .unwrap();
    let secs: f64 = String::from_utf8_lossy(&audio.stdout)
        .trim()
        .parse()
        .unwrap();
    assert!((secs - 2.0).abs() < 0.1, "{secs} s of sound");
    // The voice starts at its start_s: an input offset (-itsoffset) that the
    // mix drops would put it at 0 s.
    let (before, during) = (level(&out, 0.0, 0.4, 300), level(&out, 0.7, 0.5, 300));
    assert!(
        before < -30.0 && during > -20.0,
        "voice {before} dB, then {during} dB"
    );
    // The bed dips under the voice, and loops: a 0.5 s file still plays at 1.5 s.
    let (alone, under) = (level(&out, 0.0, 0.4, 80), level(&out, 0.8, 0.5, 80));
    assert!(
        under < alone - 5.0,
        "bed {alone} dB alone, {under} dB under the voice"
    );
    let late = level(&out, 1.5, 0.4, 80);
    assert!(late > -35.0, "the bed at 1.5 s is at {late} dB");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_throwing_page_sound_names_its_error() {
    let _env = crate::infra::test_support::env_read().await;
    if !ready() {
        return;
    }
    let src = project("() => { throw new Error('no synth here') }");
    let err = mp4(src.path()).await.1.unwrap_err().to_string();
    assert!(
        err.contains("no synth here") && err.contains("__regentSound"),
        "{err}"
    );
    let src = project("async () => 42");
    let err = mp4(src.path()).await.1.unwrap_err().to_string();
    assert!(err.contains("AudioBuffer"), "{err}");
}

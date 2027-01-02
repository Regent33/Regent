//! Round trips through a real ffmpeg for the D2 operations: a green screen
//! keyed to a transparent WebM, and a crossfaded join of the right length.

use super::*;
use crate::infra::ffmpeg_path::{resolve_ffmpeg, resolve_ffprobe};
use crate::infra::probe_run::sample_alpha;

fn ready() -> bool {
    let ok = resolve_ffmpeg().is_some() && resolve_ffprobe().is_some();
    if !ok {
        eprintln!("skipped: needs ffmpeg and ffprobe");
    }
    ok
}

fn make(args: &[&str], out: &Path) {
    let done = std::process::Command::new(resolve_ffmpeg().unwrap())
        .args(["-v", "error", "-y"])
        .args(args)
        .arg(out)
        .output()
        .unwrap();
    assert!(
        done.status.success(),
        "{}",
        String::from_utf8_lossy(&done.stderr)
    );
}

fn ops(json: &str) -> Vec<EditOp> {
    serde_json::from_str(json).unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn green_screen_round_trip() {
    let _env = crate::infra::test_support::env_read().await;
    if !ready() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let clip = dir.path().join("green.mp4");
    let scene = "color=c=0x00ff00:s=160x90:r=10:d=1,drawbox=x=60:y=30:w=40:h=30:color=red:t=fill";
    make(&["-f", "lavfi", "-i", scene, "-pix_fmt", "yuv420p"], &clip);
    let out = dir.path().join("keyed.webm");
    let chain = ops(r##"[{"op":"chroma_key","color":"#00ff00","similarity":0.2}]"##);
    let r = run_edit(&[clip], &chain, ExportFormat::Webm, &out, false)
        .await
        .expect("keys");
    assert!(r.probe.alpha, "{:?}", r.probe);
    assert!(sample_alpha(&out, 0.5).await.unwrap(), "the green is gone");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_faded_concat_has_the_right_length() {
    let _env = crate::infra::test_support::env_read().await;
    if !ready() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = (dir.path().join("a.mp4"), dir.path().join("b.mp4"));
    // Clip a's sound (440 Hz) stops at 1 s, before its picture does.
    let tone = [
        "-f",
        "lavfi",
        "-i",
        "sine=duration=1",
        "-pix_fmt",
        "yuv420p",
    ];
    make(
        &[
            &[
                "-f",
                "lavfi",
                "-i",
                "testsrc=size=160x90:rate=10:duration=2",
            ][..],
            &tone,
        ]
        .concat(),
        &a,
    );
    make(
        &[
            "-f",
            "lavfi",
            "-i",
            "testsrc2=size=160x90:rate=10:duration=3",
            "-f",
            "lavfi",
            "-i",
            "sine=f=1000:d=3",
            "-pix_fmt",
            "yuv420p",
        ],
        &b,
    );
    let chain =
        ops(r#"[{"op":"concat","ranges":[[0,2],[0.5,3]],"transition":"dissolve","duration":0.5}]"#);
    let out = dir.path().join("joined.mp4");
    let mp4 = ExportFormat::Mp4(crate::domain::export::VideoCodec::H264);
    let r = run_edit(&[a, b], &chain, mp4, &out, false)
        .await
        .expect("joins");
    // 2 s + 2.5 s, less the 0.5 s they overlap.
    assert!((r.probe.duration_s() - 4.0).abs() <= 0.1, "{:?}", r.probe);
    assert!(r.probe.has_audio);
    // Clip b's sound (1000 Hz) comes in with its picture at 1.5 s. Faded
    // against a's real 1 s end, it came in at 0.5 s (critic M1).
    let level = crate::application::render::sound_tests::level;
    let (early, late) = (level(&out, 0.6, 0.7, 1000), level(&out, 2.5, 1.0, 1000));
    assert!(
        early < -30.0 && late > -25.0,
        "b's sound: {early} dB early, {late} dB late"
    );
}

/// A voice far too quiet, with one loud word: levelled by one gain, held
/// under the peak, and the report says what came out.
#[tokio::test(flavor = "multi_thread")]
async fn loudnorm_reaches_its_target_and_says_what_it_measured() {
    let _env = crate::infra::test_support::env_read().await;
    if !ready() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let clip = dir.path().join("talk.mp4");
    make(
        &[
            "-f",
            "lavfi",
            "-i",
            "testsrc=size=320x180:rate=10:duration=8",
            "-f",
            "lavfi",
            "-i",
            "anoisesrc=d=6:a=0.02:seed=1,volume='if(between(t,2,2.3),5,1)':eval=frame",
        ],
        &clip,
    );
    for (ask, want) in [
        (r#"[{"op":"loudnorm"}]"#, -14.0),
        (r#"[{"op":"loudnorm","target":-20}]"#, -20.0),
    ] {
        let out = dir.path().join(format!("out{want}.mp4"));
        let done = run_edit(
            std::slice::from_ref(&clip),
            &ops(ask),
            ExportFormat::Mp4(VideoCodec::H264),
            &out,
            false,
        )
        .await
        .expect("edits");
        let sound = done.sound.expect("measured");
        assert!((sound.lufs - want).abs() <= 1.0, "{want}: {sound:?}");
        assert!(sound.peak_db < -1.0, "{sound:?}");
        assert_eq!(sound.silences, [[6.0, 8.0]], "the clip's last 2 s are mute");
    }
    // Only the picture changed: nothing is measured.
    let out = dir.path().join("small.mp4");
    let ask = ops(r#"[{"op":"resize","width":160,"height":90}]"#);
    let done = run_edit(
        &[clip],
        &ask,
        ExportFormat::Mp4(VideoCodec::H264),
        &out,
        false,
    )
    .await
    .unwrap();
    assert!(done.sound.is_none());
}

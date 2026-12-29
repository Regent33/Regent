use super::*;
use crate::domain::export::VideoCodec;
use crate::infra::ffmpeg_path::resolve_ffmpeg;

const MP4: ExportFormat = ExportFormat::Mp4(VideoCodec::H264);

fn ready() -> bool {
    if resolve_ffmpeg().is_none() || crate::infra::ffmpeg_path::resolve_ffprobe().is_none() {
        eprintln!("skipped: needs ffmpeg and ffprobe");
        return false;
    }
    true
}

fn ffmpeg_sync(args: &[&str]) {
    let out = std::process::Command::new(resolve_ffmpeg().unwrap())
        .args(["-v", "error", "-y"])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn ops(json: &str) -> Vec<EditOp> {
    serde_json::from_str(json).unwrap()
}

/// Two 2 s clips in a folder whose name has a space and an apostrophe: the
/// first 320x180 with a tone, the second 160x90 and silent.
fn clips(dir: &Path) -> Vec<PathBuf> {
    let (a, b) = (dir.join("a clip.mp4"), dir.join("b clip.mp4"));
    let p = |x: &PathBuf| x.to_string_lossy().into_owned();
    ffmpeg_sync(&[
        "-f",
        "lavfi",
        "-i",
        "testsrc=size=320x180:rate=10:duration=2",
        "-f",
        "lavfi",
        "-i",
        "sine=duration=2",
        "-shortest",
        "-pix_fmt",
        "yuv420p",
        &p(&a),
    ]);
    ffmpeg_sync(&[
        "-f",
        "lavfi",
        "-i",
        "testsrc2=size=160x90:rate=10:duration=2",
        "-pix_fmt",
        "yuv420p",
        &p(&b),
    ]);
    vec![a, b]
}

#[tokio::test(flavor = "multi_thread")]
async fn trim_concat_caption_round_trip() {
    let _env = crate::infra::test_support::env_read().await;
    if !ready() {
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("it's a folder");
    std::fs::create_dir_all(&dir).unwrap();
    let inputs = clips(&dir);
    let srt = dir.join("my captions.srt");
    std::fs::write(&srt, "1\n00:00:00,000 --> 00:00:02,000\nhello there\n").unwrap();
    let chain = format!(
        r#"[{{"op":"concat"}},{{"op":"trim","start":0.5,"end":3.5}},{{"op":"captions","file":{:?}}}]"#,
        srt.to_string_lossy()
    );
    let out = dir.join("done.mp4");
    let report = run_edit(&inputs, &ops(&chain), MP4, &out, false)
        .await
        .expect("edits");
    let p = &report.probe;
    assert_eq!(report.steps, 3);
    assert!((p.duration_s() - 3.0).abs() <= 0.1, "{p:?}");
    assert_eq!((p.width, p.height, p.has_audio), (320, 180, true), "{p:?}");
    // The silent clip got silence, so the audio is as long as the picture.
    assert!(out.is_file());
}

#[tokio::test(flavor = "multi_thread")]
async fn overlay_cut_speed_and_a_gif_transcode_run() {
    let _env = crate::infra::test_support::env_read().await;
    if !ready() {
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let inputs = clips(root.path());
    let logo = root.path().join("logo.png");
    ffmpeg_sync(&[
        "-f",
        "lavfi",
        "-i",
        "color=red:s=32x32",
        "-frames:v",
        "1",
        &logo.to_string_lossy(),
    ]);
    let chain = format!(
        r#"[{{"op":"overlay","input":{:?},"x":10,"y":10,"start":0.5,"end":1}},
            {{"op":"cut","start":0.5,"end":1}},{{"op":"speed","factor":2}},
            {{"op":"audio_fade","fade_in":0.1}},{{"op":"transcode","format":"gif"}}]"#,
        logo.to_string_lossy()
    );
    let out = root.path().join("o.gif");
    let r = run_edit(&inputs[..1], &ops(&chain), MP4, &out, false)
        .await
        .expect("edits");
    // 20 frames, 0.5 s cut leaves 15, doubling the speed leaves about 8.
    assert_eq!(r.probe.codec, "gif");
    assert!((7..=9).contains(&r.probe.frames), "{:?}", r.probe);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_output_never_overwrites_an_input_or_a_file() {
    let root = tempfile::tempdir().unwrap();
    let input = root.path().join("in.mp4");
    std::fs::write(&input, b"not a video").unwrap();
    let again = run_edit(
        std::slice::from_ref(&input),
        &ops(r#"[{"op":"mute"}]"#),
        MP4,
        &input,
        false,
    )
    .await;
    assert!(again.unwrap_err().to_string().contains("overwrite"));
    assert_eq!(std::fs::read(&input).unwrap(), b"not a video");
    let other = root.path().join("exists.mp4");
    std::fs::write(&other, b"mine").unwrap();
    let e = run_edit(&[input], &ops(r#"[{"op":"mute"}]"#), MP4, &other, false)
        .await
        .unwrap_err();
    assert!(e.to_string().contains("already exists"), "{e}");
    assert_eq!(std::fs::read(&other).unwrap(), b"mine");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_chain_is_checked_before_anything_runs() {
    let root = tempfile::tempdir().unwrap();
    let a = root.path().join("a.mp4");
    std::fs::write(&a, b"x").unwrap();
    let out = root.path().join("o.mp4");
    let two = [a.clone(), a.clone()];
    let msg = |inputs: &[PathBuf], json: &str| {
        let o = out.clone();
        let ops = ops(json);
        let inputs = inputs.to_vec();
        async move {
            run_edit(&inputs, &ops, MP4, &o, false)
                .await
                .unwrap_err()
                .to_string()
        }
    };
    assert!(
        msg(std::slice::from_ref(&a), "[]")
            .await
            .contains("at least one")
    );
    assert!(
        msg(&two, r#"[{"op":"mute"}]"#)
            .await
            .contains("only a concat")
    );
    assert!(
        msg(std::slice::from_ref(&a), r#"[{"op":"concat"}]"#)
            .await
            .contains("two or more")
    );
    assert!(
        msg(&two, r#"[{"op":"mute"},{"op":"concat"}]"#)
            .await
            .contains("first")
    );
    let gone = root.path().join("gone.mp4");
    assert!(
        msg(&[gone], r#"[{"op":"mute"}]"#)
            .await
            .contains("not found")
    );
}

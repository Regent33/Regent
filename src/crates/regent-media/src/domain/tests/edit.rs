use super::*;
use crate::domain::export::VideoCodec;
use std::path::PathBuf;

pub(super) fn probe(audio: bool) -> ProbeReport {
    ProbeReport {
        codec: "h264".into(),
        width: 640,
        height: 360,
        fps: 10.0,
        frames: 100, // 10 s
        pix_fmt: "yuv420p".into(),
        alpha: false,
        has_audio: audio,
    }
}

pub(super) fn encoders() -> BTreeSet<String> {
    ["libx264", "libx265", "prores_ks", "libvpx-vp9"]
        .map(String::from)
        .into()
}

pub(super) fn run(op: &EditOp, audio: bool) -> Result<String, MediaError> {
    run_to(op, audio, ExportFormat::Mp4(VideoCodec::H264))
}

pub(super) fn run_to(op: &EditOp, audio: bool, fmt: ExportFormat) -> Result<String, MediaError> {
    let enc = encoders();
    let t = Target {
        fmt,
        encoders: &enc,
    };
    edit_args(
        op,
        &PathBuf::from("in.mp4"),
        &PathBuf::from("out.mp4"),
        &probe(audio),
        &t,
    )
    .map(|a| a.join(" "))
}

pub(super) fn ops(json: &str) -> Vec<EditOp> {
    serde_json::from_str(json).unwrap()
}

/// `text` with each `LOCAL` spelled out as [`LOCAL_ONLY`].
pub(super) fn local(text: &str) -> String {
    text.replace("LOCAL", &crate::domain::export::LOCAL_ONLY.join(" "))
}

pub(super) fn has(a: &str, parts: &[&str]) {
    for p in parts {
        assert!(a.contains(p), "{p} in {a}");
    }
}

#[test]
fn edit_args_trim_and_cut() {
    let trim = run(&ops(r#"[{"op":"trim","start":1.5,"end":4}]"#)[0], true).unwrap();
    has(
        &trim,
        &["-i in.mp4", "-ss 1.5 -to 4", "-c:a aac", "-c:v libx264"],
    );
    assert!(trim.ends_with("out.mp4"));
    let cut = run(&ops(r#"[{"op":"cut","start":2,"end":3}]"#)[0], true).unwrap();
    has(
        &cut,
        &[
            "[0:v]trim=start=0:end=2,setpts=PTS-STARTPTS[v0]",
            "[0:v]trim=start=3,setpts",
            "[0:a]atrim=start=3",
            "concat=n=2:v=1:a=1[v][a]",
            "-map [v] -map [a]",
        ],
    );
    let silent = run(&ops(r#"[{"op":"cut","start":0,"end":3}]"#)[0], false).unwrap();
    has(&silent, &["concat=n=1:v=1:a=0[v]"]);
    assert!(!silent.contains("0:a?"), "{silent}");
    assert!(!silent.contains("atrim"));
    let all = run(&ops(r#"[{"op":"cut","start":0,"end":10}]"#)[0], true)
        .unwrap_err()
        .to_string();
    assert!(all.contains("whole clip"), "{all}");
}

#[test]
fn times_must_be_finite_ordered_and_inside_the_clip() {
    for json in [
        r#"[{"op":"trim","start":-1,"end":4}]"#,
        r#"[{"op":"trim","start":4,"end":4}]"#,
        r#"[{"op":"trim","start":5,"end":2}]"#,
        r#"[{"op":"trim","start":0,"end":10.5}]"#,
        r#"[{"op":"cut","start":1,"end":99}]"#,
    ] {
        assert!(run(&ops(json)[0], true).is_err(), "{json}");
    }
    let nan = EditOp::Trim {
        start: f64::NAN,
        end: 2.0,
    };
    assert!(run(&nan, true).is_err());
    assert!(run(&ops(r#"[{"op":"trim","start":0,"end":10}]"#)[0], true).is_ok());
}

#[test]
fn edit_args_crop_resize_speed_fps() {
    has(
        &run(
            &ops(r#"[{"op":"crop","x":10,"y":20,"width":320,"height":180}]"#)[0],
            true,
        )
        .unwrap(),
        &["-vf crop=320:180:10:20"],
    );
    for bad in [
        r#"[{"op":"crop","x":400,"y":0,"width":320,"height":180}]"#,
        r#"[{"op":"crop","x":0,"y":0,"width":321,"height":180}]"#,
        // x + width passes u32: an error, never a panic or a wrap (critic M6).
        r#"[{"op":"crop","x":4294967294,"y":0,"width":320,"height":180}]"#,
        r#"[{"op":"crop","x":0,"y":4294967294,"width":320,"height":180}]"#,
    ] {
        assert!(run(&ops(bad)[0], true).is_err(), "{bad}");
    }
    has(
        &run(
            &ops(r#"[{"op":"resize","width":1280,"height":720}]"#)[0],
            true,
        )
        .unwrap(),
        &["-vf scale=1280:720"],
    );
    for bad in [(1281, 720), (3842, 2160), (4096, 4096), (8, 8)] {
        let op = EditOp::Resize {
            width: bad.0,
            height: bad.1,
        };
        assert!(run(&op, true).is_err(), "{bad:?}");
    }
    let fast = run(&EditOp::Speed { factor: 2.0 }, true).unwrap();
    has(&fast, &["-vf setpts=PTS/2", "-af atempo=2"]);
    has(
        &run(&EditOp::Speed { factor: 0.25 }, true).unwrap(),
        &["atempo=0.5,atempo=0.5"],
    );
    assert!(
        !run(&EditOp::Speed { factor: 2.0 }, false)
            .unwrap()
            .contains("-af")
    );
    for bad in [0.2, 4.5, f64::NAN] {
        assert!(run(&EditOp::Speed { factor: bad }, true).is_err());
    }
    has(
        &run(&EditOp::Fps { fps: 24 }, true).unwrap(),
        &["-vf fps=24"],
    );
    assert!(run(&EditOp::Fps { fps: 61 }, true).is_err());
    assert!(run(&EditOp::Fps { fps: 0 }, true).is_err());
}

#[test]
fn edit_args_overlay_captions_and_audio() {
    let o = run(
        &ops(r#"[{"op":"overlay","input":"/x/logo.png","x":-5,"y":10,"start":1,"end":2.5}]"#)[0],
        true,
    )
    .unwrap();
    has(
        &o,
        &[
            &local("LOCAL -i in.mp4 LOCAL -i /x/logo.png"),
            "[0:v][1:v]overlay=-5:10:enable='between(t,1,2.5)'[v]",
            "-map [v] -map 0:a?",
        ],
    );
    let plain = run(
        &ops(r#"[{"op":"overlay","input":"/x/l.png","x":0,"y":0}]"#)[0],
        false,
    )
    .unwrap();
    assert!(
        plain.contains("overlay=0:0[v]") && !plain.contains("enable"),
        "{plain}"
    );
    let c = run(
        &ops(r#"[{"op":"captions","file":"/x/a.srt","font_size":28}]"#)[0],
        true,
    )
    .unwrap();
    has(&c, &["-vf subtitles=captions.srt:force_style=FontSize=28"]);
    assert!(run(&ops(r#"[{"op":"captions","file":"/x/a.txt"}]"#)[0], true).is_err());
    let r = run(
        &ops(r#"[{"op":"audio_replace","input":"/x/m.mp3"}]"#)[0],
        true,
    )
    .unwrap();
    has(&r, &["-i /x/m.mp3", "-t 10.000000", "-map 0:v -map 1:a"]);
    let mix = run(
        &ops(r#"[{"op":"audio_mix","input":"/x/m.mp3","volume":0.4}]"#)[0],
        true,
    )
    .unwrap();
    has(
        &mix,
        &[
            "[1:a]volume=0.4[m];[0:a][m]amix=inputs=2:normalize=0:duration=first[a]",
            "-map 0:v -map [a]",
        ],
    );
    let mix_silent = run(&ops(r#"[{"op":"audio_mix","input":"/x/m.mp3"}]"#)[0], false).unwrap();
    has(&mix_silent, &["[1:a]volume=1[a]"]);
    assert!(
        run(
            &ops(r#"[{"op":"audio_mix","input":"/x/m.mp3","volume":11}]"#)[0],
            true
        )
        .is_err()
    );
    let mute = run(&EditOp::Mute, true).unwrap();
    assert!(mute.contains("-an") && !mute.contains("-c:a"), "{mute}");
    let fade = run(
        &EditOp::AudioFade {
            fade_in: Some(1.0),
            fade_out: Some(2.0),
        },
        true,
    )
    .unwrap();
    has(
        &fade,
        &["-af afade=t=in:st=0:d=1,afade=t=out:st=8.000000:d=2"],
    );
    assert!(
        run(
            &EditOp::AudioFade {
                fade_in: Some(1.0),
                fade_out: None
            },
            false
        )
        .is_err()
    );
    assert!(
        run(
            &EditOp::AudioFade {
                fade_in: None,
                fade_out: None
            },
            true
        )
        .is_err()
    );
}

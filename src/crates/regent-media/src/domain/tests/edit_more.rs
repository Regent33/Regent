use super::tests::{encoders, has, local, ops, probe, run_to};
use super::*;
use crate::domain::export::VideoCodec;
use std::path::PathBuf;

/// A plain join: `{"op":"concat"}`.
fn join() -> EditOp {
    EditOp::Concat {
        ranges: None,
        transition: None,
        duration: None,
    }
}

#[test]
fn a_gif_target_runs_its_palette_last_even_after_a_graph() {
    let g = run_to(&EditOp::Fps { fps: 12 }, false, ExportFormat::Gif).unwrap();
    has(
        &g,
        &["-vf fps=12,split[a][b];[a]palettegen", "-an", "-loop 0"],
    );
    let cut = run_to(
        &ops(r#"[{"op":"cut","start":2,"end":3}]"#)[0],
        false,
        ExportFormat::Gif,
    )
    .unwrap();
    has(
        &cut,
        &[
            "concat=n=2:v=1:a=0[v];[v]split[a][b]",
            "paletteuse=alpha_threshold=128[vout]",
            "-map [vout]",
        ],
    );
}

#[test]
fn a_windows_path_with_spaces_and_an_apostrophe_survives_captions() {
    let input = PathBuf::from(r"C:\Users\Ana Lee\it's a clip.mp4");
    let out = PathBuf::from(r"C:\Users\Ana Lee\Regent\out put.mp4");
    let op = EditOp::Captions {
        file: r"C:\Users\Ana Lee\it's captions.srt".into(),
        font_size: None,
    };
    let enc = encoders();
    let t = Target {
        fmt: ExportFormat::Mp4(VideoCodec::H264),
        encoders: &enc,
    };
    let args = edit_args(&op, &input, &out, &probe(true), &t).unwrap();
    // The paths are whole arguments of their own, never part of a filter string.
    assert!(args.contains(&input.to_string_lossy().into_owned()));
    assert_eq!(args.last().unwrap(), &out.to_string_lossy());
    let vf = args.iter().position(|a| a == "-vf").unwrap() + 1;
    assert_eq!(args[vf], "subtitles=captions.srt");
    let leaked = args.iter().filter(|a| {
        a.contains("Ana") && **a != input.to_string_lossy() && **a != out.to_string_lossy()
    });
    assert_eq!(leaked.count(), 0);
    assert_eq!(staged_captions_name(&op).as_deref(), Some("captions.srt"));
}

#[test]
fn concat_normalises_to_the_first_input_and_fills_silence() {
    let (a, mut b) = (probe(true), probe(false));
    b.width = 1280;
    b.frames = 50;
    let enc = encoders();
    let t = Target {
        fmt: ExportFormat::Mp4(VideoCodec::H264),
        encoders: &enc,
    };
    let inputs = [PathBuf::from("a.mp4"), PathBuf::from("b.mp4")];
    let args = concat_args(
        &inputs,
        &[a.clone(), b],
        &join(),
        &PathBuf::from("o.mp4"),
        &t,
    )
    .unwrap()
    .join(" ");
    has(
        &args,
        &[
            &local("LOCAL -i a.mp4 LOCAL -i b.mp4"),
            "[1:v]scale=640:360:force_original_aspect_ratio=decrease,pad=640:360:(ow-iw)/2:(oh-ih)/2,setsar=1,fps=10,format=yuv420p[v1]",
            "[0:a]aresample=48000",
            "anullsrc=r=48000:cl=stereo:d=5.000000[a1]",
            "[v0][a0][v1][a1]concat=n=2:v=1:a=1[v][a]",
            "-map [v] -map [a]",
        ],
    );
    let none = concat_args(
        &inputs,
        &[probe(false), probe(false)],
        &join(),
        &PathBuf::from("o.mp4"),
        &t,
    )
    .unwrap()
    .join(" ");
    assert!(
        none.contains("concat=n=2:v=1:a=0[v]") && !none.contains("anullsrc"),
        "{none}"
    );
    assert!(concat_args(&inputs[..1], &[a], &join(), &PathBuf::from("o.mp4"), &t).is_err());
    assert!(
        super::tests::run(&join(), true)
            .unwrap_err()
            .to_string()
            .contains("first")
    );
}

#[test]
fn ops_parse_from_json_and_unknown_fields_are_refused() {
    let all = ops(r#"[{"op":"concat"},{"op":"mute"},{"op":"transcode","format":"mov"}]"#);
    assert_eq!(all[0], join());
    assert!(
        serde_json::from_str::<Vec<EditOp>>(r#"[{"op":"trim","start":1,"end":2,"raw":"-x"}]"#)
            .is_err()
    );
    assert!(serde_json::from_str::<Vec<EditOp>>(r#"[{"op":"ffmpeg","args":"-x"}]"#).is_err());
    let start = ExportFormat::Mp4(VideoCodec::H264);
    assert_eq!(final_format(&all, start).unwrap(), ExportFormat::Mov);
    assert_eq!(final_format(&all[..2], start).unwrap(), start);
    let mut ov = ops(r#"[{"op":"overlay","input":"a.png","x":0,"y":0}]"#);
    *ov[0].path_mut().unwrap() = "/abs/a.png".into();
    assert!(matches!(&ov[0], EditOp::Overlay { input, .. } if input == "/abs/a.png"));
    assert!(EditOp::Mute.clone().path_mut().is_none());
}

#[test]
fn with_no_format_an_alpha_input_keeps_its_own_and_the_rest_become_mp4() {
    let (plain, mut alpha) = (probe(false), probe(false));
    alpha.alpha = true;
    let mp4 = ExportFormat::Mp4(VideoCodec::H264);
    for (name, p, want) in [
        ("a.mov", &alpha, ExportFormat::Mov),
        ("A.MOV", &alpha, ExportFormat::Mov),
        ("a.webm", &alpha, ExportFormat::Webm),
        ("a.mov", &plain, mp4),
        ("a.webm", &plain, mp4),
        ("a.mp4", &plain, mp4),
    ] {
        assert_eq!(
            default_format(std::path::Path::new(name), p),
            want,
            "{name}"
        );
    }
}

/// Every `-i` may read local files only (critic M8): a crafted playlist or
/// list inside an input can name no URL, whatever this ffmpeg build allows.
#[test]
fn every_input_is_limited_to_local_files() {
    let enc = encoders();
    let t = Target {
        fmt: ExportFormat::Mp4(VideoCodec::H264),
        encoders: &enc,
    };
    let (a, b) = (PathBuf::from("a.mp4"), PathBuf::from("b.mp4"));
    let o = PathBuf::from("o.mp4");
    let mut runs = vec![
        concat_args(
            &[a.clone(), b],
            &[probe(true), probe(true)],
            &join(),
            &o,
            &t,
        )
        .unwrap(),
    ];
    for op in ops(
        r#"[{"op":"trim","start":0,"end":1},{"op":"overlay","input":"/x/l.png","x":0,"y":0},
        {"op":"audio_replace","input":"/x/m.mp3"},{"op":"audio_mix","input":"/x/m.mp3"}]"#,
    ) {
        runs.push(edit_args(&op, &a, &o, &probe(true), &t).unwrap());
    }
    for args in runs {
        let inputs: Vec<usize> = (0..args.len()).filter(|&i| args[i] == "-i").collect();
        assert!(!inputs.is_empty(), "{args:?}");
        for i in inputs {
            assert_eq!(
                args[i - 4..i],
                crate::domain::export::LOCAL_ONLY,
                "{args:?}"
            );
        }
    }
}

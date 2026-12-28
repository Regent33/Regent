use super::tests::{encoders, has, ops, probe};
use super::*;
use crate::domain::export::VideoCodec;
use std::path::PathBuf;

/// Three inputs, `secs` long each, joined by `op` into an mp4.
fn join(op: &str, secs: [u64; 3]) -> Result<String, MediaError> {
    let probes: Vec<ProbeReport> = secs
        .iter()
        .map(|s| {
            let mut p = probe(true);
            p.frames = s * 10;
            p
        })
        .collect();
    let inputs: Vec<PathBuf> = ["a.mp4", "b.mp4", "c.mp4"].map(PathBuf::from).into();
    let enc = encoders();
    let t = Target {
        fmt: ExportFormat::Mp4(VideoCodec::H264),
        encoders: &enc,
    };
    let op = &ops(&format!("[{op}]"))[0];
    concat_args(&inputs, &probes, op, &PathBuf::from("o.mp4"), &t).map(|a| a.join(" "))
}

#[test]
fn concat_with_a_fade_offsets_each_xfade_by_the_clips_before_it() {
    let args = join(
        r#"{"op":"concat","transition":"fade","duration":0.5}"#,
        [2, 3, 4],
    )
    .unwrap();
    has(
        &args,
        &[
            // Each join starts where the clips so far end, less the fades already taken.
            "[v0][v1]xfade=transition=fade:duration=0.5:offset=1.500000[x1]",
            "[x1][v2]xfade=transition=fade:duration=0.5:offset=4.000000[v]",
            "[a0][a1]acrossfade=d=0.5[y1]",
            "[y1][a2]acrossfade=d=0.5[a]",
            "-map [v] -map [a]",
        ],
    );
    assert!(!args.contains("concat=n="), "{args}");
    // No transition: the plain join, as before.
    let plain = join(r#"{"op":"concat"}"#, [2, 3, 4]).unwrap();
    assert!(plain.contains("concat=n=3:v=1:a=1[v][a]"), "{plain}");
}

#[test]
fn concat_ranges_trim_each_input() {
    let op = r#"{"op":"concat","ranges":[[0.5,1.5],[0,2],[1,3]],"transition":"wipeleft","duration":0.25}"#;
    let args = join(op, [2, 3, 4]).unwrap();
    has(
        &args,
        &[
            "[0:v]trim=start=0.5:end=1.5,setpts=PTS-STARTPTS,scale=",
            "[2:a]atrim=start=1:end=3,asetpts=PTS-STARTPTS,aresample=48000",
            // Offsets follow the trimmed lengths: 1 s, then 1 + 2 s.
            "offset=0.750000[x1]",
            "offset=2.500000[v]",
        ],
    );
    let short = join(r#"{"op":"concat","ranges":[[0,1],[0,1]]}"#, [2, 3, 4]);
    assert!(
        short
            .unwrap_err()
            .to_string()
            .contains("one [start, end] per input")
    );
    let past = join(r#"{"op":"concat","ranges":[[0,1],[0,9],[0,1]]}"#, [2, 3, 4]);
    assert!(past.unwrap_err().to_string().contains("past the end"));
}

#[test]
fn a_transition_longer_than_a_clip_is_refused() {
    let long = join(
        r#"{"op":"concat","transition":"dissolve","duration":2}"#,
        [2, 3, 4],
    );
    let err = long.unwrap_err().to_string();
    assert!(
        err.contains("longer than") && err.contains("clip 1"),
        "{err}"
    );
    for (op, why) in [
        (r#"{"op":"concat","transition":"spin"}"#, "fade, fadeblack"),
        (
            r#"{"op":"concat","transition":"fade","duration":3}"#,
            "0.1 to 2",
        ),
        (r#"{"op":"concat","duration":1}"#, "needs a transition"),
    ] {
        let err = join(op, [5, 5, 5]).unwrap_err().to_string();
        assert!(err.contains(why), "{op}: {err}");
    }
    // A default fade of half a second.
    let fade = join(r#"{"op":"concat","transition":"fadeblack"}"#, [2, 2, 2]).unwrap();
    assert!(
        fade.contains("transition=fadeblack:duration=0.5:"),
        "{fade}"
    );
    // Each clip's sound is padded and cut to its picture (critic M1).
    assert!(fade.contains("apad,atrim=end=2.000000[a1]"), "{fade}");
    // A middle clip shorter than its two fades would blend three clips.
    let short = join(
        r#"{"op":"concat","transition":"fade","duration":1.5}"#,
        [5, 2, 5],
    );
    let err = short.unwrap_err().to_string();
    assert!(err.contains("clip 2") && err.contains("two"), "{err}");
}

use super::*;
use crate::domain::composition::Composition;

fn comp(w: u32, h: u32, fps: u32, extra: &str) -> Composition {
    Composition::parse(&format!(
        r#"{{"kind":"motion","width":{w},"height":{h},"fps":{fps},"duration_s":2{extra}}}"#
    ))
    .unwrap()
}

fn all() -> BTreeSet<String> {
    [
        "libx264",
        "libx265",
        "prores_ks",
        "libvpx-vp9",
        "libopus",
        "aac",
    ]
    .map(String::from)
    .into()
}

fn args(fmt: ExportFormat, c: &Composition, enc: &BTreeSet<String>) -> Result<String, MediaError> {
    // render() mixes a composition's tracks into one file before this.
    let sound = (!c.audio.is_empty()).then(|| {
        (
            Path::new("mix.wav"),
            Master {
                gain_db: 3.5,
                ceiling_db: -2.0,
            },
        )
    });
    encoder_args(&fmt, c, enc, sound, Path::new("out.bin")).map(|a| a.join(" "))
}

fn h264() -> ExportFormat {
    ExportFormat::Mp4(VideoCodec::H264)
}

#[test]
fn encoder_args_h264() {
    let a = args(h264(), &comp(1920, 1080, 30, ""), &all()).unwrap();
    assert!(
        a.starts_with(
            "-hide_banner -loglevel error -n -f image2pipe -framerate 30 -c:v png \
             -protocol_whitelist file,pipe,fd -i -"
        ),
        "{a}"
    );
    assert!(a.contains("-t 2.000000"), "{a}");
    for want in [
        "-c:v libx264",
        "-pix_fmt yuv420p",
        "-preset medium",
        "-crf 18",
        "-movflags +faststart",
        "-an",
    ] {
        assert!(a.contains(want), "{want} in {a}");
    }
    assert!(!a.contains("-level"), "{a}");
    assert!(a.ends_with("out.bin"));
}

#[test]
fn four_k_sixty_h264_sets_level_5_2() {
    let level = |w, h, fps| {
        args(h264(), &comp(w, h, fps, ""), &all())
            .unwrap()
            .contains("-level:v 5.2")
    };
    assert!(level(3840, 2160, 60));
    assert!(level(2160, 3840, 60));
    assert!(!level(3840, 2160, 30), "30 fps does not need it");
    assert!(!level(1920, 1080, 60), "1080p does not need it");
}

#[test]
fn no_libx264_falls_back_to_nvenc_then_qsv_then_amf() {
    let c = comp(640, 360, 30, "");
    let set =
        |names: &[&str]| -> BTreeSet<String> { names.iter().map(|s| s.to_string()).collect() };
    let pick = |names: &[&str]| args(h264(), &c, &set(names));
    let bits = (0.09_f64 * 640.0 * 360.0 * 30.0).round() as u64;
    assert!(
        pick(&["h264_amf", "h264_qsv", "h264_nvenc"])
            .unwrap()
            .contains(&format!("-c:v h264_nvenc -b:v {bits}"))
    );
    assert!(
        pick(&["h264_amf", "h264_qsv"])
            .unwrap()
            .contains("-c:v h264_qsv")
    );
    assert!(pick(&["h264_amf"]).unwrap().contains("-c:v h264_amf"));
    let none = pick(&["libx265"]).unwrap_err().to_string();
    assert!(none.contains("setup_ffmpeg"), "{none}");
}

#[test]
fn encoder_args_h265_mov_webm() {
    let c = comp(640, 360, 30, "");
    let h265 = args(ExportFormat::Mp4(VideoCodec::H265), &c, &all()).unwrap();
    for want in ["-c:v libx265", "-crf 20", "-tag:v hvc1", "-pix_fmt yuv420p"] {
        assert!(h265.contains(want), "{want} in {h265}");
    }
    let mov = args(ExportFormat::Mov, &c, &all()).unwrap();
    for want in [
        "-c:v prores_ks",
        "-profile:v 4444",
        "-pix_fmt yuva444p10le",
        "-vendor apl0",
    ] {
        assert!(mov.contains(want), "{want} in {mov}");
    }
    let webm = args(ExportFormat::Webm, &c, &all()).unwrap();
    for want in [
        "-c:v libvpx-vp9",
        "-pix_fmt yuva420p",
        "-b:v 0",
        "-crf 30",
        "-row-mt 1",
        "-auto-alt-ref 0",
    ] {
        assert!(webm.contains(want), "{want} in {webm}");
    }
}

#[test]
fn a_missing_encoder_names_setup_ffmpeg() {
    let c = comp(640, 360, 30, "");
    let mut enc = all();
    enc.remove("prores_ks");
    let err = args(ExportFormat::Mov, &c, &enc).unwrap_err().to_string();
    assert!(
        err.contains("prores_ks") && err.contains("setup_ffmpeg"),
        "{err}"
    );
}

#[test]
fn gif_uses_a_palette_and_above_50_fps_is_refused() {
    let g = args(ExportFormat::Gif, &comp(320, 180, 25, ""), &all()).unwrap();
    for want in [
        "palettegen=reserve_transparent=1",
        "paletteuse=alpha_threshold=128",
        "-loop 0",
    ] {
        assert!(g.contains(want), "{want} in {g}");
    }
    let err = args(ExportFormat::Gif, &comp(320, 180, 60, ""), &all())
        .unwrap_err()
        .to_string();
    assert!(err.contains("50"), "{err}");
}

#[test]
fn the_finished_mix_is_one_input_with_one_gain() {
    let tracks = r#","audio":[{"file":"a.mp3","start_s":1.5},{"file":"b.wav"}]"#;
    let a = args(h264(), &comp(640, 360, 30, tracks), &all()).unwrap();
    let want = format!("{} -i mix.wav -t 2.000000 ", LOCAL_ONLY.join(" "));
    assert!(a.contains(&want), "{a}");
    assert!(a.contains("-map 0:v -map 1:a -af volume=3.50dB,"), "{a}");
    assert!(a.contains("-c:a aac") && !a.contains("-an"), "{a}");
    let mov = args(ExportFormat::Mov, &comp(640, 360, 30, tracks), &all()).unwrap();
    assert!(mov.contains("-c:a pcm_s16le"), "{mov}");
    // A GIF has no sound at all.
    let gif = args(ExportFormat::Gif, &comp(640, 360, 30, tracks), &all()).unwrap();
    assert!(gif.contains("-an") && !gif.contains("mix.wav"), "{gif}");
}

#[test]
fn a_mockup_exports_only_as_png_and_png_is_written_directly() {
    let mockup = Composition::parse(r#"{"kind":"mockup","width":64,"height":48}"#).unwrap();
    assert!(args(ExportFormat::Gif, &mockup, &all()).is_err());
    assert!(args(ExportFormat::PngSequence, &comp(64, 48, 30, ""), &all()).is_err());
}

#[test]
fn encoders_are_read_from_ffmpeg_output() {
    let text = "Encoders:\n V..... = Video\n ------\n V....D libx264              libx264 H.264\n A....D aac AAC\n V.S... prores_ks ProRes\n";
    let set = parse_encoders(text);
    assert!(set.contains("libx264") && set.contains("aac") && set.contains("prores_ks"));
    assert_eq!(set.len(), 3);
}

#[test]
fn formats_parse_from_the_tools_words() {
    assert_eq!(ExportFormat::parse("mp4", None).unwrap(), h264());
    assert_eq!(
        ExportFormat::parse("MP4", Some("h265")).unwrap(),
        ExportFormat::Mp4(VideoCodec::H265)
    );
    assert_eq!(
        ExportFormat::parse("png", None).unwrap(),
        ExportFormat::PngSequence
    );
    assert!(ExportFormat::parse("avi", None).is_err());
    assert!(
        ExportFormat::parse("mov", Some("h265")).is_err(),
        "codec only applies to mp4"
    );
}

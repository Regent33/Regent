use super::*;
use crate::domain::composition::Composition;
use crate::domain::export::VideoCodec;

fn comp(fps: u32, secs: f64) -> Composition {
    Composition::parse(&format!(
        r#"{{"kind":"motion","width":3840,"height":2160,"fps":{fps},"duration_s":{secs}}}"#
    ))
    .unwrap()
}

fn json(codec: &str, pix: &str, rate: &str, frames: &str, tags: &str) -> String {
    format!(
        r#"{{"programs":[],"streams":[{{"codec_name":"{codec}","width":3840,"height":2160,
        "pix_fmt":"{pix}","r_frame_rate":"{rate}","nb_read_frames":"{frames}"{tags}}}]}}"#
    )
}

fn probe(codec: &str, pix: &str, rate: &str, frames: &str) -> ProbeReport {
    ProbeReport::from_json(&json(codec, pix, rate, frames, "")).unwrap()
}

fn mp4() -> ExportFormat {
    ExportFormat::Mp4(VideoCodec::H264)
}

#[test]
fn parses_r_frame_rate_60_over_1() {
    let r = probe("h264", "yuv420p", "60/1", "600");
    assert_eq!((r.codec.as_str(), r.width, r.height), ("h264", 3840, 2160));
    assert_eq!((r.fps, r.frames, r.alpha), (60.0, 600, false));
    assert!((probe("h264", "yuv420p", "30000/1001", "10").fps - 29.97).abs() < 0.01);
    assert!(ProbeReport::from_json("{}").is_err());
    assert!(ProbeReport::from_json(r#"{"streams":[]}"#).is_err());
}

#[test]
fn webm_alpha_comes_from_the_alpha_mode_tag() {
    let tags = r#","tags":{"alpha_mode":"1"}"#;
    let r = ProbeReport::from_json(&json("vp9", "yuv420p", "30/1", "60", tags)).unwrap();
    assert!(r.alpha, "ffprobe reports yuv420p; the tag says alpha");
    assert!(check(&r, &ExportFormat::Webm, &comp(30, 2.0)).is_empty());
    let untagged = probe("vp9", "yuv420p", "30/1", "60");
    let why = check(&untagged, &ExportFormat::Webm, &comp(30, 2.0)).join(" ");
    assert!(why.contains("alpha"), "{why}");
    // A pixel format with an alpha plane counts without any tag.
    assert!(probe("vp9", "yuva420p", "30/1", "60").alpha);
}

#[test]
fn a_mov_must_be_yuva444() {
    let c = comp(60, 10.0);
    let good = probe("prores", "yuva444p12le", "60/1", "600");
    assert!(check(&good, &ExportFormat::Mov, &c).is_empty());
    let bad = probe("prores", "yuv422p10le", "60/1", "600");
    assert!(
        check(&bad, &ExportFormat::Mov, &c)
            .join(" ")
            .contains("yuva444")
    );
    let wrong = probe("h264", "yuva444p10le", "60/1", "600");
    assert!(
        check(&wrong, &ExportFormat::Mov, &c)
            .join(" ")
            .contains("prores")
    );
}

#[test]
fn frame_count_must_equal_composition_frames() {
    let c = comp(60, 10.0);
    let ok = probe("h264", "yuv420p", "60/1", "600");
    assert!(check(&ok, &mp4(), &c).is_empty());
    let why = check(&probe("h264", "yuv420p", "60/1", "599"), &mp4(), &c).join(" ");
    assert!(why.contains("599") && why.contains("600"), "{why}");
    let slow = probe("h264", "yuv420p", "30/1", "600");
    assert!(check(&slow, &mp4(), &c).join(" ").contains("fps"));
    let mut small = ok.clone();
    small.width = 1920;
    assert!(check(&small, &mp4(), &c).join(" ").contains("3840x2160"));
    let h265 = ExportFormat::Mp4(VideoCodec::H265);
    assert!(check(&ok, &h265, &c).join(" ").contains("hevc"));
}

/// An MP4 in another pixel format plays in few players (critic M9).
#[test]
fn an_mp4_must_be_yuv420p() {
    let c = comp(60, 10.0);
    let wide = probe("h264", "yuv444p", "60/1", "600");
    let why = check(&wide, &mp4(), &c).join(" ");
    assert!(why.contains("yuv444p") && why.contains("yuv420p"), "{why}");
}

#[test]
fn a_gif_is_not_held_to_the_exact_frame_rate() {
    // GIF delays are whole centiseconds, so 30 fps reads back as 33.33.
    let g = probe("gif", "bgra", "100/3", "30");
    assert!(check(&g, &ExportFormat::Gif, &comp(30, 1.0)).is_empty());
}

#[test]
fn an_audio_stream_is_noticed_and_the_video_stream_is_the_one_read() {
    let text = r#"{"streams":[
      {"codec_type":"audio","codec_name":"aac","nb_read_frames":"90","r_frame_rate":"0/0"},
      {"codec_type":"video","codec_name":"h264","width":64,"height":48,"pix_fmt":"yuv420p",
       "r_frame_rate":"10/1","nb_read_frames":"20"}]}"#;
    let r = ProbeReport::from_json(text).unwrap();
    assert!(r.has_audio && r.codec == "h264" && r.frames == 20);
    assert_eq!(r.duration_s(), 2.0);
    assert!(!probe("h264", "yuv420p", "10/1", "20").has_audio);
}

/// ffprobe may read local files only, like every ffmpeg input (critic M8),
/// and only with the demuxers every ffmpeg input may use (critic C1).
#[test]
fn ffprobe_reads_local_files_only() {
    let end = PROBE_ARGS.iter().position(|a| *a == "--").unwrap();
    for (flag, want) in [
        ("-protocol_whitelist", "file"),
        ("-format_whitelist", DEMUXERS),
    ] {
        let at = PROBE_ARGS.iter().position(|a| *a == flag);
        assert!(
            at.is_some_and(|i| i < end && PROBE_ARGS[i + 1] == want),
            "{PROBE_ARGS:?}"
        );
    }
    for manifest in ["dash", "hls", "concat", "imf", "webm_dash_manifest"] {
        assert!(!DEMUXERS.split(',').any(|d| d == manifest), "{manifest}");
    }
}

/// Critic I4: a phone clip shot upright is stored sideways with a rotation,
/// and a variable-rate clip's nominal rate is its fastest one.
#[test]
fn rotation_swaps_the_size_and_a_variable_rate_keeps_its_length() {
    let turned = r#","side_data_list":[{"rotation":-90}]"#;
    let r = ProbeReport::from_json(&json("h264", "yuv420p", "30/1", "60", turned)).unwrap();
    assert_eq!((r.width, r.height), (2160, 3840));
    let old_tag = r#","tags":{"rotate":"180"}"#;
    let r = ProbeReport::from_json(&json("h264", "yuv420p", "30/1", "60", old_tag)).unwrap();
    assert_eq!(
        (r.width, r.height),
        (3840, 2160),
        "upside down is the same size"
    );
    // 1 s at 30 fps then 1 s at 60: 90 frames over 2 s, not 1.5 s.
    let vfr = ProbeReport::from_json(&json(
        "h264",
        "yuv420p",
        "60/1",
        "90",
        r#","duration":"2.000000""#,
    ))
    .unwrap();
    assert_eq!((vfr.fps, vfr.duration_s()), (45.0, 2.0));
    // Matroska keeps the length in the format, not the stream.
    let mkv = json("h264", "yuv420p", "60/1", "90", "")
        .replace("]}", r#"],"format":{"duration":"2.0"}}"#);
    assert_eq!(ProbeReport::from_json(&mkv).unwrap().duration_s(), 2.0);
    // A constant rate keeps its exact nominal rate, even with a padded length.
    let cfr = json(
        "h264",
        "yuv420p",
        "30000/1001",
        "300",
        r#","duration":"10.020000""#,
    );
    assert_eq!(ProbeReport::from_json(&cfr).unwrap().fps, 30000.0 / 1001.0);
}

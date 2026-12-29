use super::*;

fn motion(w: u32, h: u32, fps: u32, d: f64) -> String {
    format!(r#"{{"kind":"motion","width":{w},"height":{h},"fps":{fps},"duration_s":{d}}}"#)
}

fn err(json: &str) -> String {
    Composition::parse(json).unwrap_err().to_string()
}

#[test]
fn odd_or_oversized_sizes_are_refused() {
    assert!(err(&motion(1921, 1080, 30, 1.0)).contains("1921"));
    assert!(err(&motion(3842, 2160, 30, 1.0)).contains("3840"));
    assert!(err(&motion(4096, 4096, 30, 1.0)).contains("3840"));
    assert!(err(&motion(14, 100, 30, 1.0)).contains("16"));
    assert!(Composition::parse(&motion(2160, 3840, 30, 1.0)).is_ok());
    assert!(Composition::parse(&motion(3840, 2160, 60, 10.0)).is_ok());
    // Both sides within 3840 but the area over 4K.
    assert!(err(&motion(3840, 3000, 30, 1.0)).contains("area"));
}

#[test]
fn a_motion_needs_fps_and_duration() {
    assert!(err(&motion(640, 360, 0, 1.0)).contains("fps"));
    assert!(err(&motion(640, 360, 61, 1.0)).contains("fps"));
    assert!(err(&motion(640, 360, 30, 0.0)).contains("duration_s"));
    assert!(err(&motion(640, 360, 30, 601.0)).contains("duration_s"));
    assert!(err(r#"{"kind":"motion","width":640,"height":360}"#).contains("fps"));
    // A mockup needs neither.
    let mockup = Composition::parse(r#"{"kind":"mockup","width":640,"height":360}"#).unwrap();
    assert_eq!(mockup.frames(), 1);
}

#[test]
fn frames_rounds_duration_times_fps() {
    let frames = |fps, d| {
        Composition::parse(&motion(640, 360, fps, d))
            .unwrap()
            .frames()
    };
    assert_eq!(frames(60, 10.0), 600);
    assert_eq!(frames(25, 0.5), 13);
}

#[test]
fn a_motion_shorter_than_one_frame_is_refused() {
    let e = err(&motion(640, 360, 1, 0.4));
    assert!(e.contains("at least one frame"), "{e}");
    assert!(Composition::parse(&motion(640, 360, 1, 0.5)).is_ok());
}

#[test]
fn an_audio_track_must_stay_inside_the_folder() {
    let with = |file: &str| {
        format!(r#"{{"kind":"mockup","width":640,"height":360,"audio":[{{"file":{file:?}}}]}}"#)
    };
    assert!(err(&with("../x.mp3")).contains("inside the composition folder"));
    assert!(err(&with("/etc/x.mp3")).contains("inside the composition folder"));
    assert!(err(&with("C:\\x.mp3")).contains("inside the composition folder"));
    let ok = Composition::parse(&with("sound/a.mp3")).unwrap();
    assert_eq!(ok.audio[0].volume, 1.0);
}

#[test]
fn unknown_fields_are_refused_and_load_reads_the_folder() {
    assert!(err(r#"{"kind":"mockup","width":640,"height":360,"colour":1}"#).contains("colour"));
    let dir = tempfile::tempdir().unwrap();
    assert!(Composition::load(dir.path()).is_err());
    std::fs::write(
        dir.path().join("composition.json"),
        motion(640, 360, 30, 2.0),
    )
    .unwrap();
    assert_eq!(Composition::load(dir.path()).unwrap().frames(), 60);
}

#[test]
fn the_three_kinds_and_a_title_parse() {
    for kind in ["motion", "mockup", "prototype"] {
        let json = format!(
            r#"{{"kind":"{kind}","width":640,"height":360,"fps":30,"duration_s":1,"title":"Café ☕ launch"}}"#
        );
        let comp = Composition::parse(&json).unwrap();
        assert_eq!(comp.title.as_deref(), Some("Café ☕ launch"));
    }
    // The old name for a mockup is gone with the rename.
    assert!(err(r#"{"kind":"still","width":640,"height":360}"#).contains("still"));
    let proto = Composition::parse(r#"{"kind":"prototype","width":640,"height":360}"#).unwrap();
    assert_eq!(proto.frames(), 1, "screens have no duration");
}

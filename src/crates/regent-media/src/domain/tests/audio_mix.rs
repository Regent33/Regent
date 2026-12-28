use super::*;
use crate::domain::composition::Composition;

fn tracks(list: &str) -> Vec<AudioTrack> {
    let text = format!(r#"{{"kind":"mockup","width":64,"height":48,"audio":[{list}]}}"#);
    Composition::parse(&text).unwrap().audio
}

#[test]
fn an_in_point_and_fades_become_ss_t_and_afade() {
    let t = tracks(
        r#"{"file":"a.wav","start_s":2,"from_s":1.5,"to_s":4,"fade_in_s":0.5,"fade_out_s":1}"#,
    );
    let args = input_args(&t[0]).join(" ");
    assert!(
        args.starts_with(&format!(
            "-ss 1.5 -t 2.500000 {} -i a.wav",
            LOCAL_ONLY.join(" ")
        )),
        "{args}"
    );
    let g = audio_graph(&t, 10.0);
    // The track plays from 2 s to 4.5 s on the timeline; both fades sit inside that.
    assert!(g.contains("afade=t=in:st=2:d=0.5"), "{g}");
    assert!(g.contains("afade=t=out:st=3.500000:d=1"), "{g}");
    assert!(
        g.contains("adelay=delays=2000:all=1"),
        "silence before 2 s: {g}"
    );
    // No in-point, no out-point: neither -ss nor -t.
    let plain = input_args(&tracks(r#"{"file":"b.wav"}"#)[0]).join(" ");
    assert!(!plain.contains("-ss") && !plain.contains("-t "), "{plain}");
}

#[test]
fn a_looped_bed_fills_the_length() {
    let t = tracks(r#"{"file":"bed.mp3","loop":true,"fade_out_s":2}"#);
    let args = input_args(&t[0]).join(" ");
    assert!(args.starts_with("-stream_loop -1 "), "{args}");
    let g = audio_graph(&t, 10.0);
    assert!(
        g.contains("afade=t=out:st=8.000000:d=2"),
        "fades out at the end: {g}"
    );
    assert!(
        g.ends_with("atrim=end=10.000000[aout]"),
        "cut to the length: {g}"
    );
    let both =
        r#"{"kind":"mockup","width":64,"height":48,"audio":[{"file":"a","loop":true,"to_s":3}]}"#;
    let err = Composition::parse(both).unwrap_err().to_string();
    assert!(err.contains("loop"), "{err}");
    // A loop restarts at the file's 0 s, so an in-point would play once (M5).
    let looped_in = both.replace(r#""to_s":3"#, r#""from_s":2"#);
    let err = Composition::parse(&looped_in).unwrap_err().to_string();
    assert!(err.contains("from_s"), "{err}");
}

#[test]
fn a_ducked_track_is_keyed_by_the_others() {
    let t = tracks(r#"{"file":"voice.wav"},{"file":"music.mp3","volume":0.6,"duck":true}"#);
    let g = audio_graph(&t, 5.0);
    assert!(g.contains("[t0]apad,asplit=2[main][key0]"), "{g}");
    assert!(g.contains("[t1][key0]sidechaincompress="), "{g}");
    assert!(
        g.contains("[main][d0]amix=inputs=2:normalize=0[mix]"),
        "{g}"
    );
    // Gentle enough not to pump: a slow release.
    assert!(g.contains("release=500"), "{g}");
    // Ducking under nothing is a plain mix.
    let alone = audio_graph(&tracks(r#"{"file":"m.mp3","duck":true}"#), 5.0);
    assert!(!alone.contains("sidechaincompress"), "{alone}");
}

#[test]
fn loudnorm_runs_once_on_the_master() {
    let t = tracks(r#"{"file":"a.wav"},{"file":"b.wav"},{"file":"c.wav","duck":true}"#);
    let g = audio_graph(&t, 5.0);
    assert_eq!(g.matches("loudnorm").count(), 1, "{g}");
    assert!(
        g.contains("[mix]loudnorm=I=-14:TP=-1.5:LRA=11,aresample=48000,"),
        "{g}"
    );
    let one = audio_graph(&tracks(r#"{"file":"a.wav","volume":0.5}"#), 5.0);
    assert!(one.contains("volume=0.5[t0];[t0]anull[mix]"), "{one}");
}

#[test]
fn old_compositions_still_parse() {
    let t = tracks(r#"{"file":"a.mp3","start_s":1,"volume":0.5}"#);
    let a = &t[0];
    assert_eq!(
        (a.start_s, a.volume, a.from_s, a.to_s),
        (1.0, 0.5, 0.0, None)
    );
    assert_eq!(
        (a.fade_in_s, a.fade_out_s, a.looped, a.duck),
        (0.0, 0.0, false, false)
    );
    let bad =
        r#"{"kind":"mockup","width":64,"height":48,"audio":[{"file":"a","to_s":1,"from_s":2}]}"#;
    assert!(
        Composition::parse(bad).is_err(),
        "an out-point before the in-point"
    );
    let odd = r#"{"kind":"mockup","width":64,"height":48,"audio":[{"file":"a","pan":1}]}"#;
    assert!(
        Composition::parse(odd).is_err(),
        "unknown fields are still refused"
    );
}

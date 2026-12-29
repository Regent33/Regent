use super::*;

#[test]
fn real_captions_pass_and_a_manifest_does_not() {
    let srt = "\u{feff}1\n00:00:00,000 --> 00:00:02,000\nhello\n";
    assert!(captions_text("captions.srt", srt.as_bytes()).is_ok());
    assert!(captions_text("captions.vtt", b"WEBVTT\n\n00:00.000 --> 00:01.000\nhi\n").is_ok());
    assert!(captions_text("captions.ass", b"[Script Info]\nTitle: x\n").is_ok());
    let mpd = r#"<?xml version="1.0"?><MPD profiles="urn:mpeg:dash:profile:isoff-on-demand:2011">
        <BaseURL>//server/share/x.mkv</BaseURL></MPD>"#;
    for (name, bytes) in [
        ("captions.srt", mpd.as_bytes()),
        ("captions.srt", b"1\n<MPD>".as_slice()),
        ("captions.vtt", b"#EXTM3U\n#EXTINF:1,\nfile:///C:/x.vtt\n"),
        ("captions.srt", b"ffconcat version 1.0\nfile x.srt\n"),
        ("captions.vtt", b"1\n00:00.000 --> 00:01.000\nhi\n"),
        ("captions.srt", b"\xff\xfe1\x00"),
    ] {
        assert!(captions_text(name, bytes).is_err(), "{name}: {bytes:?}");
    }
    let big = vec![b'1'; MAX_CAPTIONS_BYTES + 1];
    assert!(captions_text("captions.srt", &big).is_err());
}

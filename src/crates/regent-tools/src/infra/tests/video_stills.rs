use super::*;

#[test]
fn stills_are_spread_over_the_whole_film_and_named_by_their_second() {
    let args = arguments(Path::new("film"), Path::new("s.jpg"), 1200);
    let filter = args[8].to_string_lossy().into_owned();
    assert!(filter.contains("mod(n-50,100)"), "{filter}");
    let said = describe(20.0);
    assert!(
        said.contains("0.8, 2.5, 4.2") && said.contains("19.2"),
        "{said}"
    );
    // A film of three frames still has a picture.
    let args = arguments(Path::new("film"), Path::new("s.jpg"), 3);
    assert!(args[8].to_string_lossy().contains("mod(n-0,1)"));
}

#[tokio::test]
async fn a_film_becomes_one_picture() {
    let (Some(ffmpeg), Some(_)) = (
        regent_media::resolve_ffmpeg(),
        regent_media::resolve_ffprobe(),
    ) else {
        return eprintln!("skipped: ffmpeg is not here");
    };
    let dir = tempfile::tempdir().unwrap();
    let film = dir.path().join("a.mp4");
    let made = std::process::Command::new(ffmpeg)
        .args([
            "-v",
            "error",
            "-f",
            "lavfi",
            "-i",
            "testsrc=duration=2:size=320x180:rate=24",
        ])
        .args(["-pix_fmt", "yuv420p"])
        .arg(&film)
        .status();
    if !made.is_ok_and(|status| status.success()) {
        return eprintln!("skipped: this ffmpeg makes no test film");
    }
    let (picture, said) = of(&std::fs::read(&film).unwrap()).await.unwrap();
    assert!(picture.starts_with("data:image/jpeg;base64,") && picture.len() > 5_000);
    assert!(said.contains("2.0 seconds"), "{said}");
    assert!(of(b"not a film").await.is_err());
}

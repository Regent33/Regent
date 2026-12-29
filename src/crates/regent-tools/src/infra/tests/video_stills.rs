use super::*;

#[test]
fn stills_are_spread_over_the_whole_film_and_named_by_their_second() {
    let whole = picks((None, None), 1200, 60.0);
    assert_eq!(whole.len(), 12);
    let args = arguments(Path::new("film"), Path::new("s.jpg"), &whole);
    let filter = args[8].to_string_lossy().into_owned();
    assert!(filter.contains("select='eq(n,50)+eq(n,150)+"), "{filter}");
    assert!(filter.contains("+eq(n,1150)',"), "{filter}");
    let said = describe(&whole, 60.0);
    assert!(said.contains("0.83, 2.50, 4.17"), "{said}");
    assert!(said.contains("19.17"), "{said}");
}

/// A cut from half a second before to half a second after it. The last still
/// is near the end of the part, also when 12 doesn't divide its frames.
#[test]
fn a_part_is_looked_at_closely() {
    let cut = picks((Some(6.5), Some(7.5)), 1200, 60.0);
    assert_eq!((cut[0], cut[1], cut[11]), (392, 397, 447));
    let odd = picks((Some(0.0), Some(1.5)), 900, 30.0);
    assert_eq!((odd.len(), odd[11]), (12, 43));
    // Whatever is asked for lies inside the film and has a frame.
    assert_eq!(picks((None, None), 3, 30.0), [0, 1, 2]);
    assert_eq!(picks((Some(50.0), Some(1.0)), 1200, 60.0), [1199]);
    assert_eq!(picks((Some(-3.0), None), 0, 30.0), [0]);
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
    let (picture, said) = of(&std::fs::read(&film).unwrap(), (None, None))
        .await
        .unwrap();
    assert!(picture.starts_with("data:image/jpeg;base64,") && picture.len() > 5_000);
    assert!(
        said.contains("12 stills") && said.contains("0.08, 0.25"),
        "{said}"
    );
    let part = (Some(0.5), Some(1.0));
    let (_, said) = of(&std::fs::read(&film).unwrap(), part).await.unwrap();
    assert!(said.contains("0.50, 0.54, 0.58"), "{said}");
    assert!(of(b"not a film", (None, None)).await.is_err());
}

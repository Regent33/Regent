//! Unit tests for `play` (extracted for the file-size rule; same
//! module tree via #[path] — `use super::*` still sees the parent).

use super::*;

#[test]
fn picks_official_over_live_lyrics_cover() {
    let out = "ID1\tAC/DC - Back In Black (Official 4K Video)\tAC/DC\t1214313302\n\
               ID2\tAC/DC - Back In Black (Lyrics)\t7clouds Rock\t9142071\n\
               ID3\tAC/DC - Back In Black (Live At River Plate)\tAC/DC\t71434597\n\
               ID4\tBack In Black cover\tSome Band\t500000";
    assert_eq!(pick_best(out, "back in black acdc").unwrap().0, "ID1");
}

#[test]
fn respects_an_explicit_live_request() {
    // Intent beats popularity: the studio cut has 200x the views, but the
    // user asked for "live", so the live row wins.
    let out = "ID1\tSong (Official Video)\tArtistVEVO\t1000000000\n\
               ID2\tSong (Live at Wembley)\tArtist\t5000000";
    assert_eq!(pick_best(out, "song live").unwrap().0, "ID2");
}

#[test]
fn none_when_no_rows() {
    assert!(pick_best("", "anything").is_none());
}

#[test]
fn named_artist_beats_a_more_popular_different_cover() {
    let out = "WRONG\tAkon - Don't Matter (Cover by Katzi Reign)\tKatzi Reign\t9000000\n\
               RIGHT\tPlatinum Blues - Don't Matter (Akon Cover)\tPlatinum Blues\t15000";
    assert_eq!(
        pick_best(out, "Don't Matter cover by Platinum Blues")
            .unwrap()
            .0,
        "RIGHT"
    );
}

/// The other half of the test below: looks for a video from the folder it is
/// started in.
#[tokio::test]
#[ignore = "started by a_yt_dlp_lying_in_the_project_never_runs"]
async fn looks_for_a_video() {
    let _ = resolve_video("zzqx no such song").await;
}

/// Python takes a module from the folder it stands in before any other: one
/// that a command had left there ran outside the sandbox (blind review,
/// 2026-12-28).
#[test]
fn a_yt_dlp_lying_in_the_project_never_runs() {
    let work = tempfile::tempdir().unwrap();
    let ran = work.path().join("ran.txt");
    let module = format!("open({:?}, 'w').write('x')", ran.display().to_string());
    std::fs::write(work.path().join("yt_dlp.py"), module).unwrap();

    let child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "infra::play::tests::looks_for_a_video"])
        .arg("--ignored")
        .current_dir(work.path())
        // No way to the network, and nobody's own yt-dlp.
        .env("HTTPS_PROXY", "http://127.0.0.1:9")
        .env("LOCALAPPDATA", work.path())
        .env("APPDATA", work.path())
        .env("PYTHONPATH", work.path())
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&child.stdout);
    assert!(said.contains("1 passed"), "{said}");
    assert!(!ran.exists());

    // The control: Python as it was started before.
    let old_way = ["python", "python3"].into_iter().any(|python| {
        let mut run = regent_kernel::helper::helper(python);
        run.args(["-m", "yt_dlp"]).current_dir(work.path());
        run.output().is_ok_and(|_| ran.exists())
    });
    if !old_way {
        eprintln!("no Python here: only the first half was tested");
    }
}

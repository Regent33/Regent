//! Critic C1: ffmpeg picks a demuxer by content, so a DASH manifest saved as
//! `clip.mp4` used to read a media file from outside the jail. Every path that
//! opens a file (probe, proxy, soundtrack) now reads it only with one of the
//! whitelisted demuxers, and real clips and sound still open.

use super::*;
use crate::application::import_proxy::{codec_args, proxy_args};
use crate::domain::audio_mix::input_args;
use crate::domain::composition::AudioTrack;
use crate::infra::ffmpeg_run::ffmpeg_run;
use crate::infra::probe_run::probe;
use std::process::Command;
use std::time::Duration;

/// A manifest whose one fragment is `target`, relative to the manifest.
fn manifest(target: &str) -> String {
    format!(
        r#"<?xml version="1.0"?>
<MPD xmlns="urn:mpeg:dash:schema:mpd:2011" profiles="urn:mpeg:dash:profile:isoff-on-demand:2011"
     type="static" mediaPresentationDuration="PT1S" minBufferTime="PT1S">
 <Period><AdaptationSet mimeType="video/mp4">
  <Representation id="1" bandwidth="100000" codecs="avc1.42c00d" width="160" height="90">
   <BaseURL>{target}</BaseURL>
  </Representation>
 </AdaptationSet></Period>
</MPD>"#
    )
}

fn make(args: &[&str], out: &Path) {
    let ff = crate::resolve_ffmpeg().unwrap();
    let done = Command::new(ff)
        .args(["-v", "error", "-y"])
        .args(args)
        .arg(out)
        .output()
        .unwrap();
    assert!(
        done.status.success(),
        "{}",
        String::from_utf8_lossy(&done.stderr)
    );
}

/// Decodes `track` the way an export reads it, to nowhere.
async fn read_track(track: &AudioTrack, dir: &Path) -> Result<(), String> {
    let mut args: Vec<String> = ["-hide_banner", "-loglevel", "error"]
        .map(String::from)
        .into();
    args.extend(input_args(track));
    args.extend(["-f", "null", "-"].map(String::from));
    let run = ffmpeg_run(&args, dir, Duration::from_secs(60)).await;
    run.map(drop)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_manifest_named_like_a_clip_is_refused_and_real_files_still_open() {
    let _env = crate::infra::test_support::env_read().await;
    if crate::resolve_ffmpeg().is_none() || crate::resolve_ffprobe().is_none() {
        eprintln!("skipped: needs ffmpeg and ffprobe");
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let (jail, outside) = (root.path().join("jail"), root.path().join("outside"));
    std::fs::create_dir_all(&jail).unwrap();
    std::fs::create_dir_all(&outside).unwrap();
    let owner = outside.join("owner-private.mp4");
    let video = [
        "-f",
        "lavfi",
        "-i",
        "testsrc=size=160x90:rate=10:duration=1",
    ];
    make(&[&video[..], &["-c:v", "libx264"]].concat(), &owner);
    let fake = jail.join("clip.mp4");
    std::fs::write(&fake, manifest("../outside/owner-private.mp4")).unwrap();

    // Probe, proxy (its exact command line) and soundtrack all refuse it.
    let why = probe(&fake).await.unwrap_err().to_string();
    assert!(why.contains("whitelist"), "{why}");
    let list = [("assets/clip.mp4".to_owned(), fake.clone())];
    let comp =
        Composition::parse(r#"{"kind":"motion","width":160,"height":90,"fps":10,"duration_s":1}"#)
            .unwrap();
    assert!(
        import_assets(&list, &comp, &jail, false, None)
            .await
            .is_err()
    );
    let codec = codec_args("assets/clip.mp4", false).unwrap();
    let args = proxy_args(&fake, (10, (160, 90)), &codec, &jail.join("proxy.mp4"));
    let why = ffmpeg_run(&args, &jail, Duration::from_secs(60))
        .await
        .unwrap_err();
    assert!(why.contains("whitelist"), "{why}");
    assert!(
        !jail.join("proxy.mp4").exists(),
        "nothing of the owner's came in"
    );
    let why = read_track(&AudioTrack::whole(fake), &jail)
        .await
        .unwrap_err();
    assert!(why.contains("whitelist"), "{why}");

    // A real clip, wav and ogg still open on the same paths.
    let args = proxy_args(&owner, (10, (160, 90)), &codec, &jail.join("real.mp4"));
    ffmpeg_run(&args, &jail, Duration::from_secs(60))
        .await
        .unwrap();
    assert_eq!(probe(&jail.join("real.mp4")).await.unwrap().frames, 10);
    for ext in ["wav", "ogg"] {
        let sound = jail.join(format!("tone.{ext}"));
        make(&["-f", "lavfi", "-i", "sine=duration=1"], &sound);
        read_track(&AudioTrack::whole(sound), &jail).await.unwrap();
    }
}

//! The video tools' jail, output placement and registration. The engine itself
//! is tested in `regent-media`.

use super::edit_tool::EditVideoTool;
use super::paths::output_path;
use super::render_tool::RenderVideoTool;
use crate::domain::contracts::{ApprovalDecision, ApprovalHandler, ToolExecutor};
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use serde_json::{Value, json};
use std::sync::Arc;

struct Yes;

#[async_trait]
impl ApprovalHandler for Yes {
    async fn request(&self, _: &str, _: &str, _: &str) -> ApprovalDecision {
        ApprovalDecision::Approve
    }
}

/// A jailed session: `work` is the workspace, its parent is not.
fn jailed() -> (tempfile::TempDir, std::path::PathBuf, ToolContext) {
    let root = tempfile::tempdir().unwrap();
    let work = root.path().join("work");
    std::fs::create_dir_all(work.join("artifacts")).unwrap();
    let ctx = ToolContext::new_sandboxed(work.clone(), work.clone(), Arc::new(Yes))
        .with_artifacts_dir(work.join("artifacts"));
    (root, work, ctx)
}

async fn call(tool: &dyn ToolExecutor, args: Value, ctx: &ToolContext) -> Value {
    serde_json::from_str(&tool.execute(args, ctx).await.unwrap()).unwrap()
}

#[tokio::test]
async fn inputs_outside_the_jail_are_refused() {
    let (root, work, ctx) = jailed();
    let elsewhere = root.path().join("elsewhere.mp4");
    std::fs::write(&elsewhere, b"x").unwrap();
    std::fs::write(work.join("in.mp4"), b"x").unwrap();
    let elsewhere = elsewhere.to_string_lossy().into_owned();

    let v = call(
        &EditVideoTool,
        json!({"inputs": [elsewhere], "ops": [{"op": "mute"}]}),
        &ctx,
    )
    .await;
    assert!(v["error"].as_str().unwrap().contains("outside"), "{v}");
    // An overlay image is an input too.
    let v = call(
        &EditVideoTool,
        json!({"inputs": ["in.mp4"], "ops": [{"op": "overlay", "input": elsewhere, "x": 0, "y": 0}]}),
        &ctx,
    )
    .await;
    assert!(v["error"].as_str().unwrap().contains("outside"), "{v}");
    let v = call(
        &RenderVideoTool,
        json!({"composition": "../", "format": "mp4"}),
        &ctx,
    )
    .await;
    assert!(v["error"].as_str().unwrap().contains("outside"), "{v}");
}

#[tokio::test]
async fn raw_ffmpeg_text_has_nowhere_to_go() {
    let (_root, work, ctx) = jailed();
    std::fs::write(work.join("in.mp4"), b"x").unwrap();
    for bad in [
        json!({"inputs": ["in.mp4"], "ops": [{"op": "mute"}], "ffmpeg_args": "-i /etc/hosts"}),
        json!({"inputs": ["in.mp4"], "ops": [{"op": "raw", "args": "-y"}]}),
        json!({"inputs": ["in.mp4"], "ops": [{"op": "trim", "start": 0, "end": 1, "extra": "-y"}]}),
    ] {
        let v = call(&EditVideoTool, bad, &ctx).await;
        assert!(v["error"].as_str().unwrap().contains("invalid"), "{v}");
    }
    let v = call(
        &RenderVideoTool,
        json!({"composition": ".", "format": "mp4", "args": "-y"}),
        &ctx,
    )
    .await;
    assert!(v["error"].as_str().unwrap().contains("invalid"), "{v}");
}

#[test]
fn an_output_never_overwrites_an_input() {
    let (_root, work, ctx) = jailed();
    let video = work.join("artifacts").join("video");
    std::fs::create_dir_all(&video).unwrap();
    std::fs::write(video.join("in.mp4"), b"input").unwrap();
    let out = output_path(&ctx, Some("in.mp4"), "x", "mp4").unwrap();
    assert_eq!(out.file_name().unwrap(), "in-2.mp4");
    std::fs::write(&out, b"y").unwrap();
    let again = output_path(&ctx, Some("in"), "x", "mp4").unwrap();
    assert_eq!(again.file_name().unwrap(), "in-3.mp4");
    assert_eq!(std::fs::read(video.join("in.mp4")).unwrap(), b"input");
}

#[test]
fn a_proposed_name_cannot_leave_the_video_folder() {
    let (_root, _work, ctx) = jailed();
    for name in [
        "../../evil.mp4",
        "C:\\evil.mp4",
        "/etc/evil",
        "sub/dir/x.mp4",
    ] {
        let p = output_path(&ctx, Some(name), "clip", "mp4").unwrap();
        let parent = p.parent().unwrap();
        assert!(parent.ends_with("artifacts/video"), "{name}: {parent:?}");
        assert!(!p.to_string_lossy().starts_with(r"\?"), "{p:?}");
    }
    let frames = output_path(&ctx, None, "my clip", "").unwrap();
    assert_eq!(frames.file_name().unwrap(), "my clip");
}

#[test]
fn the_three_tools_are_registered() {
    let names = crate::core_catalog().names();
    for n in [
        "render_video",
        "edit_video",
        "setup_ffmpeg",
        "setup_matting",
    ] {
        assert!(names.iter().any(|x| x == n), "{n} missing");
    }
}

/// The model is told what the virtual clock does not drive (critic M4).
#[test]
fn render_video_names_what_its_clock_does_not_drive() {
    let d = super::render_tool::definition().description;
    for gap in [
        "iframes",
        "workers",
        "requestIdleCallback",
        "Math.random",
        "Intl",
        "performance.timeOrigin",
    ] {
        assert!(d.contains(gap), "{gap} missing from: {d}");
    }
}

/// Regent points at its own MIT kit; it never suggests GSAP, whose licence
/// bars products like this one (lead review I6).
#[test]
fn render_video_points_to_the_kit_not_gsap() {
    let d = super::render_tool::definition().description;
    assert!(d.contains("kit/regent.js"), "{d}");
    assert!(!d.to_lowercase().contains("gsap"), "{d}");
}

/// An alpha MOV edited with no `format` comes back an alpha MOV, not an mp4.
#[tokio::test(flavor = "multi_thread")]
async fn an_alpha_input_keeps_its_format_when_none_is_given() {
    let (Some(ffmpeg), Some(_)) = (
        regent_media::resolve_ffmpeg(),
        regent_media::resolve_ffprobe(),
    ) else {
        eprintln!("skipped: needs ffmpeg and ffprobe");
        return;
    };
    let (_root, work, ctx) = jailed();
    let made = std::process::Command::new(ffmpeg)
        .args(["-v", "error", "-f", "lavfi", "-i"])
        .arg("color=c=red@0.5:s=64x64:r=10:d=1,format=yuva444p10le")
        .args(["-c:v", "prores_ks", "-profile:v", "4444"])
        .arg(work.join("clip.mov"))
        .status()
        .unwrap();
    assert!(made.success());
    let v = call(
        &EditVideoTool,
        json!({"inputs": ["clip.mov"], "ops": [{"op": "trim", "start": 0, "end": 0.5}]}),
        &ctx,
    )
    .await;
    assert!(
        v["path"].as_str().is_some_and(|p| p.ends_with(".mov")),
        "{v}"
    );
    assert_eq!(v["probe"]["alpha"], true, "{v}");
}

/// What a 3D program rendered, as the model asks for it; and a film with sound
/// says what it measures, its cut included.
#[tokio::test(flavor = "multi_thread")]
async fn pictures_become_a_film_and_a_films_sound_is_measured() {
    let browser = regent_media::infra::browser::discover_browser().is_ok();
    if regent_media::resolve_ffprobe().is_none() || !browser {
        eprintln!("skipped: needs a browser, ffmpeg and ffprobe");
        return;
    }
    let (_root, work, ctx) = jailed();
    let shot = work.join("shot");
    std::fs::create_dir(&shot).unwrap();
    for n in 1..=12 {
        let picture = image::RgbaImage::from_pixel(64, 48, image::Rgba([n * 20, 80, 90, 255]));
        picture.save(shot.join(format!("{n:04}.png"))).unwrap();
    }
    let ask = json!({"inputs": ["shot"], "ops": [{"op": "fps", "fps": 24}]});
    let v = call(&EditVideoTool, ask, &ctx).await;
    assert_eq!(
        (&v["probe"]["frames"], &v["probe"]["codec"]),
        (&json!(12), &json!("h264")),
        "{v}"
    );
    assert!(v.get("sound").is_none(), "{v}");

    let page = "<style>body{margin:0;background:#07c;animation:c 1s steps(1,end) both}\
        @keyframes c{to{background:#fc0}}</style><script>window.__regentSound=async()=>{\
        const c=new OfflineAudioContext(2,96000,48000);for(const at of [0,1]){\
        const o=c.createOscillator(),g=c.createGain();g.gain.setValueAtTime(.5,at);\
        g.gain.exponentialRampToValueAtTime(.01,at+.9);o.connect(g).connect(c.destination);\
        o.start(at);o.stop(at+.9)}return c.startRendering()}</script>";
    std::fs::write(work.join("index.html"), page).unwrap();
    let comp = r#"{"kind":"motion","width":320,"height":180,"fps":30,"duration_s":2}"#;
    std::fs::write(work.join("composition.json"), comp).unwrap();
    let ask = json!({"composition": ".", "format": "mp4"});
    let v = call(&RenderVideoTool, ask, &ctx).await;
    let sound = &v["sound"];
    assert!((sound["lufs"].as_f64().unwrap() + 14.0).abs() <= 1.0, "{v}");
    assert!(sound["peak_db"].as_f64().unwrap() < -1.0, "{v}");
    assert_eq!(sound["cuts"][0]["at_s"], 1.0, "{v}");
    assert!(
        sound["cuts"][0]["sound_off_s"].as_f64().unwrap().abs() <= 0.02,
        "{v}"
    );
}

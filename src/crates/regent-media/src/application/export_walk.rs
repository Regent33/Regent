//! Turning a project into something `render` can play: a prototype becomes a
//! walkthrough (each screen held 2 s, 400 ms crossfade), and a preview is the
//! whole film in few frames, shrunk to 1280 px on its long side.

use super::output::{step_limit, within};
use crate::domain::composition::Composition;
use crate::domain::error::MediaError;
use crate::domain::export::LOCAL_ONLY;
use crate::infra::encoder::{encoders, ffmpeg};
use regent_kernel::helper::helper;
use regex::Regex;
use serde_json::{Map, Value, json};
use std::path::Path;
use std::process::Stdio;
use tokio::process::Command;

pub const HOLD_MS: u32 = 2000;
const FADE_MS: u32 = 400;
pub const PREVIEW_LONG_SIDE: u32 = 1280;
const PREVIEW_FPS: u64 = 30;
/// What a preview may cost: 5 s at 30 fps. A longer film gets fewer a second,
/// and never under one.
const PREVIEW_FRAMES: f64 = 150.0;

fn screen_count(html: &str) -> usize {
    Regex::new(r"(?i)<section\b[^>]*\bdata-screen\b")
        .expect("a valid pattern")
        .find_iter(html)
        .count()
}

/// The generated timeline: screen `i` fades in over the 400 ms before its turn.
fn walk_script() -> String {
    format!(
        "(()=>{{const S=[...document.querySelectorAll(\"section[data-screen]\")];\
         window.__regentTimelines=(window.__regentTimelines||[]).concat([{{pause(){{}},\
         seek(t){{const ms=t*1000;S.forEach((s,i)=>{{s.style.opacity=i?Math.min(1,Math.max(0,\
         (ms-(i*{HOLD_MS}-{FADE_MS}))/{FADE_MS})):1}})}}}}])}})()"
    )
}

fn edit_comp(dir: &Path, f: impl FnOnce(&mut Map<String, Value>)) -> Result<(), MediaError> {
    let file = dir.join("composition.json");
    let mut json: Value = serde_json::from_str(&std::fs::read_to_string(&file)?)
        .map_err(|e| MediaError::Invalid(format!("composition.json: {e}")))?;
    f(json.as_object_mut().expect("a composition is an object"));
    std::fs::write(file, json.to_string())?;
    Ok(())
}

/// Rewrites the folder (a snapshot, never the project) into a motion
/// composition that plays the screens in order.
pub(super) fn prepare_walkthrough(dir: &Path, comp: &Composition) -> Result<(), MediaError> {
    let html = std::fs::read_to_string(dir.join("index.html"))?;
    let screens = screen_count(&html);
    if screens == 0 {
        return Err(MediaError::Invalid(
            "a prototype needs a <section data-screen>".into(),
        ));
    }
    let (w, h) = (comp.width, comp.height);
    let tail = format!(
        "<style>html,body{{margin:0;padding:0;width:{w}px;height:{h}px;overflow:hidden}}\
         section[data-screen]{{display:block!important;visibility:visible!important;\
         position:absolute!important;left:0!important;top:0!important;width:{w}px!important;\
         height:{h}px!important;transform:none!important;overflow:hidden!important;\
         margin:0!important}}</style><script>{}</script>",
        walk_script()
    );
    let at = html
        .to_ascii_lowercase()
        .rfind("</body>")
        .unwrap_or(html.len());
    let page = format!("{}{tail}{}", &html[..at], &html[at..]);
    std::fs::write(dir.join("index.html"), page)?;
    let seconds = f64::from(HOLD_MS) / 1000.0 * screens as f64;
    edit_comp(dir, |c| {
        c.insert("kind".into(), json!("motion"));
        c.insert("fps".into(), json!(30));
        c.insert("duration_s".into(), json!(seconds));
        c.insert("transparent".into(), json!(false));
        c.remove("audio");
    })
}

/// Lowers a motion folder's rate so that all of it fits in a preview.
pub(super) fn thin_for_preview(dir: &Path) -> Result<(), MediaError> {
    edit_comp(dir, |c| {
        let fps = c.get("fps").and_then(Value::as_u64).unwrap_or(PREVIEW_FPS);
        let secs = c.get("duration_s").and_then(Value::as_f64).unwrap_or(1.0);
        let fits = (PREVIEW_FRAMES / secs).floor() as u64;
        c.insert("fps".into(), json!(fps.min(PREVIEW_FPS).min(fits).max(1)));
    })
}

/// Even width and height with the long side at most [`PREVIEW_LONG_SIDE`].
fn preview_size(w: u32, h: u32) -> (u32, u32) {
    let scale = f64::from(PREVIEW_LONG_SIDE) / f64::from(w.max(h));
    let even = |n: u32| (f64::from(n) * scale / 2.0).round() as u32 * 2;
    (even(w).max(2), even(h).max(2))
}

/// `rendered` at preview size in `out`. A machine with no H.264 encoder to
/// shrink with keeps the full-size file: still a valid preview.
pub(super) async fn to_preview(
    rendered: &Path,
    comp: &Composition,
    out: &Path,
) -> Result<(), MediaError> {
    let known = encoders().await?;
    let encoder = ["libx264", "h264_nvenc", "h264_qsv", "h264_amf"]
        .into_iter()
        .find(|e| known.contains(*e));
    if comp.width.max(comp.height) <= PREVIEW_LONG_SIDE || encoder.is_none() {
        std::fs::copy(rendered, out)?;
        return Ok(());
    }
    let (w, h) = preview_size(comp.width, comp.height);
    let mut cmd = Command::from(helper(ffmpeg()?));
    cmd.args(["-hide_banner", "-loglevel", "error", "-y"])
        .args(LOCAL_ONLY)
        .arg("-i")
        .arg(rendered)
        .args(["-vf", &format!("scale={w}:{h}"), "-c:v"])
        .arg(encoder.expect("checked above"))
        .args([
            "-pix_fmt",
            "yuv420p",
            "-movflags",
            "+faststart",
            "-c:a",
            "copy",
        ])
        .arg(out)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let input_s = f64::from(comp.frames()) / f64::from(comp.fps.unwrap_or(30));
    let done = within(step_limit(input_s), "the preview resize", async {
        cmd.output()
            .await
            .map_err(|e| MediaError::Ffmpeg(e.to_string()))
    })
    .await?;
    if !done.status.success() {
        let why = String::from_utf8_lossy(&done.stderr);
        return Err(MediaError::Ffmpeg(format!(
            "the preview resize failed: {}",
            why.trim()
        )));
    }
    Ok(())
}

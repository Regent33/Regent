//! `review_3d` with `render`: the final pictures. A call through the connector
//! ends after a minute, and its Blender is the one the owner works in.

use super::run::{ONE, run};
use serde_json::{Value, json};
use std::path::Path;
use std::time::Duration;

const SCRIPT: &str = include_str!("render.py");
/// After this it starts no further frame, and says how far it came.
const SECONDS: u64 = 240;
/// One frame in Cycles may take this long.
const LIMIT: Duration = Duration::from_secs(30 * 60);

pub(super) async fn render(
    blender: &Path,
    blend: &Path,
    what: &str,
    frames: &Value,
) -> Result<Value, String> {
    if !["still", "animation"].contains(&what) {
        return Err("`render` is `still` or `animation`".to_owned());
    }
    let name = blend.file_stem().unwrap_or_default();
    let to = blend.parent().unwrap_or(Path::new(".")).join("render");
    let to = to.join(name);
    std::fs::create_dir_all(&to).map_err(|e| e.to_string())?;
    let _one = ONE.lock().await;
    let work = tempfile::tempdir().map_err(|e| e.to_string())?;
    let out = work.path().join("rendered.json");
    let job = json!({
        "to": to, "all": what == "animation", "frames": frames, "seconds": SECONDS, "out": out,
    });
    for (file, text) in [("render.py", SCRIPT), ("render.json", &job.to_string())] {
        std::fs::write(work.path().join(file), text).map_err(|e| e.to_string())?;
    }
    let scripts = ("render.py", "render.json");
    let ended = run(blender, blend, work.path(), scripts, LIMIT).await;
    let found = std::fs::read(&out).ok();
    let found = found.and_then(|text| serde_json::from_slice::<Value>(&text).ok());
    let mut found = found.ok_or(format!("Blender couldn't render the file: {ended}"))?;
    if found["error"].is_string() {
        return Ok(found);
    }
    found["folder"] = json!(to);
    let left = found["missing"].as_u64().unwrap_or_default();
    found["next"] = json!(match (left, found["rendered_now"].as_u64()) {
        (0, _) if what == "still" => "Look at it with vision_analyze.",
        (0, _) => "All frames are there, as 0001.png and so on. Join them with edit_video.",
        (_, Some(0)) => {
            found["ended"] = json!(ended);
            "Not one frame came out. Don't try the same again: make it lighter, or say so."
        }
        _ =>
            "Say how far it is, and call it again just like this: it goes on with the first \
              frame that is missing.",
    });
    Ok(found)
}

//! `render_video`: an HTML composition in, a frame-exact verified video out.

use super::paths::output_path;
use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use regent_media::application::render::render_for;
use regent_media::domain::export::ExportFormat;
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::Path;

pub(super) fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "render_video".into(),
        description: "Render a video from an HTML composition, frame by frame, to MP4 (H.264 or \
            H.265), transparent MOV (ProRes 4444), transparent WebM, GIF or a PNG sequence, up \
            to 3840x2160 at 60 fps. `composition` is a folder holding index.html (plus any \
            assets) and composition.json: {kind: motion|mockup|prototype, width, height (even), fps 1-60, \
            duration_s up to 600, transparent?, seed?, audio?: [{file, start_s?, volume?, \
            from_s?, to_s?, fade_in_s?, fade_out_s?, loop?, duck?}]}. Time is virtual: \
            setTimeout, requestAnimationFrame, Date, CSS animations, Web Animations and <video> \
            (data-from in-point, data-rate speed) are seeked per frame, and Math.random is \
            seeded. For motion helpers use the Create kit, kit/regent.js, on the same clock; a \
            function in window.__regentTimelines gets the seconds (anime.js, Lottie, three.js). \
            Not virtual, so keep them out of anything that must land on a frame: iframes, \
            workers, requestIdleCallback, Intl formatting with no date given, and \
            performance.timeOrigin. The page may load only its own folder, data:, blob: and \
            cdnjs, jsdelivr, unpkg and Google Fonts; everything else is blocked and listed in \
            the result. Sound played by the page is not captured: use the audio list, or \
            window.__regentSound returning an AudioBuffer (rendered offline, up to 120 s). \
            Returns {ok, path, frames, elapsed_ms, \
            blocked, page_errors, probe}; probe is what ffprobe read back (codec, size, fps, \
            frames, pixel format, alpha), and `sound`, when there is any, what it measures: \
            faults (the worst first), lufs, peak_db, silences, and for each hard cut how far \
            the nearest sound starts from it. The file goes to artifacts/video and never replaces \
            another."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "composition": {"type": "string", "description": "Folder with index.html and composition.json."},
                "format": {"type": "string", "enum": ["mp4", "mov", "webm", "gif", "png"]},
                "codec": {"type": "string", "enum": ["h264", "h265"], "description": "mp4 only; default h264."},
                "output": {"type": "string", "description": "A file name (not a path); it gets a free name if taken."}
            },
            "required": ["composition", "format"]
        }),
        toolset: "media".into(),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    composition: String,
    format: String,
    codec: Option<String>,
    output: Option<String>,
}

pub(super) struct RenderVideoTool;

#[async_trait]
impl ToolExecutor for RenderVideoTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        Ok(match run(args, ctx).await {
            Ok(done) => done.to_string(),
            Err(message) => tool_error_json(message),
        })
    }
}

async fn run(args: Value, ctx: &ToolContext) -> Result<Value, String> {
    let args: Args =
        serde_json::from_value(args).map_err(|e| format!("invalid render_video arguments: {e}"))?;
    let dir = ctx.resolve(&args.composition).map_err(|e| e.to_string())?;
    let dir = super::paths::absolute(&dir)?;
    if !dir.is_dir() {
        return Err(format!("composition {} is not a folder", args.composition));
    }
    let fmt =
        ExportFormat::parse(&args.format, args.codec.as_deref()).map_err(|e| e.to_string())?;
    let default = dir.file_name().and_then(|n| n.to_str()).unwrap_or("video");
    let out = output_path(ctx, args.output.as_deref(), default, fmt.extension())?;
    // A chat-platform session renders in its own single slot.
    let report = render_for(&dir, fmt, &out, ctx.is_untrusted())
        .await
        .map_err(|e| e.to_string())?;
    let mut value = serde_json::to_value(&report).map_err(|e| e.to_string())?;
    value["ok"] = json!(true);
    value["path"] = json!(path_text(&report.path));
    if let Some(probe) = &report.probe {
        super::add_sound(&mut value, &report.path, probe).await;
    }
    Ok(value)
}

fn path_text(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

//! `export_project`: HTML, PDF, PNG, a poster, a short preview or a video of a
//! Create project, written into the project's `exports/` folder.

use super::store_root;
use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use crate::infra::video::add_sound;
use async_trait::async_trait;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use regent_media::application::export_project::{ProjectExport, export_for};
use regent_media::application::project::open;
use regent_media::infra::probe_run::probe;
use serde::Deserialize;
use serde_json::{Value, json};

pub(super) fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "export_project".into(),
        description: "Export a Create project (by slug) to html (one self-contained file), \
            pdf (a page per screen), png (a file per screen), poster, or video: mp4 (h264 or \
            h265, up to 4K at 60 fps), mov (transparent), webm, gif. A mockup has no video. \
            preset \"preview\" makes a small MP4 to look at: the whole film, 1280 px on the \
            long side, at most 150 frames or one a second (a mockup gives its first \
            screen as a PNG). Files go to the project's exports folder. Returns {paths, \
            probe?, sound?}; probe is what ffprobe read back from a video, sound what it \
            measures: faults (the worst first), lufs, peak_db, silences, and for each hard \
            cut how far the nearest sound starts from it."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "slug": {"type": "string"},
                "format": {"type": "string", "enum": ["html", "pdf", "png", "poster", "mp4", "mov", "webm", "gif"]},
                "codec": {"type": "string", "enum": ["h264", "h265"], "description": "mp4 only; default h264."},
                "preset": {"type": "string", "enum": ["preview"]}
            },
            "required": ["slug", "format"]
        }),
        toolset: "media".into(),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    slug: String,
    format: String,
    codec: Option<String>,
    preset: Option<String>,
}

pub(super) struct ExportProjectTool;

#[async_trait]
impl ToolExecutor for ExportProjectTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        Ok(match run(args, ctx).await {
            Ok(done) => done.to_string(),
            Err(message) => tool_error_json(message),
        })
    }
}

async fn run(args: Value, ctx: &ToolContext) -> Result<Value, String> {
    let a: Args = serde_json::from_value(args)
        .map_err(|e| format!("invalid export_project arguments: {e}"))?;
    let what = ProjectExport::parse(&a.format, a.codec.as_deref(), a.preset.as_deref())
        .map_err(|e| e.to_string())?;
    let project = open(&store_root(ctx), &a.slug).map_err(|e| e.to_string())?;
    // A chat-platform session renders in the strangers' slot (lead review I3).
    let paths = export_for(&project, what, |_| {}, ctx.is_untrusted())
        .await
        .map_err(|e| e.to_string())?;
    let mut out = json!({
        "paths": paths.iter().map(|p| p.to_string_lossy()).collect::<Vec<_>>(),
    });
    if let Some(video) = paths.first().filter(|p| {
        p.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| matches!(e, "mp4" | "mov" | "webm" | "gif"))
    }) {
        let report = probe(video).await.map_err(|e| e.to_string())?;
        // A preview has too few frames to tell where its cuts are.
        if what != ProjectExport::Preview {
            add_sound(&mut out, video, &report).await;
        }
        out["probe"] = serde_json::to_value(report).map_err(|e| e.to_string())?;
    }
    Ok(out)
}

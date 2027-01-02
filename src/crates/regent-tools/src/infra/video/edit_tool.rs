//! `edit_video`: typed edits to existing videos. No ffmpeg text from the model.

use super::paths::output_path;
use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use regent_media::application::edit_run::{default_format_of, run_edit};
use regent_media::domain::edit::{EditOp, final_format};
use regent_media::domain::export::ExportFormat;
use regent_media::infra::matte::MATTE_MODEL;
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::PathBuf;

pub(super) fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "edit_video".into(),
        description: "Edit existing video files with typed operations, run in order, one ffmpeg \
            run each; never raw ffmpeg. `inputs` are readable files (one, or two or more when \
            the first op is concat), or one folder of numbered PNGs (a Blender render): its \
            first op is fps, how many of them make a second. Each op is an object with `op` \
            plus its fields: trim {start,end}, cut {start,end} (removes the span), concat \
            {ranges?: [[start,end] per input], transition?: fade|fadeblack|fadewhite|dissolve|\
            wipeleft|wiperight|slideleft|slideright|circleopen|circleclose, \
            duration? 0.1-2 (default 0.5)} (first op only; joins inputs at input 0's size \
            and rate), crop {x,y,width,height}, resize {width,height}, speed {factor 0.25-4}, \
            fps {fps 1-60}, overlay {input,x,y,start?,end?} (an image or video), captions \
            {file (.srt/.ass/.vtt),font_size?}, audio_replace {input}, audio_mix {input,volume?,duck? (dips it under \
            the clip's own sound)}, mute, audio_fade {fade_in?,fade_out?}, chroma_key \
            {color \"#rrggbb\",similarity? 0.01-1,blend? 0-1} and background_key \
            {threshold?,similarity?,blend?} (both make see-through pixels: format mov or \
            webm), color {brightness? -1-1,contrast? 0-3,saturation? 0-3,gamma? 0.1-10}, \
            loudnorm {target? -30 to -5 LUFS, default -14}, matte {keep: subject|background, \
            clean_plate?} (a cut-out on a local model; setup_matting installs it; mov or webm, \
            or an mp4 when clean_plate fills a removed subject on a locked-off shot; try \
            chroma_key first on a green screen), transcode {format,codec?}. Times \
            are seconds. `format` (mp4|mov|webm|gif) and `codec` \
            (h264|h265) set the output; with neither, an input with alpha keeps its format (mov \
            stays mov, webm stays webm) and anything else becomes mp4. The result goes to \
            artifacts/video, never over \
            an input or another file. Returns {ok, path, steps, elapsed_ms, probe, \
            sound?}; after an op on the sound, sound is what it measures: lufs, peak_db, \
            silences."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "inputs": {"type": "array", "items": {"type": "string"}, "minItems": 1},
                "ops": {"type": "array", "minItems": 1, "items": {
                    "type": "object",
                    "properties": op_properties(),
                    "required": ["op"]
                }},
                "format": {"type": "string", "enum": ["mp4", "mov", "webm", "gif"]},
                "codec": {"type": "string", "enum": ["h264", "h265"]},
                "output": {"type": "string", "description": "A file name (not a path); it gets a free name if taken."}
            },
            "required": ["inputs", "ops"]
        }),
        toolset: "media".into(),
    }
}

/// Every op's fields, in one list (the model sees one flat object per op).
/// Its own `json!`: inline, the schema passes the macro's recursion limit.
fn op_properties() -> Value {
    json!({
        "op": {"type": "string", "enum": ["trim", "cut", "concat", "crop", "resize",
            "speed", "fps", "overlay", "captions", "audio_replace", "audio_mix",
            "mute", "audio_fade", "chroma_key", "background_key", "color",
            "loudnorm", "matte", "transcode"]},
        "keep": {"type": "string", "enum": ["subject", "background"]},
        "clean_plate": {"type": "boolean"},
        "ranges": {"type": "array", "items": {"type": "array", "items": {"type": "number"}, "minItems": 2, "maxItems": 2}},
        "transition": {"type": "string"}, "duration": {"type": "number"},
        "color": {"type": "string"}, "similarity": {"type": "number"},
        "blend": {"type": "number"}, "threshold": {"type": "number"},
        "brightness": {"type": "number"}, "contrast": {"type": "number"},
        "saturation": {"type": "number"}, "gamma": {"type": "number"},
        "duck": {"type": "boolean"}, "target": {"type": "number"},
        "start": {"type": "number"}, "end": {"type": "number"},
        "x": {"type": "integer"}, "y": {"type": "integer"},
        "width": {"type": "integer"}, "height": {"type": "integer"},
        "factor": {"type": "number"}, "fps": {"type": "integer"},
        "input": {"type": "string"}, "file": {"type": "string"},
        "font_size": {"type": "integer"}, "volume": {"type": "number"},
        "fade_in": {"type": "number"}, "fade_out": {"type": "number"},
        "format": {"type": "string"}, "codec": {"type": "string"}
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    inputs: Vec<String>,
    ops: Vec<EditOp>,
    format: Option<String>,
    codec: Option<String>,
    output: Option<String>,
}

pub(super) struct EditVideoTool;

#[async_trait]
impl ToolExecutor for EditVideoTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        Ok(match run(args, ctx).await {
            Ok(done) => done.to_string(),
            Err(message) => tool_error_json(message),
        })
    }
}

/// Every file the model names goes through the same jail as `read_file`.
fn jailed(ctx: &ToolContext, path: &str) -> Result<PathBuf, String> {
    let resolved = ctx.resolve(path).map_err(|e| e.to_string())?;
    super::paths::absolute(&resolved)
}

async fn run(args: Value, ctx: &ToolContext) -> Result<Value, String> {
    let mut args: Args =
        serde_json::from_value(args).map_err(|e| format!("invalid edit_video arguments: {e}"))?;
    let inputs = args
        .inputs
        .iter()
        .map(|i| jailed(ctx, i))
        .collect::<Result<Vec<_>, _>>()?;
    for op in &mut args.ops {
        if let Some(path) = op.path_mut() {
            *path = jailed(ctx, path)?.to_string_lossy().into_owned();
        }
        // The cut-out model lives in Regent's home, never where the model says.
        if let Some(model) = op.model_mut() {
            *model = ctx
                .regent_home()
                .map(|h| h.join(MATTE_MODEL))
                .unwrap_or_default();
        }
    }
    let first = inputs
        .first()
        .ok_or("edit_video needs at least one input")?;
    // A codec alone means mp4; nothing at all follows the first input.
    let start = match (&args.format, &args.codec) {
        (None, None) => default_format_of(first).await,
        (f, c) => ExportFormat::parse(f.as_deref().unwrap_or("mp4"), c.as_deref()),
    }
    .map_err(|e| e.to_string())?;
    let fmt = final_format(&args.ops, start).map_err(|e| e.to_string())?;
    if fmt.extension().is_empty() {
        return Err("png frames are not an edit format; use render_video".into());
    }
    let stem = first
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("video");
    let out = output_path(
        ctx,
        args.output.as_deref(),
        &format!("{stem}-edit"),
        fmt.extension(),
    )?;
    // A chat-platform session edits in its own single slot.
    let report = run_edit(&inputs, &args.ops, start, &out, ctx.is_untrusted())
        .await
        .map_err(|e| e.to_string())?;
    let mut value = serde_json::to_value(&report).map_err(|e| e.to_string())?;
    value["ok"] = json!(true);
    value["path"] = json!(report.path.to_string_lossy());
    Ok(value)
}

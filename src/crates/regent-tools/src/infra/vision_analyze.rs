//! `vision_analyze` — load an image and get a text description/answer (Hermes
//! `vision_tools.py` port, text path). Resolves an image from a local file
//! (path-jailed), a `data:` URL, or an `https` URL (SSRF-guarded + size-capped
//! via `infra::net`), base64-encodes it, and sends it to a vision-capable model
//! over an OpenAI-compatible endpoint, returning the analysis.
//!
//! Regent's chat contract is text-only, so this tool owns its own vision call
//! and returns TEXT — the agent reads the description on its next turn. The
//! vision model is configured by env (mirrors `web_search`'s provider/key
//! resolution): `REGENT_VISION_BASE_URL` · `REGENT_VISION_MODEL` ·
//! `REGENT_VISION_API_KEY` (else the key for that host).

use super::vision_backup::{backup_route, first_answer, wait};
use super::vision_call::ask_route;
use super::vision_route::{nonempty_env, route_settings};
use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use crate::infra::net;
use async_trait::async_trait;
use base64::Engine;
use base64::engine::general_purpose::STANDARD as B64;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use serde_json::{Value, json};

const MAX_IMAGE_BYTES: usize = 20 * 1024 * 1024; // 20 MB — no provider accepts more
const DOWNLOAD_TIMEOUT_SECS: u64 = 30;

#[must_use]
pub fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "vision_analyze".into(),
        description: "Analyze an image and return a text description/answer. Accepts an http(s) \
                      URL, a local file path, or a data: URL. Use whenever the user references an \
                      image (a path in their message, a URL, a screenshot). Needs REGENT_VISION_MODEL and \
                      its host's own key; a custom base takes REGENT_VISION_API_KEY."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "image_url": {"type": "string", "description": "http(s) URL, local file path, or data: URL of the image."},
                "question": {"type": "string", "description": "What to analyze or ask about the image."}
            },
            "required": ["image_url", "question"]
        }),
        toolset: "vision".into(),
    }
}

pub struct VisionAnalyzeTool;

#[async_trait]
impl ToolExecutor for VisionAnalyzeTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        let Some(image) = args.get("image_url").and_then(Value::as_str) else {
            return Ok(tool_error_json("missing required parameter: image_url"));
        };
        let question = args
            .get("question")
            .and_then(Value::as_str)
            .filter(|q| !q.trim().is_empty())
            .unwrap_or("Describe this image in detail.");
        match ask_about(image, question, VISION, ctx).await {
            Ok(analysis) => Ok(json!({"success": true, "analysis": analysis}).to_string()),
            Err(error) => Ok(tool_error_json(error)),
        }
    }
}

/// The vision route: what `vision_analyze` and screen reads use.
pub const VISION: &str = "REGENT_VISION";
/// `point_at`'s route (config `speech.vision.point_provider`/`point_model`).
pub const POINTING: &str = "REGENT_VISION_POINT";

/// The answer to `question` about one image, from `route`'s model.
pub async fn ask_about(
    image: &str,
    question: &str,
    route: &str,
    ctx: &ToolContext,
) -> Result<String, String> {
    let (mime, bytes) = resolve_image(image, ctx).await?;
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err(format!(
            "image too large ({} bytes, max {MAX_IMAGE_BYTES})",
            bytes.len()
        ));
    }
    let data_url = format!("data:{mime};base64,{}", B64.encode(&bytes));
    let (base, model, key) = route_settings(route, nonempty_env)?;
    let on_a_call = on_a_call();
    // Reading words off a screen needs no thought. Where to click does.
    let think = !on_a_call || route != VISION;
    let main = ask_route(&base, &model, &key, question, &data_url, think);
    // Off a call, pointing stays on its own model: a click in the wrong place
    // is worse than a late one. On a call a silent model left every "where is
    // it" to run out of time (2026-12-23), and the call's model was exact.
    let backup =
        (route == VISION || on_a_call).then(|| backup_route((&base, &model), nonempty_env));
    let ((base, model, key), think) = match backup.flatten() {
        Some(other) => (other, think),
        // Calls and pictures on one model: that left no backup at all, and 10
        // of 104 reads were cut off (2026-12-26). It answers at once instead.
        None if on_a_call && think => ((base.clone(), model.clone(), key.clone()), false),
        None => return main.await,
    };
    let backup = ask_route(&base, &model, &key, question, &data_url, think);
    first_answer(main, backup, wait(on_a_call)).await
}

/// Somebody is waiting in silence for the answer.
pub(super) fn on_a_call() -> bool {
    nonempty_env("REGENT_VOICE").is_some_and(|v| v != "0")
}

/// Resolve the image source to `(mime, bytes)`. Three sources: a `data:` URL
/// (base64), an `http(s)` URL (SSRF-guarded download), or a local file (jailed).
/// The mime is sniffed from magic bytes (never trusted from the URL/header).
async fn resolve_image(image: &str, ctx: &ToolContext) -> Result<(String, Vec<u8>), String> {
    if let Some(rest) = image.strip_prefix("data:") {
        let (_meta, b64) = rest.split_once(',').ok_or("malformed data: URL")?;
        let bytes = B64
            .decode(b64.trim())
            .map_err(|e| format!("bad base64 in data: URL: {e}"))?;
        let mime = sniff_mime(&bytes).ok_or("data: URL is not a recognized image")?;
        return Ok((mime, bytes));
    }
    if image.starts_with("http://") || image.starts_with("https://") {
        let (_status, bytes) =
            net::guarded_get_bytes(image, MAX_IMAGE_BYTES, DOWNLOAD_TIMEOUT_SECS).await?;
        let mime = sniff_mime(&bytes)
            .ok_or("downloaded data is not a recognized image (png/jpeg/gif/webp/bmp)")?;
        return Ok((mime, bytes));
    }
    let resolved = ctx.resolve(image).map_err(|e| e.to_string())?;
    let bytes = tokio::fs::read(&resolved)
        .await
        .map_err(|e| format!("cannot read {}: {e}", resolved.display()))?;
    let mime =
        sniff_mime(&bytes).ok_or("file is not a recognized image (png/jpeg/gif/webp/bmp)")?;
    Ok((mime, bytes))
}

/// Magic-byte image mime sniff (ported from Hermes `_detect_image_mime_type`).
fn sniff_mime(bytes: &[u8]) -> Option<String> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some("image/png".to_owned());
    }
    if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        return Some("image/jpeg".to_owned());
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Some("image/gif".to_owned());
    }
    if bytes.starts_with(b"BM") {
        return Some("image/bmp".to_owned());
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("image/webp".to_owned());
    }
    None
}

#[cfg(test)]
#[path = "tests/vision_analyze.rs"]
mod tests;

//! Per-frame page operations: evaluate, seek the virtual clock, grab a PNG.

use super::cdp::Cdp;
use crate::domain::error::MediaError;
use base64::Engine as _;
use serde_json::{Value, json};

/// The virtual clock, injected into every document before its own scripts run.
pub const CLOCK_JS: &str = include_str!("clock.js");
/// Turns the page's own `window.__regentSound` into WAV; evaluated on demand.
pub const SOUND_JS: &str = include_str!("sound.js");

/// Evaluates `expr` (awaiting a returned promise) and returns its value.
pub async fn eval(page: &Cdp, expr: &str) -> Result<Value, MediaError> {
    let r = page
        .call(
            "Runtime.evaluate",
            json!({"expression": expr, "awaitPromise": true, "returnByValue": true}),
        )
        .await?;
    if let Some(ex) = r.get("exceptionDetails") {
        return Err(MediaError::Page(exception_text(ex)));
    }
    Ok(r["result"]["value"].clone())
}

/// Moves the page to virtual time `ms` and waits until it has painted.
pub async fn seek(page: &Cdp, ms: f64) -> Result<(), MediaError> {
    eval(page, &format!("__regentSeek({ms}, true)"))
        .await
        .map(drop)
}

/// A PNG of exactly `width` x `height`, alpha included when the page's
/// default background is transparent.
pub async fn capture_png(page: &Cdp, width: u32, height: u32) -> Result<Vec<u8>, MediaError> {
    capture_scaled(page, width, height, 1.0).await
}

/// [`capture_png`] drawn at `scale`: a small one costs a tenth of a 4K one.
pub async fn capture_scaled(
    page: &Cdp,
    width: u32,
    height: u32,
    scale: f64,
) -> Result<Vec<u8>, MediaError> {
    let shot = page
        .screenshot(json!({
            "format": "png",
            "fromSurface": true,
            "optimizeForSpeed": true,
            "clip": {"x": 0, "y": 0, "width": width, "height": height, "scale": scale},
        }))
        .await?;
    let data = shot["data"].as_str().unwrap_or_default();
    base64::engine::general_purpose::STANDARD
        .decode(data)
        .map_err(|e| MediaError::Cdp(format!("screenshot was not base64: {e}")))
}

/// The readable text of a `Runtime` exception: its description when it has
/// one (`Error: boom` plus the stack), with where it happened.
pub fn exception_text(details: &Value) -> String {
    let what = details["exception"]["description"]
        .as_str()
        .or_else(|| details["text"].as_str())
        .unwrap_or("script error");
    match details["url"].as_str() {
        Some(url) if !url.is_empty() => {
            let file = url.rsplit('/').next().unwrap_or(url);
            format!(
                "{what} ({file}:{})",
                details["lineNumber"].as_i64().unwrap_or(0) + 1
            )
        }
        _ => what.to_owned(),
    }
}

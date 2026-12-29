//! Documents the model designs itself: HTML + CSS for PDF, PowerPoint and Word.
//!
//! The built-in template varies colour and font per document; it never varies
//! LAYOUT. That is right for a plain report and wrong for a pitch deck, an invoice
//! or a résumé, whose shape is the whole point. So the model may write the page
//! itself, and the template stays the choice for plain reports and the fallback on
//! a machine without a browser.
//!
//! The markup may repeat text from a web page, so it is hostile. Nothing here cleans
//! it: the renderer rebuilds it from an allowlist inside a locked page (no script,
//! no network, no local files, no navigation). See `runtime/lockdown.ts` in the CLI.

use super::images::{SourceOutcome, normalize_image, resolve_source};
use super::model::{DocFormat, DocumentSpec};
use super::theme::Theme;
use crate::domain::entities::ToolContext;
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use serde_json::{Value, json};
use std::path::Path;

/// Ceiling on model-authored markup plus CSS. Generous enough for a real multi-page
/// document, small enough that a runaway generation can't hand Chromium something
/// absurd.
pub(super) const MAX_AUTHORED_HTML: usize = 400_000;

/// Whether the model designed this document itself.
pub(super) fn is_authored(spec: &DocumentSpec) -> bool {
    spec.format != DocFormat::Xlsx && spec.html.as_deref().is_some_and(|h| !h.trim().is_empty())
}

/// Problems a sentence can fix, before a browser starts.
///
/// Deliberately permissive about STRUCTURE: no doctype or `<html>` wrapper is
/// required, because the page around the markup is ours anyway.
pub(super) fn check(spec: &DocumentSpec) -> Result<(), String> {
    let html = spec.html.as_deref().unwrap_or_default();
    let size = html.len() + spec.css.as_deref().map_or(0, str::len);
    if size > MAX_AUTHORED_HTML {
        return Err(format!(
            "authored html and css are {size} bytes — over the {MAX_AUTHORED_HTML}-byte limit"
        ));
    }
    // The same three words the measurer looks for (`section.slide`).
    if spec.format == DocFormat::Pptx && !(html.contains("<section") && html.contains("slide")) {
        return Err(
            "a deck in `html` needs one `<section class=\"slide\">` per slide (1280x720 px); \
             none was found"
                .to_owned(),
        );
    }
    Ok(())
}

/// The renderer job for an authored document. A theme that was asked for, or markup
/// that comes without a design, gets the theme's colours and typefaces underneath.
/// A design of its own gets none: a generated palette and serif showed through
/// wherever it left a colour out, and made different designs look alike.
pub(super) fn job(kind: &str, spec: &DocumentSpec, theme: &Theme) -> Value {
    let own = spec.css.as_deref().unwrap_or_default();
    if spec.theme.is_none() && !own.trim().is_empty() {
        return json!({ "kind": kind, "html": spec.html, "css": own, "images": spec.images_render });
    }
    let css = format!(
        ":root{{--bg:#{};--ink:#{};--muted:#{};--accent:#{};--accent2:#{};--display:\"{}\",serif;\
         --body:\"{}\",sans-serif}}\n{}",
        theme.background,
        theme.text,
        theme.muted,
        theme.accent,
        theme.cover_background,
        theme.title_font,
        theme.body_font,
        own,
    );
    json!({ "kind": kind, "html": spec.html, "css": css, "images": spec.images_render })
}

/// Fetch the pictures the markup names (`<img src="hero">` → `images.hero`) through
/// the same jail and search as every other picture. A miss is a note, never fatal.
pub(super) async fn hydrate(
    spec: &mut DocumentSpec,
    ctx: &ToolContext,
    cache_dir: Option<&Path>,
) -> Result<Vec<String>, String> {
    let mut notes = Vec::new();
    if !is_authored(spec) {
        return Ok(notes);
    }
    for (name, source) in spec.images.clone() {
        let image = match resolve_source(&source, ctx, cache_dir).await? {
            SourceOutcome::Bytes(bytes) => normalize_image(bytes),
            SourceOutcome::Missing(reason) => Err(reason),
        };
        match image {
            Ok(image) => {
                let data = BASE64.encode(&image.bytes);
                spec.images_render
                    .insert(name, format!("data:{};base64,{data}", image.content_type));
            }
            Err(reason) => notes.push(format!("image '{name}': {reason}")),
        }
    }
    Ok(notes)
}

#[cfg(test)]
#[path = "tests/authored.rs"]
mod tests;

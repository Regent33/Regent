//! The exports that need the page itself: a poster frame, a PDF with one page
//! per screen, and a PNG per screen. Each opens the (snapshot) folder in the
//! locked-down browser, so a creation cannot reach the network or this machine.

use super::session::PageSession;
use crate::domain::composition::{Composition, Kind};
use crate::domain::error::MediaError;
use crate::infra::pdf;
use base64::Engine as _;
use serde_json::json;
use std::path::Path;

const SCREENS: &str = "[...document.querySelectorAll(\"section[data-screen]\")].map((s,i)=>{\
    const r=s.getBoundingClientRect();\
    return {name:s.getAttribute(\"data-screen\")||\"screen-\"+(i+1),x:r.left+scrollX,y:r.top+scrollY}})";

/// A page that threw after it loaded fails the export with its own message.
pub(super) fn check(session: &PageSession) -> Result<(), MediaError> {
    match session.page_errors().first() {
        Some(first) => Err(MediaError::Page(format!("the page threw: {first}"))),
        None => Ok(()),
    }
}

/// Opens the page at its first moment (a mockup's entrance timers have run).
async fn open_at(dir: &Path, comp: &Composition, ms: f64) -> Result<PageSession, MediaError> {
    let session = PageSession::open(dir, comp).await?;
    session.seek(ms).await?;
    check(&session)?;
    Ok(session)
}

/// A motion's poster is the frame a third of the way in; screens have one.
fn poster_ms(comp: &Composition) -> f64 {
    match (comp.kind, comp.duration_s) {
        (Kind::Motion, Some(d)) => d * 1000.0 / 3.0,
        _ => 0.0,
    }
}

/// The poster PNG, and the URLs the lockdown refused while the page ran.
pub(super) async fn poster(
    dir: &Path,
    comp: &Composition,
) -> Result<(Vec<u8>, Vec<String>), MediaError> {
    let session = open_at(dir, comp, poster_ms(comp)).await?;
    Ok((session.capture_png().await?, session.blocked()))
}

pub(super) async fn pdf(dir: &Path, comp: &Composition) -> Result<Vec<u8>, MediaError> {
    let (w, h) = (comp.width, comp.height);
    let session = open_at(dir, comp, poster_ms(comp)).await?;
    let motion = comp.kind == Kind::Motion;
    let css = if motion {
        pdf::motion_css(w, h)
    } else {
        pdf::screens_css(w, h)
    };
    session.eval(&pdf::inject_js(&css, !motion)).await?;
    let reply = session
        .call("Page.printToPDF", pdf::print_params(w, h, motion))
        .await?;
    pdf::pdf_bytes(&reply)
}

/// `(name, png)` for each screen, in page order; a motion gives its poster.
pub(super) async fn screens_png(
    dir: &Path,
    comp: &Composition,
    progress: impl Fn(f32),
) -> Result<Vec<(String, Vec<u8>)>, MediaError> {
    let session = open_at(dir, comp, poster_ms(comp)).await?;
    if comp.kind == Kind::Motion {
        return Ok(vec![("poster".into(), session.capture_png().await?)]);
    }
    let css = pdf::screens_css(comp.width, comp.height);
    session.eval(&pdf::inject_js(&css, false)).await?;
    let screens = session.eval(SCREENS).await?;
    let screens = screens.as_array().cloned().unwrap_or_default();
    let mut out = Vec::new();
    for (i, screen) in screens.iter().enumerate() {
        let clip = json!({"x": screen["x"], "y": screen["y"],
            "width": comp.width, "height": comp.height, "scale": 1});
        let shot = session
            .screenshot(json!({"format": "png", "fromSurface": true,
                "captureBeyondViewport": true, "clip": clip}))
            .await?;
        let png = base64::engine::general_purpose::STANDARD
            .decode(shot["data"].as_str().unwrap_or_default())
            .map_err(|e| MediaError::Cdp(format!("screenshot was not base64: {e}")))?;
        let name = screen["name"].as_str().unwrap_or("screen").to_owned();
        out.push((name, png));
        progress((i + 1) as f32 / screens.len() as f32);
    }
    check(&session)?;
    Ok(out)
}

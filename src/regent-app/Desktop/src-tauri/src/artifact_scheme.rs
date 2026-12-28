//! The read-only `regent-artifact` scheme: the bytes of the files Regent made,
//! for the Artifacts page's own viewers (PDF, Word, Excel, PowerPoint, clips,
//! sounds, big pictures). It serves files under `$REGENT_HOME/artifacts` and
//! nothing else, and never runs or frames one.
//!
//! - Anything but GET and HEAD is 405.
//! - The path is decoded, checked piece by piece and canonicalised; the real
//!   file must lie inside the real artifacts folder. Names that start with a
//!   dot are refused: the page never lists them.
//! - One answer carries 8 MiB at most. A player asks for the next part with
//!   `Range`; the viewers with `?part=<first>-<last>`, because a `Range` header
//!   on a cross-origin read makes the browser ask permission first (OPTIONS).
//! - Only the App's own page may read the bytes (CORS). A sandboxed Create
//!   page (origin `null`) or an embedded player may not.

use crate::create_path::{decode, plain_name, Refusal};
use crate::create_scheme::create_range::{range, MAX_PIECE};
use crate::create_scheme::headers::{mime, APP_ORIGINS};
use crate::create_scheme::{read_part, split};
use std::path::{Path, PathBuf};
use tauri::http::{header, Response, StatusCode};

/// A file opened as a page would be a page of nobody, without scripts.
const POLICY: &str = "default-src 'none'; sandbox; frame-ancestors 'none'";

/// The file `uri_path` names under the artifacts folder, or why not.
pub(crate) fn resolve(home: &Path, uri_path: &str) -> Result<PathBuf, Refusal> {
    let decoded = decode(uri_path)?;
    let path = decoded.strip_prefix('/').unwrap_or(&decoded);
    let parts: Vec<&str> = path.split('/').collect();
    if !parts.iter().all(|p| plain_name(p) && !p.starts_with('.')) {
        return Err(Refusal::Forbidden);
    }
    let root = home.join("artifacts");
    let root = root.canonicalize().map_err(|_| Refusal::NotFound)?;
    let real = parts
        .iter()
        .fold(root.clone(), |path, name| path.join(name))
        .canonicalize()
        .map_err(|_| Refusal::NotFound)?;
    if !real.starts_with(&root) {
        return Err(Refusal::Forbidden);
    }
    if !real.is_file() {
        return Err(Refusal::NotFound);
    }
    Ok(real)
}

/// What the Create scheme's list lacks: a project holds none of these.
fn kind(name: &str) -> &'static str {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "pdf" => "application/pdf",
        // The same boxes as an MP4; players refuse the name `video/quicktime`.
        "mov" | "m4v" => "video/mp4",
        "mkv" => "video/x-matroska",
        "ogv" => "video/ogg",
        "oga" => "audio/ogg",
        "bmp" => "image/bmp",
        "tif" | "tiff" => "image/tiff",
        _ => mime(name),
    }
}

/// What a request says beside its method and address.
#[derive(Default)]
pub(crate) struct Asked<'a> {
    pub(crate) range: Option<&'a str>,
    pub(crate) origin: Option<&'a str>,
}

/// The answer to one request. Pure but for reading the file.
pub(crate) fn respond(home: &Path, method: &str, uri: &str, asked: &Asked) -> Response<Vec<u8>> {
    let own = asked
        .origin
        .filter(|origin| APP_ORIGINS.split(' ').any(|app| app == *origin));
    let answer = |status: StatusCode, ctype: &str, part: Option<String>, body: Vec<u8>| {
        let mut builder = Response::builder()
            .status(status)
            .header(header::ACCEPT_RANGES, "bytes")
            .header(header::CONTENT_TYPE, ctype)
            .header(header::CONTENT_SECURITY_POLICY, POLICY)
            .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
            .header(header::CACHE_CONTROL, "no-store")
            .header(header::VARY, "Origin");
        if let Some(part) = part {
            builder = builder.header(header::CONTENT_RANGE, part);
        }
        if let Some(own) = own {
            builder = builder
                .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, own)
                .header(header::ACCESS_CONTROL_EXPOSE_HEADERS, "content-range");
        }
        builder.body(body).expect("a response with valid headers")
    };
    let plain = |status: StatusCode, why: &str| {
        let body = why.as_bytes().to_vec();
        answer(status, "text/plain; charset=utf-8", None, body)
    };

    let head = method.eq_ignore_ascii_case("HEAD");
    if !head && !method.eq_ignore_ascii_case("GET") {
        return plain(StatusCode::METHOD_NOT_ALLOWED, "read only");
    }
    let (path, query) = split(uri);
    let file = match resolve(home, path) {
        Ok(file) => file,
        Err(Refusal::Forbidden) => return plain(StatusCode::FORBIDDEN, "not allowed"),
        Err(Refusal::NotFound) => return plain(StatusCode::NOT_FOUND, "not found"),
    };
    let Ok(len) = std::fs::metadata(&file).map(|m| m.len()) else {
        return plain(StatusCode::NOT_FOUND, "not found");
    };
    let ctype = kind(path);
    if head {
        let mut response = answer(StatusCode::OK, ctype, None, Vec::new());
        let headers = response.headers_mut();
        headers.insert(header::CONTENT_LENGTH, len.into());
        return response;
    }
    let part = query.split('&').find_map(|pair| pair.strip_prefix("part="));
    let wanted = part
        .map(|part| format!("bytes={part}"))
        .or(asked.range.map(str::to_owned));
    let part = match wanted.map(|header| range(&header, len)) {
        Some(Err(_)) => {
            let whole = Some(format!("bytes */{len}"));
            return answer(StatusCode::RANGE_NOT_SATISFIABLE, ctype, whole, Vec::new());
        }
        Some(Ok(part)) => part,
        None => None,
    };
    // A long file is never read whole, whatever was asked.
    let part = part.or_else(|| (len > MAX_PIECE).then_some((0, MAX_PIECE - 1)));
    let read = match part {
        Some((start, end)) => read_part(&file, start, end - start + 1),
        None => read_part(&file, 0, len),
    };
    let Ok(body) = read else {
        return plain(StatusCode::NOT_FOUND, "not found");
    };
    match part {
        Some((start, end)) => {
            let part = Some(format!("bytes {start}-{end}/{len}"));
            answer(StatusCode::PARTIAL_CONTENT, ctype, part, body)
        }
        None => answer(StatusCode::OK, ctype, None, body),
    }
}

/// Registers `regent-artifact` on the app builder.
pub(crate) fn register<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.register_asynchronous_uri_scheme_protocol(
        "regent-artifact",
        |_ctx, request, responder| {
            let (method, uri) = (request.method().to_string(), request.uri().to_string());
            let said = |name: header::HeaderName| {
                let value = request.headers().get(name)?;
                value.to_str().ok().map(str::to_owned)
            };
            let (range, origin) = (said(header::RANGE), said(header::ORIGIN));
            // File reads stay off the event loop.
            tauri::async_runtime::spawn_blocking(move || {
                let home = crate::deacon::regent_home();
                let asked = Asked {
                    range: range.as_deref(),
                    origin: origin.as_deref(),
                };
                responder.respond(respond(&home, &method, &uri, &asked));
            });
        },
    )
}

#[cfg(test)]
#[path = "tests/artifact_scheme.rs"]
mod tests;

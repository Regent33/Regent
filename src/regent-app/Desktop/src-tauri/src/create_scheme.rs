//! The read-only `regent-create` scheme: it serves one Create project's files
//! to the page's sandboxed preview iframe, and only those. The path rules live
//! in `create_path`; this file builds the responses.
//!
//! - Anything but GET and HEAD is 405.
//! - Every response, errors included, carries a Content-Security-Policy that
//!   allows this scheme and the renderer's five network hosts and nothing else.
//! - `index.html?clock=1` gets the preview's script first (`create_script`).
//! - A `Range` header gets a 206 with only those bytes (read with a seek,
//!   never the whole file), or a 416; every answer says `Accept-Ranges`.

#[path = "create_range.rs"]
pub(crate) mod create_range;

use crate::create_path::{resolve, Refusal};
use create_range::range;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use tauri::http::{header, Response, StatusCode};

#[path = "create_headers.rs"]
pub(crate) mod headers;
use headers::{connections, csp, mime, refused_csp};

#[path = "create_script.rs"]
mod script;
pub(crate) use script::{inject, NO_CALLS_JS};

/// The path and query of a request URI, whichever form the platform gives
/// (`http://regent-create.localhost/p?q` on Windows, `regent-create://localhost/p?q`).
pub(crate) fn split(uri: &str) -> (&str, &str) {
    let rest = uri.split_once("://").map_or(uri, |(_, r)| r);
    let rest = rest.split('#').next().unwrap_or("");
    let path_at = rest.find('/').unwrap_or(rest.len());
    let tail = &rest[path_at..];
    tail.split_once('?').unwrap_or((tail, ""))
}

/// A project's file; `slug` names the project, `None` is a refusal.
fn reply(status: StatusCode, ctype: &str, slug: Option<&str>, body: Vec<u8>) -> Response<Vec<u8>> {
    reply_part(status, ctype, slug, body, None)
}

/// [`reply`], with a `Content-Range` for a part of the file.
fn reply_part(
    status: StatusCode,
    ctype: &str,
    slug: Option<&str>,
    body: Vec<u8>,
    part: Option<String>,
) -> Response<Vec<u8>> {
    let mut builder = Response::builder()
        .status(status)
        .header(header::ACCEPT_RANGES, "bytes");
    if let Some(part) = part {
        builder = builder.header(header::CONTENT_RANGE, part);
    }
    builder
        .header(header::CONTENT_TYPE, ctype)
        .header(
            header::CONTENT_SECURITY_POLICY,
            slug.map_or_else(refused_csp, csp),
        )
        .header(
            "connection-allowlist",
            slug.map_or_else(|| "()".into(), connections),
        )
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(header::CACHE_CONTROL, "no-store")
        // The page has an opaque origin (sandbox, no same-origin), so its own
        // fonts and fetches are cross-origin reads; that origin is `null`.
        // Any other page in the app (an embed, say) gets no CORS read.
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "null")
        .body(body)
        .expect("a response with valid headers")
}

fn plain(status: StatusCode, why: &str) -> Response<Vec<u8>> {
    let body = why.as_bytes().to_vec();
    reply(status, "text/plain; charset=utf-8", None, body)
}

/// The answer to one request with no `Range` header.
#[cfg(test)]
pub(crate) fn respond(home: &Path, method: &str, uri: &str) -> Response<Vec<u8>> {
    respond_range(home, method, uri, None)
}

/// `len` bytes of `file` from `start`, read with a seek.
pub(crate) fn read_part(file: &Path, start: u64, len: u64) -> std::io::Result<Vec<u8>> {
    if len > create_range::MAX_PIECE {
        return Err(std::io::Error::other("preview read too large"));
    }
    let mut f = std::fs::File::open(file)?;
    f.seek(SeekFrom::Start(start))?;
    let mut body = vec![0; len as usize];
    f.read_exact(&mut body)?;
    Ok(body)
}

/// The answer to one request. Pure but for reading the project's file.
pub(crate) fn respond_range(
    home: &Path,
    method: &str,
    uri: &str,
    asked: Option<&str>,
) -> Response<Vec<u8>> {
    let head = method.eq_ignore_ascii_case("HEAD");
    let mut response = serve(home, method, uri, asked.filter(|_| !head));
    if head {
        response.body_mut().clear();
    }
    response
}

fn serve(home: &Path, method: &str, uri: &str, asked: Option<&str>) -> Response<Vec<u8>> {
    let head = method.eq_ignore_ascii_case("HEAD");
    if !head && !method.eq_ignore_ascii_case("GET") {
        return plain(StatusCode::METHOD_NOT_ALLOWED, "read only");
    }
    let (path, query) = split(uri);
    let (slug, file) = match resolve(home, path) {
        Ok(found) => found,
        Err(Refusal::Forbidden) => return plain(StatusCode::FORBIDDEN, "not allowed"),
        Err(Refusal::NotFound) => return plain(StatusCode::NOT_FOUND, "not found"),
    };
    let name = file.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let is_page = name == "index.html"
        && file
            .parent()
            .is_some_and(|p| p.parent().is_some_and(|c| c.ends_with("create")));
    let Ok(metadata) = std::fs::metadata(&file) else {
        return plain(StatusCode::NOT_FOUND, "not found");
    };
    let len = metadata.len();
    let inject_clock = is_page && query.split('&').any(|pair| pair == "clock=1");
    if is_page && len > create_range::MAX_PIECE {
        return plain(StatusCode::PAYLOAD_TOO_LARGE, "preview page exceeds 8 MiB");
    }
    if head {
        let mut response = reply(StatusCode::OK, mime(name), Some(&slug), Vec::new());
        // A transformed page's final length cannot be known without reading it.
        if !inject_clock {
            response
                .headers_mut()
                .insert(header::CONTENT_LENGTH, len.into());
        }
        return response;
    }
    let part = match asked.filter(|_| !is_page).map(|h| range(h, len)) {
        Some(Err(create_range::Unsatisfiable)) => {
            let r = reply_part(
                StatusCode::RANGE_NOT_SATISFIABLE,
                mime(name),
                Some(&slug),
                Vec::new(),
                Some(format!("bytes */{len}")),
            );
            return r;
        }
        Some(Ok(part)) => part,
        None => None,
    };
    let part = part
        .or_else(|| (len > create_range::MAX_PIECE).then_some((0, create_range::MAX_PIECE - 1)));
    let read = match part {
        Some((start, end)) => read_part(&file, start, end - start + 1),
        None => read_part(&file, 0, len),
    };
    let Ok(mut body) = read else {
        return plain(StatusCode::NOT_FOUND, "not found");
    };
    if inject_clock {
        let script = script::preview_script(&file);
        body = inject(&String::from_utf8_lossy(&body), &script).into_bytes();
    }
    match part {
        Some((start, end)) => reply_part(
            StatusCode::PARTIAL_CONTENT,
            mime(name),
            Some(&slug),
            body,
            Some(format!("bytes {start}-{end}/{len}")),
        ),
        None => reply(StatusCode::OK, mime(name), Some(&slug), body),
    }
}

/// Registers `regent-create` on the app builder.
pub(crate) fn register<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.register_asynchronous_uri_scheme_protocol(
        "regent-create",
        |_ctx, request, responder| {
            let (method, uri) = (request.method().to_string(), request.uri().to_string());
            let asked = request
                .headers()
                .get(header::RANGE)
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned);
            // File reads stay off the event loop.
            tauri::async_runtime::spawn_blocking(move || {
                let home = crate::deacon::regent_home();
                responder.respond(respond_range(&home, &method, &uri, asked.as_deref()));
            });
        },
    )
}

#[cfg(test)]
#[path = "tests/create_connections.rs"]
mod connection_tests;
#[cfg(test)]
#[path = "tests/create_scheme.rs"]
mod tests;

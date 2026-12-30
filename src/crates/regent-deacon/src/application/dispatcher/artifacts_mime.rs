//! What kind of file an artifact is, from its name alone: the Artifacts
//! window's three viewer buckets and a best-effort MIME type.

use std::path::Path;

/// Classify a file name by extension into the three viewer buckets.
pub(super) fn classify_kind(name: &str) -> &'static str {
    match extension(name).as_str() {
        "md" | "markdown" | "txt" | "json" | "csv" | "log" | "toml" | "yaml" | "yml" | "rs"
        | "ts" | "tsx" | "js" | "py" | "html" | "css" | "xml" | "sh" => "text",
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "bmp" | "tif" | "tiff" | "avif" => {
            "image"
        }
        _ => "other",
    }
}

/// Best-effort MIME from extension; unknown types fall back to octet-stream.
pub(super) fn guess_mime(name: &str) -> &'static str {
    match extension(name).as_str() {
        "md" | "markdown" => "text/markdown",
        "txt" | "log" => "text/plain",
        "json" => "application/json",
        "csv" => "text/csv",
        "toml" => "application/toml",
        "yaml" | "yml" => "application/yaml",
        "html" => "text/html",
        "css" => "text/css",
        "xml" => "application/xml",
        "js" => "text/javascript",
        "rs" | "ts" | "tsx" | "py" | "sh" => "text/plain",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "bmp" => "image/bmp",
        "tif" | "tiff" => "image/tiff",
        "avif" => "image/avif",
        "pdf" => "application/pdf",
        _ => "application/octet-stream",
    }
}

/// Lowercased final extension of `name` (empty when it has none). `docx.pdf`
/// resolves to `pdf`, matching how the shell would open it.
fn extension(name: &str) -> String {
    Path::new(name)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}

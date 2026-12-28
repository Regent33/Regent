/// The hosts the renderer's lockdown allows; a test holds this to its source.
const HOSTS: [&str; 5] = [
    "cdnjs.cloudflare.com",
    "cdn.jsdelivr.net",
    "unpkg.com",
    "fonts.googleapis.com",
    "fonts.gstatic.com",
];

/// Where the app's own page may embed a project (production, and `bun dev`).
pub(crate) const APP_ORIGINS: &str =
    "tauri://localhost http://tauri.localhost http://localhost:3000";

fn hosts() -> String {
    HOSTS.map(|h| format!("https://{h}")).join(" ")
}

/// The policy for one project's files. The page may load from its own folder
/// only (both forms of the scheme's address, never the whole scheme or
/// 'self'), so one project can never read another's; plus data:, blob: and
/// the renderer's five hosts.
pub(crate) fn csp(slug: &str) -> String {
    let own = format!("http://regent-create.localhost/{slug}/ regent-create://localhost/{slug}/");
    let hosts = hosts();
    format!(
        "default-src {own} data: blob: {hosts}; \
         script-src 'unsafe-inline' 'unsafe-eval' {own} {hosts}; \
         style-src 'unsafe-inline' {own} {hosts}; \
         connect-src {own} {hosts}; \
         form-action 'none'; \
         frame-ancestors {APP_ORIGINS}"
    )
}

/// A refusal is plain text that may load nothing.
pub(super) fn refused_csp() -> String {
    format!("default-src 'none'; frame-ancestors {APP_ORIGINS}")
}

pub(crate) fn mime(name: &str) -> &'static str {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "txt" => "text/plain; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "ico" => "image/x-icon",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" | "opus" => "audio/ogg",
        "m4a" => "audio/mp4",
        "aac" => "audio/aac",
        "flac" => "audio/flac",
        _ => "application/octet-stream",
    }
}

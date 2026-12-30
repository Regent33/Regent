//! Which release, which file and which servers count. The address is built
//! here; nothing remote, and nothing the page says, becomes part of it except
//! a version number in the strict form below.

use serde_json::Value;
use tauri::Url;

pub(super) const RELEASES: &str = "https://github.com/Regent33/Regent/releases";
/// Where GitHub keeps release files; the only other servers that may send one.
const FILE_SERVERS: [&str; 2] = [
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
];

/// Regent Setup's file name for this computer, or `None` where there is no
/// Setup. (GitHub turns the space in "Regent Setup" into a dot.)
pub(super) fn setup_name(version: &str) -> Option<String> {
    let kind = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => "x64-setup.exe",
        ("linux", "x86_64") => "amd64.AppImage",
        _ => return None,
    };
    Some(format!("Regent.Setup_{version}_{kind}"))
}

/// "0.3.0", and nothing looser: it becomes part of an address.
pub(super) fn parse_version(text: &str) -> Option<[u32; 3]> {
    let mut parts = text.split('.').map(|part| {
        let plain = part == "0" || (part.len() <= 6 && !part.starts_with('0'));
        let digits = !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
        (plain && digits).then(|| part.parse().ok()).flatten()
    });
    let version = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(version)
}

/// The version to install, from the engine's answer to `update.status`. Never
/// one older than this App (`own`).
pub(super) fn offered(answer: &Value, own: &str) -> Option<String> {
    let status = &answer["result"];
    let latest = status["latest"].as_str()?;
    let not_older = parse_version(latest)? >= parse_version(own)?;
    (status["available"] == true && not_older).then(|| latest.to_owned())
}

/// The hash in a `<name>.sha256` file: "<64 hex digits>  <name>".
pub(super) fn checksum(file: &[u8]) -> Option<String> {
    let hash = std::str::from_utf8(file).ok()?.split_whitespace().next()?;
    let whole = hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit());
    whole.then(|| hash.to_ascii_lowercase())
}

/// Whether a `<name>.sha256` file is about the Setup called `name` (see
/// `setup_name` for the dot).
pub(super) fn is_about(file: &[u8], name: &str) -> bool {
    let text = std::str::from_utf8(file).unwrap_or_default().trim_end();
    text.split_once("  ")
        .is_some_and(|(_, theirs)| theirs.replace(' ', ".") == name)
}

/// Whether a download that began at `first` may be sent on to `next`.
pub(super) fn allowed(first: &Url, next: &Url) -> bool {
    let file_server = next.scheme() == "https"
        && next.port().is_none()
        && next.host_str().is_some_and(|h| FILE_SERVERS.contains(&h));
    next.origin() == first.origin() || file_server
}

#[cfg(test)]
#[path = "tests/release.rs"]
mod tests;

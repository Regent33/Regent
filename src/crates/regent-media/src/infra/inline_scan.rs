//! The pieces `inline_html` scans a page with: the patterns for tags and
//! attributes, MIME types, `data:` URIs and an async match-and-replace.

use super::network::ALLOWED_HOSTS;
use crate::domain::error::MediaError;
use base64::Engine as _;
use regex::Regex;
use std::future::Future;
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;
use url::Url;

/// A resolved reference: a file in the project, or an allowed CDN file.
#[derive(Clone)]
pub(super) enum Loc {
    Local(PathBuf),
    Remote(Url),
}

/// A local reference may only walk folders: no drive, no root, no `\\host`.
/// Judged on the text, before any disk call: resolving `\\host\share\x` makes
/// Windows open a file-sharing connection to that host, and with it sends the
/// owner's login hash.
pub(super) fn walks_only(path: &str) -> bool {
    !path.starts_with(['/', '\\'])
        && Path::new(path).components().all(|c| {
            matches!(
                c,
                Component::Normal(_) | Component::CurDir | Component::ParentDir
            )
        })
}

/// What to do with one reference.
pub(super) enum Action {
    Keep,
    Drop,
    Inline(Loc),
}

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("a valid pattern")
}

pub(super) static SCRIPT: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?is)<script\b([^>]*)>\s*</script>"));
pub(super) static LINK: LazyLock<Regex> = LazyLock::new(|| re(r"(?is)<link\b[^>]*>"));
pub(super) static MEDIA: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?is)<(?:img|source|video|audio|track|embed|input)\b[^>]*>"));
pub(super) static STYLE_BLOCK: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?is)(<style\b[^>]*>)(.*?)(</style>)"));
pub(super) static STYLE_ATTR: LazyLock<Regex> =
    LazyLock::new(|| re(r#"(?is)(\bstyle\s*=\s*")([^"]*)(")"#));
pub(super) static CSS_URL: LazyLock<Regex> =
    LazyLock::new(|| re(r#"(?is)url\(\s*(?:"([^"]*)"|'([^']*)'|([^)\s'"]+))\s*\)"#));
static ATTR: LazyLock<Regex> =
    LazyLock::new(|| re(r#"(?is)\s([a-zA-Z_:-]+)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+))"#));

pub(super) fn attr(tag: &str, name: &str) -> Option<String> {
    ATTR.captures_iter(tag)
        .find(|c| c[1].eq_ignore_ascii_case(name))
        .map(|c| {
            (2..=4)
                .find_map(|i| c.get(i))
                .map_or("", |m| m.as_str())
                .to_owned()
        })
}

pub(super) fn without_attr(tag: &str, name: &str) -> String {
    with_attr(tag, name, None)
}

/// `tag` with its attribute `name` set to `value`, or left out. Nothing else
/// in the tag changes, however much it looks like the old value.
pub(super) fn with_attr(tag: &str, name: &str, value: Option<&str>) -> String {
    ATTR.replace_all(tag, |c: &regex::Captures| {
        if !c[1].eq_ignore_ascii_case(name) {
            return c[0].to_owned();
        }
        value.map_or(String::new(), |v| format!(" {}=\"{v}\"", &c[1]))
    })
    .into_owned()
}

fn mime(name: &str) -> &'static str {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        "css" => "text/css",
        "js" | "mjs" => "text/javascript",
        _ => "application/octet-stream",
    }
}

pub(super) fn data_uri(loc: &Loc, bytes: &[u8]) -> String {
    let name = match loc {
        Loc::Local(p) => p.to_string_lossy().into_owned(),
        Loc::Remote(u) => u.path().to_owned(),
    };
    let body = base64::engine::general_purpose::STANDARD.encode(bytes);
    format!("data:{};base64,{body}", mime(&name))
}

/// `https` on an allowlisted CDN host only.
pub(super) fn remote(url: Url) -> Action {
    let ok = url.scheme() == "https"
        && url.username().is_empty()
        && matches!(url.port(), None | Some(443))
        && url.host_str().is_some_and(|h| ALLOWED_HOSTS.contains(&h));
    if ok {
        Action::Inline(Loc::Remote(url))
    } else {
        Action::Drop
    }
}

/// Rebuilds `text` with each match of `re` replaced by what `f` returns for its
/// groups (`None` keeps the match). Async, so each replacement can fetch.
pub(super) async fn replace_with<Fut>(
    re: &Regex,
    text: &str,
    mut f: impl FnMut(Vec<String>) -> Fut,
) -> Result<String, MediaError>
where
    Fut: Future<Output = Result<Option<String>, MediaError>>,
{
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    for caps in re.captures_iter(text) {
        let whole = caps.get(0).expect("whole match");
        out.push_str(&text[at..whole.start()]);
        at = whole.end();
        let groups = caps
            .iter()
            .map(|g| g.map_or(String::new(), |g| g.as_str().to_owned()));
        match f(groups.collect()).await? {
            Some(replacement) => out.push_str(&replacement),
            None => out.push_str(whole.as_str()),
        }
    }
    out.push_str(&text[at..]);
    Ok(out)
}

//! Makes a page self-contained: every script, stylesheet, image, font, video
//! and `url(...)` it loads becomes part of the file. Local files are read from
//! the project folder; a file from the allowlisted CDNs comes through the
//! `fetch` the caller passes (so tests never touch the network). A reference to
//! any other host is dropped: the page could not load it when rendered either.
//! Links (`<a href>`) are navigation, not resources, and stay as written.
//! Files a script requests at run time (`fetch("data.json")`) cannot be seen.

use super::inline_scan::{
    Action, CSS_URL, LINK, Loc, MEDIA, SCRIPT, STYLE_ATTR, STYLE_BLOCK, attr, data_uri, remote,
    replace_with, walks_only, with_attr, without_attr,
};
use crate::domain::error::MediaError;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use url::Url;

/// Everything inlined is held in memory (then again as base64), so an export
/// stops here in all and at this many network files (critic M5).
const MAX_TOTAL: usize = 50 * 1024 * 1024;
const MAX_FETCHES: usize = 200;

struct Inliner<F> {
    root: PathBuf,
    fetch: F,
    fetches: AtomicUsize,
    total: AtomicUsize,
}

/// `html` with everything it loads inside it. `root` is the project folder.
pub async fn inline_html<F, Fut>(html: &str, root: &Path, fetch: F) -> Result<String, MediaError>
where
    F: Fn(String) -> Fut,
    Fut: Future<Output = Result<Vec<u8>, MediaError>>,
{
    let inliner = Inliner {
        root: root.canonicalize()?,
        fetch,
        fetches: AtomicUsize::new(0),
        total: AtomicUsize::new(0),
    };
    let base = Loc::Local(inliner.root.clone());
    let page = replace_with(&SCRIPT, html, |g| inliner.script(g, &base)).await?;
    let page = replace_with(&LINK, &page, |g| inliner.link(g, &base)).await?;
    let page = replace_with(&MEDIA, &page, |g| inliner.media(g, &base)).await?;
    let page = replace_with(&STYLE_BLOCK, &page, |g| inliner.style(g, &base)).await?;
    replace_with(&STYLE_ATTR, &page, |g| inliner.style(g, &base)).await
}

impl<F, Fut> Inliner<F>
where
    F: Fn(String) -> Fut,
    Fut: Future<Output = Result<Vec<u8>, MediaError>>,
{
    fn act(&self, reference: &str, base: &Loc) -> Action {
        let reference = reference.trim().replace("&amp;", "&");
        if reference.is_empty() || reference.starts_with(['#', '{']) {
            return Action::Drop;
        }
        if reference.starts_with("data:") || reference.starts_with("blob:") {
            return Action::Keep;
        }
        let full = match reference.strip_prefix("//") {
            Some(rest) => format!("https://{rest}"),
            None => reference.clone(),
        };
        if let Ok(url) = Url::parse(&full) {
            return remote(url);
        }
        match base {
            Loc::Local(dir) => {
                let path = reference.split(['?', '#']).next().unwrap_or("");
                if !walks_only(path) {
                    return Action::Drop;
                }
                Action::Inline(Loc::Local(dir.join(path)))
            }
            Loc::Remote(url) => url.join(&reference).map_or(Action::Drop, remote),
        }
    }

    /// The file's bytes and final place; `None` when a local file is missing
    /// or sits outside the project. Every file counts toward [`MAX_TOTAL`],
    /// each time it is inlined; a network file also toward [`MAX_FETCHES`].
    async fn load(&self, loc: Loc) -> Result<Option<(Vec<u8>, Loc)>, MediaError> {
        match loc {
            Loc::Local(path) => {
                let Ok(real) = path.canonicalize() else {
                    return Ok(None);
                };
                if !real.starts_with(&self.root) || !real.is_file() {
                    return Ok(None);
                }
                // Counted before it is read: a clip may be 2 GB.
                self.count(std::fs::metadata(&real)?.len() as usize)?;
                Ok(Some((std::fs::read(&real)?, Loc::Local(real))))
            }
            Loc::Remote(url) => {
                if self.fetches.fetch_add(1, Ordering::Relaxed) >= MAX_FETCHES {
                    return Err(MediaError::Invalid(format!(
                        "the HTML export needs more than {MAX_FETCHES} files from the network; load fewer"
                    )));
                }
                let bytes = (self.fetch)(url.to_string()).await?;
                self.count(bytes.len())?;
                Ok(Some((bytes, Loc::Remote(url))))
            }
        }
    }

    fn count(&self, len: usize) -> Result<(), MediaError> {
        if self.total.fetch_add(len, Ordering::Relaxed) + len > MAX_TOTAL {
            return Err(MediaError::Invalid(format!(
                "the HTML export would hold over {} MB of files; use smaller or fewer ones",
                MAX_TOTAL / (1024 * 1024)
            )));
        }
        Ok(())
    }

    /// `Some(uri)` to put in place, `Some("")` to drop, `None` to keep.
    async fn uri(&self, reference: &str, base: &Loc) -> Result<Option<String>, MediaError> {
        match self.act(reference, base) {
            Action::Keep => Ok(None),
            Action::Drop => Ok(Some(String::new())),
            Action::Inline(loc) => Ok(self
                .load(loc)
                .await?
                .map(|(bytes, at)| data_uri(&at, &bytes))),
        }
    }

    /// The text of a script or stylesheet reference: `None` keeps the tag,
    /// `Some(None)` drops it.
    async fn text(
        &self,
        reference: &str,
        base: &Loc,
    ) -> Result<Option<Option<(String, Loc)>>, MediaError> {
        match self.act(reference, base) {
            Action::Keep => Ok(None),
            Action::Drop => Ok(Some(None)),
            Action::Inline(loc) => Ok(self
                .load(loc)
                .await?
                .map(|(bytes, at)| Some((String::from_utf8_lossy(&bytes).into_owned(), at)))),
        }
    }

    async fn script(&self, g: Vec<String>, base: &Loc) -> Result<Option<String>, MediaError> {
        let attrs = format!(" {}", g[1]);
        let Some(src) = attr(&attrs, "src") else {
            return Ok(None);
        };
        Ok(match self.text(&src, base).await? {
            None => None,
            Some(None) => Some(String::new()),
            Some(Some((code, _))) => Some(format!(
                "<script{}>{}</script>",
                without_attr(&attrs, "src"),
                code.replace("</script", "<\\/script")
            )),
        })
    }

    async fn link(&self, g: Vec<String>, base: &Loc) -> Result<Option<String>, MediaError> {
        let tag = &g[0];
        let Some(href) = attr(tag, "href") else {
            return Ok(None);
        };
        let sheet = attr(tag, "rel").is_some_and(|r| r.to_lowercase().contains("stylesheet"));
        if !sheet {
            return Ok(self.uri(&href, base).await?.map(|u| {
                if u.is_empty() {
                    u
                } else {
                    with_attr(tag, "href", Some(&u))
                }
            }));
        }
        Ok(match self.text(&href, base).await? {
            None => None,
            Some(None) => Some(String::new()),
            Some(Some((css, at))) => {
                let inner = match at {
                    Loc::Local(p) => {
                        Loc::Local(p.parent().map(Path::to_path_buf).unwrap_or_default())
                    }
                    remote => remote,
                };
                Some(format!("<style>{}</style>", self.css(&css, &inner).await?))
            }
        })
    }

    async fn media(&self, g: Vec<String>, base: &Loc) -> Result<Option<String>, MediaError> {
        // A browser prefers `srcset`, which may name any host, to the inlined `src`.
        let mut tag = without_attr(&g[0], "srcset");
        for name in ["src", "poster"] {
            let Some(value) = attr(&tag, name) else {
                continue;
            };
            if let Some(u) = self.uri(&value, base).await? {
                let kept = Some(&u).filter(|u| !u.is_empty()).map(String::as_str);
                tag = with_attr(&tag, name, kept);
            }
        }
        Ok((tag != g[0]).then_some(tag))
    }

    async fn style(&self, g: Vec<String>, base: &Loc) -> Result<Option<String>, MediaError> {
        Ok(Some(format!(
            "{}{}{}",
            g[1],
            self.css(&g[2], base).await?,
            g[3]
        )))
    }

    /// `url(...)` references inside CSS that sits at `base`.
    async fn css(&self, css: &str, base: &Loc) -> Result<String, MediaError> {
        replace_with(&CSS_URL, css, |g| async move {
            let reference = g[1..=3]
                .iter()
                .find(|s| !s.is_empty())
                .map_or("", String::as_str);
            Ok(self
                .uri(reference, base)
                .await?
                .map(|u| format!("url({u})")))
        })
        .await
    }
}

#[cfg(test)]
#[path = "tests/inline_html.rs"]
mod tests;

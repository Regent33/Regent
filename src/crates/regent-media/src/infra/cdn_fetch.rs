//! Fetches one file from an allowlisted CDN host for an HTML export. https
//! only, redirects only to allowlisted hosts, 10 MB at most.

use super::network::ALLOWED_HOSTS;
use crate::domain::error::MediaError;
use std::time::Duration;
use url::Url;

const MAX_BYTES: usize = 10 * 1024 * 1024;
// Google Fonts answers an unknown client with plain ttf; a browser gets woff2.
const AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0 Safari/537.36";

fn on_allowlist(url: &Url) -> bool {
    url.scheme() == "https" && url.host_str().is_some_and(|h| ALLOWED_HOSTS.contains(&h))
}

pub async fn fetch_cdn(url: String) -> Result<Vec<u8>, MediaError> {
    let fail =
        |why: String| MediaError::Invalid(format!("cannot fetch {url} for the HTML export: {why}"));
    let parsed = Url::parse(&url).map_err(|e| fail(e.to_string()))?;
    if !on_allowlist(&parsed) {
        return Err(fail("that host is not on the allowlist".into()));
    }
    let client = reqwest::Client::builder()
        .user_agent(AGENT)
        .timeout(Duration::from_secs(30))
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if on_allowlist(attempt.url()) {
                attempt.follow()
            } else {
                attempt.stop()
            }
        }))
        .build()
        .map_err(|e| fail(e.to_string()))?;
    let mut reply = client.get(parsed).send().await.map_err(|e| {
        fail(format!(
            "{e}; the export needs a connection once to inline it"
        ))
    })?;
    if !reply.status().is_success() {
        return Err(fail(format!("the server answered {}", reply.status())));
    }
    let mut body = Vec::new();
    while let Some(chunk) = reply.chunk().await.map_err(|e| fail(e.to_string()))? {
        body.extend_from_slice(&chunk);
        if body.len() > MAX_BYTES {
            return Err(fail("the file is over 10 MB".into()));
        }
    }
    Ok(body)
}

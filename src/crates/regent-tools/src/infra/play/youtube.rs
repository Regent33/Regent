//! Dependency-free YouTube web result resolver for `play`.
//!
//! The normal search page embeds `ytInitialData`, including `videoRenderer`
//! rows. Reading that public payload avoids making end users install Python or
//! yt-dlp merely to play a song. The optional yt-dlp resolver remains behind
//! this path as a compatibility fallback.

use crate::infra::net::with_causes;
use serde_json::Value;
use std::time::Duration;

const SEARCH_TIMEOUT_SECS: u64 = 10;

type Found = Option<(String, String)>;

/// `Ok(None)`: YouTube answered, and has no such video. `Err`: it couldn't be
/// asked, which must never be told to the user as "there is no such video".
pub(super) async fn resolve(query: &str) -> Result<Found, String> {
    let query_url = super::url_encode(query);
    let url = format!("https://www.youtube.com/results?search_query={query_url}&hl=en");
    search(&url, query).await
}

/// About one page in thirty arrives without its results in it; the next one has
/// them, so such a page is asked for once more.
async fn search(url: &str, query: &str) -> Result<Found, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(SEARCH_TIMEOUT_SECS))
        .user_agent(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
             (KHTML, like Gecko) Chrome/126.0 Safari/537.36",
        )
        .build()
        .map_err(|e| with_causes(&e))?;
    for _ in 0..2 {
        let reply = client.get(url).send().await;
        let reply = reply.and_then(reqwest::Response::error_for_status);
        let reply = reply.map_err(|e| with_causes(&e))?;
        let html = reply.text().await.map_err(|e| with_causes(&e))?;
        if let Some(data) = initial_data(&html) {
            return Ok(pick(&data, query));
        }
    }
    Err("YouTube's search page came without its results".to_owned())
}

fn pick(data: &Value, query: &str) -> Found {
    let mut rows = Vec::new();
    collect_video_rows(data, &mut rows);
    super::resolve::pick_best(&rows.join("\n"), query)
}

fn initial_data(html: &str) -> Option<Value> {
    const MARKERS: &[&str] = &[
        "var ytInitialData =",
        "window[\"ytInitialData\"] =",
        "ytInitialData =",
    ];
    for marker in MARKERS {
        let Some(start) = html.find(marker) else {
            continue;
        };
        let tail = &html[start + marker.len()..];
        let Some(open) = tail.find('{') else {
            continue;
        };
        let Some(json) = balanced_object(&tail[open..]) else {
            continue;
        };
        if let Ok(value) = serde_json::from_str(json) {
            return Some(value);
        }
    }
    None
}

/// Return the first complete JSON object while respecting braces inside JSON
/// strings. YouTube appends JavaScript after the object, so parsing the rest of
/// the page as JSON would fail.
fn balanced_object(input: &str) -> Option<&str> {
    let mut depth = 0_u32;
    let mut in_string = false;
    let mut escaped = false;
    for (index, ch) in input.char_indices() {
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '{' => depth += 1,
            '}' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(&input[..index + ch.len_utf8()]);
                }
            }
            _ => {}
        }
    }
    None
}

fn collect_video_rows(value: &Value, rows: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            if let Some(renderer) = map.get("videoRenderer")
                && let Some(row) = video_row(renderer)
            {
                rows.push(row);
            }
            for child in map.values() {
                collect_video_rows(child, rows);
            }
        }
        Value::Array(items) => {
            for child in items {
                collect_video_rows(child, rows);
            }
        }
        _ => {}
    }
}

fn video_row(renderer: &Value) -> Option<String> {
    let id = renderer.get("videoId")?.as_str()?.trim();
    if id.is_empty()
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return None;
    }
    let title = text(renderer.get("title")?)?;
    let channel = renderer
        .get("ownerText")
        .or_else(|| renderer.get("longBylineText"))
        .and_then(text)
        .unwrap_or_default();
    let views = renderer
        .get("viewCountText")
        .and_then(text)
        .map(|s| s.chars().filter(char::is_ascii_digit).collect::<String>())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "0".to_owned());
    Some(format!(
        "{}\t{}\t{}\t{}",
        id,
        one_line(&title),
        one_line(&channel),
        views
    ))
}

fn text(value: &Value) -> Option<String> {
    if let Some(simple) = value.get("simpleText").and_then(Value::as_str) {
        return Some(simple.to_owned());
    }
    let joined = value
        .get("runs")?
        .as_array()?
        .iter()
        .filter_map(|run| run.get("text").and_then(Value::as_str))
        .collect::<String>();
    (!joined.is_empty()).then_some(joined)
}

fn one_line(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
#[path = "tests/youtube.rs"]
mod tests;

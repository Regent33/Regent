//! Where `show_media` finds things: Wikipedia's search for pictures and GIFs,
//! YouTube for videos (the `play` tool's own resolver), Sketchfab for 3D
//! models. Each answer is parsed by a pure function, tested on real shapes.

use super::TIMEOUT;
use crate::infra::net::with_causes;
use crate::infra::play;
use serde_json::{Value, json};
use std::time::Duration;

/// The call's `tool.complete` preview holds 500 characters, and the App reads
/// the media out of it: a longer answer would arrive cut in half.
const MAX_CHARS: usize = 460;
/// Past this a GIF is still loading when Regent has finished talking.
const MAX_GIF_BYTES: u64 = 12_000_000;
/// Smaller than this it is a thumbnail; used only when nothing better exists.
const MIN_GIF_WIDTH: u64 = 300;

const WIKIPEDIA: &str = "https://en.wikipedia.org/w/api.php";
const SKETCHFAB: &str = "https://api.sketchfab.com/v3/search";

pub(super) async fn image(query: &str) -> Result<Option<Value>, String> {
    let page = [
        ("gsrsearch", query),
        ("prop", "pageimages"),
        ("piprop", "thumbnail"),
        ("pithumbsize", "960"),
    ];
    Ok(first_image(&wikipedia(&page).await?))
}

pub(super) async fn gif(query: &str) -> Result<Option<Value>, String> {
    let search = format!("{query} filemime:gif");
    let page = [
        ("gsrsearch", search.as_str()),
        ("gsrnamespace", "6"),
        ("prop", "imageinfo"),
        ("iiprop", "url|size"),
    ];
    Ok(first_gif(&wikipedia(&page).await?))
}

pub(super) async fn video(query: &str) -> Result<Option<Value>, String> {
    let found = play::resolve_video(query).await?;
    Ok(found.and_then(|(id, title)| {
        let url = format!("https://www.youtube.com/watch?v={id}");
        fits(media("video", &url, &title, "YouTube"))
    }))
}

pub(super) async fn model(query: &str) -> Result<Option<Value>, String> {
    let search = [("type", "models"), ("count", "8"), ("q", query)];
    Ok(first_model(&get(SKETCHFAB, &search).await?))
}

async fn wikipedia(extra: &[(&str, &str)]) -> Result<Value, String> {
    let mut query = vec![
        ("action", "query"),
        ("format", "json"),
        ("generator", "search"),
        ("gsrlimit", "8"),
    ];
    query.extend_from_slice(extra);
    let mut found = get(WIKIPEDIA, &query).await?;
    if refusal(&found).is_some() {
        tokio::time::sleep(Duration::from_millis(300)).await;
        found = get(WIKIPEDIA, &query).await?;
    }
    refusal(&found).map_or(Ok(()), Err)?;
    Ok(found)
}

/// A busy search answers 200 with an error inside, and works a moment later.
/// Read as an ordinary answer, it says that no such picture exists.
pub(super) fn refusal(found: &Value) -> Option<String> {
    Some(found.get("error")?["info"].as_str()?.to_owned())
}

async fn get(url: &str, query: &[(&str, &str)]) -> Result<Value, String> {
    let client = reqwest::Client::builder()
        .timeout(TIMEOUT)
        .user_agent("regent/0.2")
        .build()
        .map_err(|e| with_causes(&e))?;
    let url = reqwest::Url::parse_with_params(url, query).map_err(|e| with_causes(&e))?;
    let reply = client.get(url).send().await;
    let reply = reply.and_then(reqwest::Response::error_for_status);
    let reply = reply.map_err(|e| with_causes(&e))?;
    reply.json().await.map_err(|e| with_causes(&e))
}

fn media(kind: &str, url: &str, title: &str, source: &str) -> Value {
    let title: String = title.chars().take(80).collect();
    json!({ "kind": kind, "url": url, "title": title, "source": source })
}

fn fits(media: Value) -> Option<Value> {
    (media.to_string().len() <= MAX_CHARS).then_some(media)
}

/// The search's own order: `pages` is a map, so its position means nothing.
fn ranked(found: &Value) -> Vec<&Value> {
    let pages = found["query"]["pages"].as_object();
    let mut pages: Vec<&Value> = pages.into_iter().flat_map(|p| p.values()).collect();
    pages.sort_by_key(|p| p["index"].as_i64().unwrap_or(i64::MAX));
    pages
}

/// Without the tracking parameters Wikimedia adds to every link.
fn bare(url: &str) -> &str {
    url.split_once("?utm_").map_or(url, |(clean, _)| clean)
}

pub(super) fn first_image(found: &Value) -> Option<Value> {
    ranked(found).into_iter().find_map(|page| {
        let url = bare(page["thumbnail"]["source"].as_str()?);
        fits(media("image", url, page["title"].as_str()?, "Wikipedia"))
    })
}

pub(super) fn first_gif(found: &Value) -> Option<Value> {
    let gifs: Vec<(u64, Value)> = ranked(found)
        .into_iter()
        .filter_map(|page| {
            let file = &page["imageinfo"][0];
            if file["size"].as_u64()? > MAX_GIF_BYTES {
                return None;
            }
            let name = page["title"].as_str()?;
            let name = name.strip_prefix("File:").unwrap_or(name);
            let name = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
            let gif = media("gif", bare(file["url"].as_str()?), name, "Wikimedia");
            Some((file["width"].as_u64()?, fits(gif)?))
        })
        .collect();
    let big = gifs.iter().find(|(width, _)| *width >= MIN_GIF_WIDTH);
    big.or(gifs.first()).map(|(_, gif)| gif.clone())
}

pub(super) fn first_model(found: &Value) -> Option<Value> {
    found["results"].as_array()?.iter().find_map(|model| {
        if model["isAgeRestricted"].as_bool() == Some(true) {
            return None;
        }
        let uid = model["uid"].as_str()?;
        if !uid.chars().all(|c| c.is_ascii_alphanumeric()) {
            return None;
        }
        let url = format!("https://sketchfab.com/models/{uid}/embed");
        let source = model["user"]["displayName"].as_str().map_or_else(
            || "Sketchfab".to_owned(),
            |by| format!("by {} · Sketchfab", by.chars().take(60).collect::<String>()),
        );
        fits(media("model", &url, model["name"].as_str()?, &source))
    })
}

//! OpenRouter: what a model costs, and clips, which run as a job.
//! <https://openrouter.ai/docs/guides/overview/multimodal/video-generation.md>

use super::clip::Clip;
use super::cost::{Cost, NO_PRICE, clip_cost, image_cost};
use super::http::{Api, Found, Refused, said};
use super::job::{State, id_in};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as B64;
use serde_json::{Value, json};

const NO_ANSWER: &str = "the price list didn't answer";

pub(super) async fn image_price(api: &Api, model: &str) -> Cost {
    let path = format!("/images/models/{model}/endpoints");
    match api.get_public(&path).await {
        Ok(list) => image_cost(&list["endpoints"]),
        Err(_) => Cost::Unknown(NO_ANSWER),
    }
}

/// Fits the clip to what this model makes, and prices it, from OpenRouter's
/// public list. `asked`: the user named the length, so it isn't changed.
pub(super) async fn fit(
    api: &Api,
    model: &str,
    clip: &mut Clip,
    asked: bool,
) -> Result<Cost, String> {
    let Ok(list) = api.get_public("/videos/models").await else {
        return Ok(Cost::Unknown(NO_ANSWER));
    };
    let models = list["data"].as_array().ok_or(NO_PRICE)?;
    let Some(found) = models.iter().find(|m| m["id"] == model) else {
        return Err(format!(
            "OpenRouter has no video model called \"{model}\". Ask the user for another one."
        ));
    };
    let lengths: Vec<u64> = found["supported_durations"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_u64)
        .collect();
    if !lengths.is_empty() && !lengths.contains(&clip.seconds) {
        if asked {
            let list: Vec<String> = lengths.iter().map(u64::to_string).collect();
            return Err(format!(
                "{model} makes clips of {} seconds, not {}",
                list.join(", "),
                clip.seconds
            ));
        }
        clip.seconds = lengths.iter().copied().min().unwrap_or(clip.seconds);
    }
    // Named outright, so the price shown is for the clip that gets made.
    if clip.resolution.is_none() {
        let sizes = found["supported_resolutions"].as_array();
        let plain = sizes.is_some_and(|s| s.iter().any(|v| v == "720p"));
        clip.resolution = found["default_resolution"]
            .as_str()
            .or(plain.then_some("720p"))
            .map(str::to_owned);
    }
    Ok(clip_cost(
        &found["pricing_skus"],
        clip.seconds,
        clip.resolution.as_deref(),
    ))
}

pub(super) async fn start(api: &Api, model: &str, clip: &Clip) -> Result<String, String> {
    let picture = clip
        .first_frame
        .as_ref()
        .map(|frame| format!("data:{};base64,{}", frame.mime, B64.encode(&frame.bytes)));
    let mut body = clip.body();
    body["model"] = json!(model);
    if let Some(url) = picture {
        body["frame_images"] =
            json!([{"type": "image_url", "image_url": {"url": url}, "frame_type": "first_frame"}]);
    }
    id_in(&api.start("/videos", &body).await?["id"])
}

pub(super) async fn check(api: &Api, id: &str) -> Result<State, Refused> {
    let reply = api.get(&format!("/videos/{id}")).await?;
    Ok(match reply["status"].as_str() {
        // Built here, not taken from the reply: it is sent with the key.
        Some("completed") => State::Done(Found {
            url: api.url(&format!("/videos/{id}/content?index=0")),
            signed: true,
        }),
        Some("failed" | "cancelled" | "expired") => State::Failed(said(&reply)),
        _ => State::Working,
    })
}

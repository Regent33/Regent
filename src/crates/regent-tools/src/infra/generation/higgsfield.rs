//! Higgsfield: every request is a job, and the model's name is its address.
//! <https://docs.higgsfield.ai/docs/concepts/requests.md>

use super::clip::Frame;
use super::cost::Cost;
use super::http::{Api, Found, Refused, said};
use super::job::{State, id_in};
use serde_json::{Value, json};

pub(super) fn image_body(prompt: &str, size: Option<&str>) -> Value {
    let mut body = json!({"prompt": prompt});
    if let Some(shape) = size.and_then(shape_of) {
        body["aspect_ratio"] = json!(shape);
    }
    body
}

/// `1536x1024` as the shape Higgsfield asks for: `3:2`.
fn shape_of(size: &str) -> Option<String> {
    let (w, h) = size.split_once(['x', 'X'])?;
    let (w, h): (u32, u32) = (w.trim().parse().ok()?, h.trim().parse().ok()?);
    let (mut a, mut b) = (w, h);
    while b > 0 {
        (a, b) = (b, a % b);
    }
    (a > 0).then(|| format!("{}:{}", w / a, h / a))
}

/// Higgsfield prices a request without running it. The user's own words stay
/// here until they say yes.
pub(super) async fn price(api: &Api, model: &str, mut body: Value) -> Cost {
    body["prompt"] = json!("a price check");
    let quote = api.post(&format!("/estimate/{model}"), &body).await;
    let usd = quote.ok().and_then(|reply| {
        let usd = &reply["usd"];
        usd.as_f64().or_else(|| usd.as_str()?.parse().ok())
    });
    usd.map_or(
        Cost::Unknown("Higgsfield gave no price for it"),
        Cost::About,
    )
}

/// Hands the first frame over, and says where it went.
pub(super) async fn upload(api: &Api, frame: &Frame) -> Result<String, String> {
    let ask = json!({"content_type": frame.mime});
    let place = api.post("/files/generate-upload-url", &ask).await?;
    let (Some(to), Some(public)) = (place["upload_url"].as_str(), place["public_url"].as_str())
    else {
        return Err("Higgsfield didn't say where to send the picture".to_owned());
    };
    let headers = &place["upload_headers"];
    api.put(to, headers, frame.bytes.clone()).await?;
    Ok(public.to_owned())
}

pub(super) async fn start(api: &Api, model: &str, body: &Value) -> Result<String, String> {
    id_in(&api.start(&format!("/{model}"), body).await?["request_id"])
}

pub(super) async fn check(api: &Api, id: &str) -> Result<State, Refused> {
    let reply = api.get(&format!("/requests/{id}/status")).await?;
    let file = [&reply["video"]["url"], &reply["images"][0]["url"]]
        .into_iter()
        .find_map(Value::as_str);
    Ok(match (reply["status"].as_str(), file) {
        (Some("completed"), Some(url)) => State::Done(Found {
            url: url.to_owned(),
            signed: false,
        }),
        (Some("completed"), None) => State::Failed("it finished without a file".to_owned()),
        (Some("nsfw"), _) => State::Failed(
            "Higgsfield's content rules refused it, and nothing was charged".to_owned(),
        ),
        (Some("failed" | "canceled" | "cancelled"), _) => State::Failed(said(&reply)),
        _ => State::Working,
    })
}

/// Only works while the job is still in the queue.
pub(super) async fn cancel(api: &Api, id: &str) {
    let _ = api
        .post(&format!("/requests/{id}/cancel"), &json!({}))
        .await;
}

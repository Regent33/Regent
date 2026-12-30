//! Stable Diffusion WebUI, and Forge and SD.Next, which answer the same
//! requests. It has to be started with `--api`.

use super::http::Api;
use super::openai::{Picture, decoded};
use serde_json::json;

/// What its own window starts with; the API would take 50.
const STEPS: u32 = 20;

pub(super) async fn image(
    api: &Api,
    checkpoint: &str,
    prompt: &str,
    size: Option<&str>,
) -> Result<Picture, String> {
    let mut body = json!({
        "prompt": prompt,
        "steps": STEPS,
        "override_settings": {"sd_model_checkpoint": checkpoint},
    });
    if let Some(size) = size {
        let (wide, high) = size
            .split_once('x')
            .and_then(|(w, h)| Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?)))
            .ok_or("size is width x height here, such as 1024x1024")?;
        body["width"] = json!(wide);
        body["height"] = json!(high);
    }
    let reply = api.post("/sdapi/v1/txt2img", &body).await?;
    let picture = reply["images"][0].as_str();
    decoded(picture.ok_or("it answered without a picture")?)
}

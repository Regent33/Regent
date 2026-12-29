//! OpenAI's images, and any endpoint that copies them.
//! <https://developers.openai.com/api/docs/guides/image-generation>

use super::http::{Api, Found};
use super::settings::Provider;
use base64::Engine;
use base64::engine::general_purpose::STANDARD as B64;
use serde_json::{Value, json};

/// The picture itself, or where it is.
pub(super) enum Picture {
    Bytes(Vec<u8>),
    At(Found),
}

/// Asks for one picture at `path`; OpenRouter takes the same request at its
/// own. `response_format` is left out on purpose: the GPT image models refuse
/// it and always answer with the picture itself.
pub(super) async fn image(
    api: &Api,
    path: &str,
    model: &str,
    prompt: &str,
    size: Option<&str>,
) -> Result<Picture, String> {
    let mut body = json!({"model": model, "prompt": prompt, "n": 1});
    if let Some(size) = size {
        body["size"] = json!(size);
    }
    if api.provider == Provider::LocalAi {
        body["response_format"] = json!("b64_json");
    }
    let reply = api.post(path, &body).await?;
    let first: &Value = &reply["data"][0];
    if let Some(b64) = first["b64_json"].as_str() {
        return decoded(b64);
    }
    match first["url"].as_str() {
        Some(url) => Ok(Picture::At(Found {
            url: url.to_owned(),
            signed: false,
        })),
        None => Err("the provider answered without a picture".to_owned()),
    }
}

pub(super) fn decoded(b64: &str) -> Result<Picture, String> {
    let bytes = B64.decode(b64.trim());
    bytes
        .map(Picture::Bytes)
        .map_err(|_| "the picture came back damaged".to_owned())
}

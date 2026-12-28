//! Where a request goes, with which model and on whose key. A key only ever
//! goes to the host it was issued for.

use super::settings::{MediaChoice, Provider};
use crate::infra::vision_route::route_key;
use regent_kernel::key_var_for_host;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Image,
    Video,
    /// Music and sound effects.
    Audio,
}

impl Kind {
    fn word(self) -> &'static str {
        match self {
            Self::Image => "image",
            Self::Video => "video",
            Self::Audio => "audio",
        }
    }
}

pub(super) struct Route {
    pub(super) provider: Provider,
    pub(super) base: String,
    pub(super) key: String,
    pub(super) model: String,
}

const OWN_KEY: &str = "REGENT_IMAGE_API_KEY";

/// The provider and model for this request: the ones the user just named, else
/// the saved choice, else (images only) the older `REGENT_IMAGE_*` settings.
/// With none of them the answer is to ask, never to pick.
pub(super) fn route(
    kind: Kind,
    named: (Option<&str>, Option<&str>),
    saved: &MediaChoice,
    env: impl Fn(&str) -> Option<String>,
) -> Result<Route, String> {
    let named_provider = match named.0 {
        Some(name) => Some(
            Provider::parse(name)
                .filter(|p| *p != Provider::Unset)
                .ok_or_else(|| format!("there is no {} provider called \"{name}\"", kind.word()))?,
        ),
        None => Some(saved.provider).filter(|p| *p != Provider::Unset),
    };
    let from_env = |name: &str| env(&format!("REGENT_IMAGE_{name}"));
    let (provider, base, saved_model, older) = match named_provider {
        Some(provider) => {
            let base = provider.address(saved);
            let base = base.or_else(|| from_env("BASE_URL")).unwrap_or_default();
            let model = (provider == saved.provider).then(|| saved.model.clone());
            (provider, base, model, false)
        }
        None if kind == Kind::Image
            && (from_env("BASE_URL").is_some() || from_env("MODEL").is_some()) =>
        {
            let base = from_env("BASE_URL").unwrap_or("https://api.openai.com/v1".to_owned());
            (owner_of(&base), base, from_env("MODEL"), true)
        }
        None => return Err(ask_for(kind, "provider and model")),
    };
    supported(kind, provider, &base)?;
    let model = named
        .1
        .map(str::to_owned)
        .or(saved_model.filter(|m| !m.trim().is_empty()))
        // Codex picks its picture model itself.
        .or((provider == Provider::ChatGpt).then(|| "ChatGPT".to_owned()))
        .map(|m| m.trim().to_owned())
        .filter(|m| !m.is_empty())
        .ok_or_else(|| ask_for(kind, &format!("{} model", provider.label())))?;
    // An offline one is a file's name, and never part of an address.
    let extra = match provider.is_offline() {
        true => "/._:- ()[]+",
        false => "/._:-",
    };
    if !fits_a_url(&model, extra) {
        return Err(format!("\"{model}\" isn't a model name"));
    }
    let tool = format!("{}_generation", kind.word());
    let key = if older {
        route_key(&tool, OWN_KEY, &base, env)?
    } else if provider.is_free() {
        String::new()
    } else if provider == Provider::Custom {
        // Its own key, or none: a server on this machine needs no key.
        env(OWN_KEY)
            .or_else(|| key_var_for_host(&base).and_then(&env))
            .unwrap_or_default()
    } else {
        let var = key_var_for_host(&base).unwrap_or(OWN_KEY);
        env(var).ok_or_else(|| format!("{tool} needs an API key: set {var}"))?
    };
    Ok(Route {
        provider,
        base: base.trim().trim_end_matches('/').to_owned(),
        key,
        model,
    })
}

/// Text that goes into an address: plain characters and `extra`, never a step
/// up a folder.
pub(super) fn fits_a_url(text: &str, extra: &str) -> bool {
    !text.is_empty()
        && !text.starts_with('/')
        && !text.contains("..")
        && !text.contains("//")
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || extra.contains(c))
}

/// Which provider answers at `base`, for the older settings that name no one.
fn owner_of(base: &str) -> Provider {
    match key_var_for_host(base) {
        Some("OPENROUTER_API_KEY") => Provider::OpenRouter,
        Some("OPENAI_API_KEY") => Provider::OpenAi,
        Some("HIGGSFIELD_API_KEY") => Provider::Higgsfield,
        _ => Provider::Custom,
    }
}

fn supported(kind: Kind, provider: Provider, base: &str) -> Result<(), String> {
    match (kind, provider) {
        (Kind::Video, Provider::OpenAi) => Err(
            "OpenAI closed its video service (Sora) on 24 September 2026, so it can't make \
             clips. Ask the user to choose OpenRouter, Higgsfield, ComfyUI or LocalAI."
                .to_owned(),
        ),
        (Kind::Video, Provider::ChatGpt) => Err(
            "No ChatGPT plan makes clips: OpenAI closed its video service (Sora) on 24 September \
             2026. Ask the user to choose OpenRouter, Higgsfield, ComfyUI or LocalAI."
                .to_owned(),
        ),
        (Kind::Video, Provider::Custom | Provider::WebUi) => Err(
            "Clips can only be made with OpenRouter or Higgsfield, or on the user's own computer \
             with ComfyUI or LocalAI. Ask the user which one."
                .to_owned(),
        ),
        (Kind::Audio, Provider::ComfyUi | Provider::LocalAi) => Ok(()),
        (Kind::Audio, _) => Err(
            "Music and sounds are only made on the user's own computer so far, with ComfyUI or \
             LocalAI. Ask the user which one."
                .to_owned(),
        ),
        (Kind::Image, Provider::Custom) if base.trim().is_empty() => Err(
            "The custom image provider has no address yet. Ask the user for it, and to save \
                 it as generation.image.base_url in Settings."
                .to_owned(),
        ),
        _ => Ok(()),
    }
}

fn ask_for(kind: Kind, what: &str) -> String {
    let (word, providers) = match kind {
        Kind::Image => (
            "image",
            "openrouter, openai or higgsfield; chatgpt, on their ChatGPT plan; or free on their \
             own computer: comfyui, webui or localai",
        ),
        Kind::Video => (
            "video",
            "openrouter or higgsfield, or free on their own computer: comfyui or localai",
        ),
        Kind::Audio => ("audio", "comfyui or localai, free on their own computer"),
    };
    format!(
        "The user hasn't chosen the {what} for {word} generation. Ask them ({providers}) and \
         don't choose for them. Then call this again with `provider` and `model`. They can save \
         the choice in Settings, Image, video, sound, or with `regent generation {word} <provider> \
         <model>`."
    )
}

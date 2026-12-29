//! `image_generation`, `video_generation` and `audio_generation`: pictures,
//! clips and sound made by the provider the owner chose (`generation:` in
//! config.yaml), online or on their own computer. Nothing is chosen for them. A paid one asks first, each time,
//! with its price.

mod audio_tool;
mod clip;
mod codex;
mod comfyui;
mod cost;
mod higgsfield;
mod http;
mod image_tool;
mod job;
mod local;
mod openai;
mod openrouter;
mod route;
mod save;
mod settings;
mod spend;
mod video_tool;
mod webui;

use crate::application::catalog::ToolCatalog;
use regent_kernel::RegentError;
use route::{Kind, Route};
use serde_json::Value;
use std::path::Path;
use std::sync::Arc;

pub use local::local_servers;
pub use settings::{GenerationConfig, MediaChoice, Provider, configure};

/// Registers the three tools. The deacon and the gateway defer them by default.
pub fn register_generation_tools(catalog: &mut ToolCatalog) -> Result<(), RegentError> {
    catalog.register(
        image_tool::definition(),
        Arc::new(image_tool::ImageGenerationTool::default()),
    )?;
    catalog.register(
        video_tool::definition(),
        Arc::new(video_tool::VideoGenerationTool::default()),
    )?;
    catalog.register(
        audio_tool::definition(),
        Arc::new(audio_tool::AudioGenerationTool::default()),
    )
}

/// What the tools take from outside. A test swaps each part.
struct Setup {
    settings: Box<dyn Fn() -> GenerationConfig + Send + Sync>,
    env: fn(&str) -> Option<String>,
    timing: job::Timing,
    /// Stands in for the provider's own address, in a test.
    at: Option<String>,
    codex: codex::Codex,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            settings: Box::new(settings::current),
            env: super::vision_route::nonempty_env,
            timing: job::Timing::default(),
            at: None,
            codex: codex::Codex::of_the_owner(),
        }
    }
}

impl Setup {
    fn route(&self, kind: Kind, named: (Option<&str>, Option<&str>)) -> Result<Route, String> {
        let saved = (self.settings)();
        let saved = match kind {
            Kind::Image => &saved.image,
            Kind::Video => &saved.video,
            Kind::Audio => &saved.audio,
        };
        let mut to = route::route(kind, named, saved, self.env)?;
        if let Some(at) = &self.at {
            to.base.clone_from(at);
        }
        Ok(to)
    }

    /// Opens the folder on the finished file; a test makes too many of them.
    fn show(&self, file: &Path) {
        if self.at.is_none() {
            super::reveal::reveal(file);
        }
    }
}

/// A text argument that says something.
fn text<'a>(args: &'a Value, name: &str) -> Option<&'a str> {
    args[name].as_str().map(str::trim).filter(|s| !s.is_empty())
}

/// A size or a shape: `1024x1024`, `720p`, `16:9`. The card shows it before
/// the price, so words that could read as another price are turned away.
fn shape<'a>(args: &'a Value, name: &str) -> Result<Option<&'a str>, String> {
    let given = text(args, name);
    if given.is_some_and(|s| s.len() > 12 || !route::fits_a_url(s, ":")) {
        return Err(format!(
            "{name} is one short value, such as 1024x1024, 720p or 16:9"
        ));
    }
    Ok(given)
}

#[cfg(test)]
#[path = "tests/audio.rs"]
mod audio_tests;
#[cfg(test)]
#[path = "tests/card.rs"]
mod card_tests;
#[cfg(test)]
#[path = "tests/comfyui.rs"]
mod comfyui_tests;
#[cfg(test)]
#[path = "tests/files.rs"]
mod files_tests;
#[cfg(test)]
#[path = "tests/image.rs"]
mod image_tests;
#[cfg(test)]
#[path = "tests/local.rs"]
mod local_tests;
#[cfg(test)]
#[path = "tests/offline.rs"]
mod offline_tests;
#[cfg(test)]
#[path = "tests/rig.rs"]
mod rig;
#[cfg(test)]
#[path = "tests/spending.rs"]
mod spending_tests;
#[cfg(test)]
#[path = "tests/stop.rs"]
mod stop_tests;
#[cfg(test)]
#[path = "tests/video.rs"]
mod video_tests;

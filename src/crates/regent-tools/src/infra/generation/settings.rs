//! `generation:` in config.yaml: who makes pictures, clips and sound, and with
//! which model. Nothing is set by default; Regent asks instead of picking.

use serde::{Deserialize, Serialize};
use std::sync::RwLock;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Provider {
    #[default]
    #[serde(rename = "")]
    Unset,
    #[serde(rename = "openrouter")]
    OpenRouter,
    #[serde(rename = "openai")]
    OpenAi,
    /// Images only: the owner's ChatGPT plan, through their own Codex.
    #[serde(rename = "chatgpt")]
    ChatGpt,
    #[serde(rename = "higgsfield")]
    Higgsfield,
    // --- on the owner's own computer: free, and no key is ever sent ---
    #[serde(rename = "comfyui")]
    ComfyUi,
    /// Stable Diffusion WebUI, or Forge or SD.Next, which copy it. Images only.
    #[serde(rename = "webui")]
    WebUi,
    #[serde(rename = "localai")]
    LocalAi,
    /// Images only: the owner's own OpenAI-style endpoint (`base_url`).
    #[serde(rename = "custom")]
    Custom,
}

impl Provider {
    pub(super) fn parse(name: &str) -> Option<Self> {
        serde_json::from_value(name.trim().to_lowercase().into()).ok()
    }

    /// The name people know it by.
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Unset => "no provider",
            Self::OpenRouter => "OpenRouter",
            Self::OpenAi => "OpenAI",
            Self::ChatGpt => "your ChatGPT plan, through Codex",
            Self::Higgsfield => "Higgsfield",
            Self::ComfyUi => "ComfyUI",
            Self::WebUi => "Stable Diffusion WebUI",
            Self::LocalAi => "LocalAI",
            Self::Custom => "your own endpoint",
        }
    }

    /// The word a setting or an argument spells it with.
    pub(super) fn id(self) -> &'static str {
        match self {
            Self::Unset => "",
            Self::OpenRouter => "openrouter",
            Self::OpenAi => "openai",
            Self::ChatGpt => "chatgpt",
            Self::Higgsfield => "higgsfield",
            Self::ComfyUi => "comfyui",
            Self::WebUi => "webui",
            Self::LocalAi => "localai",
            Self::Custom => "custom",
        }
    }

    fn base(self) -> Option<&'static str> {
        match self {
            Self::OpenRouter => Some("https://openrouter.ai/api/v1"),
            Self::OpenAi => Some("https://api.openai.com/v1"),
            Self::Higgsfield => Some("https://api.higgsfield.ai"),
            _ => None,
        }
    }

    /// Where a server on the owner's own computer listens unless they moved it.
    fn own_address(self) -> Option<&'static str> {
        match self {
            Self::ComfyUi => Some("http://127.0.0.1:8188"),
            Self::WebUi => Some("http://127.0.0.1:7860"),
            Self::LocalAi => Some("http://127.0.0.1:8080"),
            _ => None,
        }
    }

    /// Runs on the owner's own computer: free, and no key is ever sent.
    #[must_use]
    pub fn is_offline(self) -> bool {
        self.own_address().is_some()
    }

    /// Costs no money, so a job of the owner's own may use it unasked.
    pub(super) fn is_free(self) -> bool {
        self.is_offline() || self == Self::ChatGpt
    }

    /// Where to reach it. `saved` is the owner's own address for it.
    pub(super) fn address(self, saved: &MediaChoice) -> Option<String> {
        let saved_for_it = saved.provider == self || !self.is_offline();
        let own = Some(saved.base_url.trim()).filter(|url| saved_for_it && !url.is_empty());
        self.base()
            .or(own)
            .or(self.own_address())
            .map(str::to_owned)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MediaChoice {
    pub provider: Provider,
    pub model: String,
    /// For `custom`, and for an offline server that isn't at its usual address.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub base_url: String,
}

impl MediaChoice {
    fn is_unset(&self) -> bool {
        *self == Self::default()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GenerationConfig {
    pub image: MediaChoice,
    pub video: MediaChoice,
    /// Left out until it is chosen: an older Regent refuses a word it doesn't
    /// know, and with it the whole file.
    #[serde(skip_serializing_if = "MediaChoice::is_unset")]
    pub audio: MediaChoice,
}

impl GenerationConfig {
    #[must_use]
    pub fn is_unset(&self) -> bool {
        *self == Self::default()
    }
}

static CURRENT: RwLock<Option<GenerationConfig>> = RwLock::new(None);

/// Takes the owner's settings, at the start and on every change, for open
/// sessions too.
pub fn configure(chosen: &GenerationConfig) {
    *CURRENT.write().unwrap_or_else(|e| e.into_inner()) = Some(chosen.clone());
}

pub(super) fn current() -> GenerationConfig {
    let now = CURRENT.read().unwrap_or_else(|e| e.into_inner());
    now.clone().unwrap_or_default()
}

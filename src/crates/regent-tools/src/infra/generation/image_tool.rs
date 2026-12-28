//! `image_generation`: one picture from a prompt, saved and shown.

use super::cost::{Cost, NO_PRICE, openai_picture};
use super::http::Api;
use super::job;
use super::openai::{self, Picture};
use super::route::{Kind, Route};
use super::settings::Provider;
use super::{Setup, comfyui, higgsfield, openrouter, save, shape, spend, text, webui};
use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use serde_json::{Value, json};
use std::path::Path;

const TOOL: &str = "image_generation";

#[must_use]
pub(super) fn definition() -> ToolDefinition {
    ToolDefinition {
        name: TOOL.into(),
        description: "Make a picture from a text prompt with the image provider and model the \
                      user chose, and save it. Online ones cost money: the user approves each \
                      picture, with its price. chatgpt is their ChatGPT plan, no money, and takes a \
                      few minutes. comfyui, webui and localai run on the user's own computer, free. \
                      If none is chosen, ask the user which; never pick for them."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "prompt": {"type": "string", "description": "What the picture shows."},
                "size": {"type": "string", "description": "Optional, e.g. 1024x1024 or 1536x1024."},
                "provider": {
                    "type": "string",
                    "enum": [
                        "openrouter", "openai", "chatgpt", "higgsfield", "comfyui", "webui",
                        "localai", "custom"
                    ],
                    "description": "Only one the user named; else their saved choice."
                },
                "model": {
                    "type": "string",
                    "description": "Only one the user named. For comfyui, their workflow's name."
                }
            },
            "required": ["prompt"]
        }),
        toolset: "media".into(),
    }
}

#[derive(Default)]
pub(super) struct ImageGenerationTool {
    pub(super) setup: Setup,
}

#[async_trait]
impl ToolExecutor for ImageGenerationTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        let Some(prompt) = text(&args, "prompt") else {
            return Ok(tool_error_json("missing required parameter: prompt"));
        };
        Ok(match self.make(&args, prompt, ctx).await {
            Ok(made) => made.to_string(),
            Err(error) => tool_error_json(error),
        })
    }
}

impl ImageGenerationTool {
    async fn make(&self, args: &Value, prompt: &str, ctx: &ToolContext) -> Result<Value, String> {
        let named = (text(args, "provider"), text(args, "model"));
        let to = self.setup.route(Kind::Image, named);
        let free = to.as_ref().is_ok_and(|to| to.provider.is_free());
        spend::refuse_unattended(ctx, TOOL, free)?;
        let (to, size) = (to?, shape(args, "size")?);
        // A workflow brings its own size.
        let comfy = to.provider == Provider::ComfyUi;
        let size = size.filter(|_| !comfy);
        let flow = comfy.then(|| comfyui::workflow(ctx, &to.model, prompt, None));
        let flow = flow.transpose()?;
        let dir = save::folder(ctx, "image-gen")?;
        if to.provider == Provider::ChatGpt {
            let what = format!("One picture, {}. Prompt: \"{prompt}\"", Cost::Plan);
            spend::approve(ctx, TOOL, &what, to.provider).await?;
            let bytes = self.setup.codex.picture(prompt, size).await?;
            return self.keep(&bytes, &dir, &to, &Cost::Plan);
        }
        let api = Api::new(&to)?;

        let cost = match to.provider {
            Provider::OpenRouter => openrouter::image_price(&api, &to.model).await,
            Provider::Higgsfield => {
                higgsfield::price(&api, &to.model, higgsfield::image_body("", size)).await
            }
            Provider::OpenAi => openai_picture(&to.model, size),
            Provider::ComfyUi | Provider::WebUi | Provider::LocalAi => Cost::Free,
            Provider::ChatGpt => Cost::Plan,
            Provider::Custom | Provider::Unset => Cost::Unknown(NO_PRICE),
        };
        let from = to.provider.label();
        let shape = size.map(|s| format!("{s} ")).unwrap_or_default();
        let what = format!(
            "{} on {from}: one {shape}picture, {cost}. Prompt: \"{prompt}\"",
            to.model
        );
        spend::approve(ctx, TOOL, &what, to.provider).await?;

        let asked = match flow {
            Some(flow) => {
                let id = comfyui::start(&api, &flow).await;
                let id = id.map_err(|why| format!("{from} couldn't make it: {why}"))?;
                job::finished(&api, &id, self.setup.timing)
                    .await
                    .map(Picture::At)
            }
            None => self.ask(&api, &to, prompt, size).await,
        };
        let bytes = match asked? {
            Picture::Bytes(bytes) => bytes,
            Picture::At(found) => {
                let file = save::blank(&dir)?;
                let timing = self.setup.timing;
                job::fetch(&api, &found, file.path(), save::IMAGE_CAP, timing).await?;
                std::fs::read(file.path()).map_err(|e| e.to_string())?
            }
        };
        self.keep(&bytes, &dir, &to, &cost)
    }

    fn keep(&self, bytes: &[u8], dir: &Path, to: &Route, cost: &Cost) -> Result<Value, String> {
        let ending = save::image_ending(bytes)?;
        let file = save::blank(dir)?;
        std::fs::write(file.path(), bytes).map_err(|e| format!("can't save the picture: {e}"))?;
        let path = save::keep(file, "image", ending)?;
        self.setup.show(&path);
        Ok(json!({
            "ok": true,
            "path": path.display().to_string(),
            "bytes": bytes.len(),
            "provider": to.provider.id(),
            "model": to.model,
            "cost": cost.to_string(),
        }))
    }

    async fn ask(
        &self,
        api: &Api,
        to: &Route,
        prompt: &str,
        size: Option<&str>,
    ) -> Result<Picture, String> {
        let path = match to.provider {
            Provider::Higgsfield => {
                let body = higgsfield::image_body(prompt, size);
                let id = higgsfield::start(api, &to.model, &body).await?;
                let found = job::finished(api, &id, self.setup.timing).await;
                return found.map(Picture::At);
            }
            Provider::OpenRouter => "/images",
            Provider::LocalAi => "/v1/images/generations",
            _ => "/images/generations",
        };
        let made = match to.provider {
            Provider::WebUi => webui::image(api, &to.model, prompt, size).await,
            _ => openai::image(api, path, &to.model, prompt, size).await,
        };
        made.map_err(|why| format!("{} couldn't make it: {why}", to.provider.label()))
    }
}

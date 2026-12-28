//! `audio_generation`: music or a sound effect from a prompt, made on the
//! owner's own computer.

use super::cost::Cost;
use super::http::Api;
use super::route::{Kind, Route};
use super::settings::Provider;
use super::{Setup, comfyui, job, save, spend, text};
use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use serde_json::{Value, json};
use std::path::Path;

const TOOL: &str = "audio_generation";

pub(super) fn definition() -> ToolDefinition {
    ToolDefinition {
        name: TOOL.into(),
        description: "Make music or a sound effect from a text prompt with the provider and model \
                      the user chose, and save it. comfyui and localai run on the user's own \
                      computer, free. If none is chosen, ask the user which; never pick for them. \
                      For a simple sound that already exists, find_sounds is quicker."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "prompt": {"type": "string", "description": "Style, mood, instruments, or the sound."},
                "lyrics": {"type": "string", "description": "What is sung, if anything."},
                "duration_s": {"type": "integer", "minimum": 1, "maximum": 600},
                "provider": {
                    "type": "string",
                    "enum": ["comfyui", "localai"],
                    "description": "Only one the user named; else the saved choice is used."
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
pub(super) struct AudioGenerationTool {
    pub(super) setup: Setup,
}

#[async_trait]
impl ToolExecutor for AudioGenerationTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        Ok(match self.make(&args, ctx).await {
            Ok(made) => made.to_string(),
            Err(error) => tool_error_json(error),
        })
    }
}

impl AudioGenerationTool {
    async fn make(&self, args: &Value, ctx: &ToolContext) -> Result<Value, String> {
        let prompt = text(args, "prompt").ok_or("missing required parameter: prompt")?;
        let lyrics = text(args, "lyrics");
        let seconds = match &args["duration_s"] {
            Value::Null => None,
            given => Some(
                given
                    .as_u64()
                    .filter(|s| (1..=600).contains(s))
                    .ok_or("duration_s is a whole number of seconds, 1 to 600")?,
            ),
        };
        let named = (text(args, "provider"), text(args, "model"));
        // Only offline ones make sound, so nobody has to be there to pay.
        spend::refuse_unattended(ctx, TOOL, true)?;
        let to = self.setup.route(Kind::Audio, named)?;
        let comfy = to.provider == Provider::ComfyUi;
        let flow = comfy.then(|| comfyui::workflow(ctx, &to.model, prompt, lyrics));
        let flow = flow.transpose()?;
        let api = Api::new(&to)?;
        let dir = save::folder(ctx, "audio-gen")?;

        // A workflow brings its own length.
        let length = seconds.filter(|_| !comfy).map(|s| format!("{s}-second "));
        let from = to.provider.label();
        let what = format!(
            "{} on {from}: one {}sound, {}. Prompt: \"{prompt}\"",
            to.model,
            length.unwrap_or_default(),
            Cost::Free
        );
        spend::approve(ctx, TOOL, &what, to.provider).await?;

        let failed = |why: String| format!("{from} couldn't make it: {why}");
        let file = save::blank(&dir)?;
        if let Some(flow) = flow {
            let id = comfyui::start(&api, &flow).await.map_err(failed)?;
            let timing = self.setup.timing;
            let found = job::finished(&api, &id, timing).await?;
            job::fetch(&api, &found, file.path(), save::AUDIO_CAP, timing).await?;
        } else {
            let made = localai(&api, &to, (prompt, lyrics, seconds), file.path()).await;
            made.map_err(failed)?;
        }
        let ending = save::audio_ending(file.path())?;
        let path = save::keep(file, "audio", ending)?;
        self.setup.show(&path);
        Ok(json!({
            "ok": true,
            "path": path.display().to_string(),
            "provider": to.provider.id(),
            "model": to.model,
            "cost": Cost::Free.to_string(),
        }))
    }
}

/// It answers with the file itself, once that is made.
/// <https://localai.io/features/text-to-audio/>
async fn localai(
    api: &Api,
    to: &Route,
    (prompt, lyrics, seconds): (&str, Option<&str>, Option<u64>),
    dest: &Path,
) -> Result<(), String> {
    let mut body = json!({"model_id": to.model, "text": prompt});
    if let Some(lyrics) = lyrics {
        body["lyrics"] = json!(lyrics);
    }
    if let Some(seconds) = seconds {
        body["duration_seconds"] = json!(seconds);
    }
    api.post_for_file("/v1/sound-generation", &body, dest, save::AUDIO_CAP)
        .await
}

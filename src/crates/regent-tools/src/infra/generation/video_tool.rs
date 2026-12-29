//! `video_generation`: a clip from a prompt. Price, yes, start, wait, save.

use super::clip::{self, Clip, Started};
use super::http::{Api, Found};
use super::job::{self, CallOff, Ended, Timing};
use super::route::{Kind, Route};
use super::spend::{self, Which};
use super::{Setup, save, text};
use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const TOOL: &str = "video_generation";

#[must_use]
pub(super) fn definition() -> ToolDefinition {
    ToolDefinition {
        name: TOOL.into(),
        description: "Make an AI clip (footage: people, places, camera moves) with the video \
                      provider and model the user chose, and save it. Online ones cost money: \
                      the user approves each clip, with its price. comfyui and localai run on the \
                      user's own computer, free. Titles, logos, promos and other motion \
                      graphics belong in create_project, which is free and editable. If the \
                      request could mean either, set `ask_which`: a card asks the user. If no \
                      provider is chosen, ask the user which; never pick for them."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "prompt": {"type": "string", "description": "What happens in the clip."},
                "ask_which": {
                    "type": "boolean",
                    "description": "True when the user didn't say AI footage or motion graphics."
                },
                "duration_s": {"type": "integer", "description": "Seconds; 5 if not given."},
                "aspect": {"type": "string", "description": "16:9, 9:16 or 1:1."},
                "resolution": {"type": "string", "description": "720p, 1080p..."},
                "first_frame": {"type": "string", "description": "A picture file to start from."},
                "provider": {
                    "type": "string",
                    "enum": ["openrouter", "higgsfield", "comfyui", "localai"],
                    "description": "Only one the user named; else their saved choice."
                },
                "model": {
                    "type": "string",
                    "description": "Only one the user named. For comfyui, their workflow's name."
                },
                "job_id": {
                    "type": "string",
                    "description": "Collect a clip that wasn't ready last time. Nothing new to pay."
                }
            }
        }),
        toolset: "media".into(),
    }
}

#[derive(Default)]
pub(super) struct VideoGenerationTool {
    pub(super) setup: Setup,
}

#[async_trait]
impl ToolExecutor for VideoGenerationTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        Ok(match self.make(&args, ctx).await {
            Ok(made) => made.to_string(),
            Err(error) => tool_error_json(error),
        })
    }
}

impl VideoGenerationTool {
    async fn make(&self, args: &Value, ctx: &ToolContext) -> Result<Value, String> {
        let named = (text(args, "provider"), text(args, "model"));
        let to = self.setup.route(Kind::Video, named);
        let offline = to.as_ref().is_ok_and(|to| to.provider.is_offline());
        spend::refuse_unattended(ctx, TOOL, offline)
            .map_err(|why| format!("{why} Regent Create (create_project) is free."))?;
        let either = args["ask_which"] == true;
        if either && to.is_err() {
            let later = "you choose who makes it next, and see the price first";
            if spend::which(ctx, "AI video".to_owned(), later).await? == Which::Create {
                return Ok(use_create());
            }
        }
        let to = to.map_err(|why| match either {
            true => format!("The user picked the AI video, so leave out `ask_which` now. {why}"),
            false => why,
        })?;
        let from = to.provider.label();
        let api = Api::new(&to)?;
        let dir = save::folder(ctx, "video-gen")?;

        let (started, cost) = if let Some(id) = text(args, "job_id") {
            (Started::Job(job::id_in(&json!(id))?), None)
        } else {
            let mut clip = Clip::read(args, &to, ctx)?;
            let cost = clip::price(&api, &to, &mut clip, !args["duration_s"].is_null()).await?;
            let what = clip.summary(&to, &cost);
            if either {
                let label = format!("AI video, {cost}");
                if spend::which(ctx, label, &what).await? == Which::Create {
                    return Ok(use_create());
                }
            } else {
                let what = format!("{what}. Prompt: \"{}\"", clip.prompt);
                spend::approve(ctx, TOOL, &what, to.provider).await?;
            }
            let started = clip::start(&api, &to, &clip).await;
            let started = started.map_err(|why| format!("{from} didn't start it: {why}"))?;
            (started, Some(cost.to_string()))
        };
        let path = match started {
            Started::Made(found) => keep(&api, &found, &dir, self.setup.timing).await,
            Started::Job(id) => self.collected(&api, &to, &id, dir).await,
        };
        let path = path?;
        self.setup.show(&path);
        let mut made = json!({
            "ok": true,
            "path": path.display().to_string(),
            "provider": to.provider.id(),
            "model": to.model,
            "cost": cost,
        });
        // It is paid for, so a clip that can't be checked is kept, and said so.
        match regent_media::infra::probe_run::probe(&path).await {
            Ok(seen) => made["video"] = json!(seen),
            Err(why) => made["not_checked"] = json!(why.to_string()),
        }
        Ok(made)
    }

    /// On a task of its own: Stop, or a word said on a call, ends the wait, but
    /// a clip that is made and paid for anyway still lands in its folder.
    async fn collected(
        &self,
        api: &Api,
        to: &Route,
        id: &str,
        dir: PathBuf,
    ) -> Result<PathBuf, String> {
        let from = to.provider.label();
        tracing::info!(provider = to.provider.id(), job = %id, "waiting for a video");
        let stopped = CallOff::if_stopped(api, id);
        let work = collect(api.clone(), id.to_owned(), dir, self.setup.timing);
        let path = tokio::spawn(work).await;
        stopped.no_more();
        let path = path.unwrap_or_else(|gone| Err(Ended::Unfinished(gone.to_string())));
        path.map_err(|ended| match ended {
            Ended::Failed(why) => format!("{from} couldn't make it: {why}"),
            Ended::Unfinished(why) => {
                let paid = match to.provider.is_offline() {
                    true => "It may still be made",
                    false => "It may still be made and charged",
                };
                format!(
                    "The clip isn't here yet ({why}). {paid}, so don't start another one. To \
                     collect it later at no extra cost, call this again with job_id \"{id}\", \
                     provider \"{}\" and model \"{}\".",
                    to.provider.id(),
                    to.model
                )
            }
        })
    }
}

async fn collect(api: Api, id: String, dir: PathBuf, timing: Timing) -> Result<PathBuf, Ended> {
    let found = job::wait(&api, &id, timing).await?;
    let file = save::blank(&dir).map_err(Ended::Unfinished)?;
    job::fetch(&api, &found, file.path(), save::VIDEO_CAP, timing)
        .await
        .map_err(Ended::Unfinished)?;
    let ending = save::video_ending(file.path()).map_err(Ended::Failed)?;
    let path = save::keep(file, "video", ending).map_err(Ended::Unfinished)?;
    tracing::info!(job = %id, file = %path.display(), "video generation saved");
    Ok(path)
}

/// A clip that is ready to be fetched.
async fn keep(api: &Api, found: &Found, dir: &Path, timing: Timing) -> Result<PathBuf, String> {
    let file = save::blank(dir)?;
    job::fetch(api, found, file.path(), save::VIDEO_CAP, timing).await?;
    let ending = save::video_ending(file.path())?;
    save::keep(file, "video", ending)
}

fn use_create() -> Value {
    json!({
        "ok": true,
        "chosen": "Regent Create",
        "next": "Make it with create_project and export_project. Nothing was generated or spent."
    })
}

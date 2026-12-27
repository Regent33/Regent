//! One clip, as asked for: read from the call, priced, and started.

use super::cost::Cost;
use super::http::{Api, Found};
use super::route::Route;
use super::settings::Provider;
use super::{comfyui, higgsfield, openrouter, save, shape, text};
use crate::domain::entities::ToolContext;
use base64::Engine;
use base64::engine::general_purpose::STANDARD as B64;
use serde_json::{Value, json};

const FRAME_CAP: u64 = 20 * 1024 * 1024;

pub(super) struct Clip {
    pub(super) prompt: String,
    pub(super) seconds: u64,
    pub(super) aspect: Option<String>,
    pub(super) resolution: Option<String>,
    pub(super) first_frame: Option<Frame>,
    /// ComfyUI's steps, with the prompt in them.
    flow: Option<Value>,
}

/// What starting a clip gives.
pub(super) enum Started {
    Job(String),
    /// The server answered only once it was made.
    Made(Found),
}

/// A picture sent along as the first frame.
pub(super) struct Frame {
    pub(super) name: String,
    pub(super) mime: &'static str,
    pub(super) bytes: Vec<u8>,
}

impl Clip {
    pub(super) fn read(args: &Value, to: &Route, ctx: &ToolContext) -> Result<Self, String> {
        let prompt = text(args, "prompt").ok_or("missing required parameter: prompt")?;
        let seconds = match &args["duration_s"] {
            Value::Null => 5,
            given => given
                .as_u64()
                .filter(|s| (1..=60).contains(s))
                .ok_or("duration_s is a whole number of seconds, 1 to 60")?,
        };
        let owned = |name: &str| Ok::<_, String>(shape(args, name)?.map(str::to_owned));
        let comfy = to.provider == Provider::ComfyUi;
        if comfy && text(args, "first_frame").is_some() {
            return Err(
                "Regent can't send a first picture to ComfyUI yet. Put it in the \
                        workflow, or leave out first_frame."
                    .to_owned(),
            );
        }
        let flow = comfy.then(|| comfyui::workflow(ctx, &to.model, prompt, None));
        Ok(Self {
            prompt: prompt.to_owned(),
            seconds,
            aspect: owned("aspect")?,
            resolution: owned("resolution")?,
            first_frame: text(args, "first_frame")
                .map(|path| Frame::open(path, ctx))
                .transpose()?,
            flow: flow.transpose()?,
        })
    }

    /// What both providers call these.
    pub(super) fn body(&self) -> Value {
        let mut body = json!({"prompt": self.prompt, "duration": self.seconds});
        if let Some(aspect) = &self.aspect {
            body["aspect_ratio"] = json!(aspect);
        }
        if let Some(resolution) = &self.resolution {
            body["resolution"] = json!(resolution);
        }
        body
    }

    /// What the user says yes to: model, provider, length and price come
    /// first, because a small card cuts the end off.
    pub(super) fn summary(&self, to: &Route, cost: &Cost) -> String {
        if self.flow.is_some() {
            // Its length and size are the workflow's own.
            return format!("{} on {}: one video, {cost}", to.model, to.provider.label());
        }
        let size = self.resolution.as_deref().map(|r| format!("{r} "));
        let sent = self.first_frame.as_ref();
        format!(
            "{} on {}: {}-second {}video, {cost}{}",
            to.model,
            to.provider.label(),
            self.seconds,
            size.unwrap_or_default(),
            sent.map(|frame| format!(". Your picture {} is sent there", frame.name))
                .unwrap_or_default(),
        )
    }
}

impl Frame {
    fn open(path: &str, ctx: &ToolContext) -> Result<Self, String> {
        let file = ctx.resolve(path).map_err(|e| e.to_string())?;
        let cannot = |e: std::io::Error| format!("can't open {path}: {e}");
        if std::fs::metadata(&file).map_err(cannot)?.len() > FRAME_CAP {
            return Err(format!("{path} is too big to send; 20 MB is the most"));
        }
        let bytes = std::fs::read(&file).map_err(cannot)?;
        let mime = match save::image_ending(&bytes) {
            Ok("png") => "image/png",
            Ok("jpg") => "image/jpeg",
            Ok("webp") => "image/webp",
            _ => return Err(format!("{path} isn't a PNG, JPEG or WebP picture")),
        };
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        Ok(Self {
            name: name.into_owned(),
            mime,
            bytes,
        })
    }
}

/// `asked`: the user named the length, so it isn't changed to fit the model.
pub(super) async fn price(
    api: &Api,
    to: &Route,
    clip: &mut Clip,
    asked: bool,
) -> Result<Cost, String> {
    if to.provider.is_offline() {
        return Ok(Cost::Free);
    }
    if to.provider == Provider::OpenRouter {
        return openrouter::fit(api, &to.model, clip, asked).await;
    }
    let mut body = clip.body();
    if clip.first_frame.is_some() {
        // Stands in until the user says yes and their picture may be sent.
        body["image_url"] = json!("https://example.com/first-frame.png");
    }
    Ok(higgsfield::price(api, &to.model, body).await)
}

pub(super) async fn start(api: &Api, to: &Route, clip: &Clip) -> Result<Started, String> {
    if to.provider == Provider::LocalAi {
        return localai(api, &to.model, clip).await.map(Started::Made);
    }
    let job = match (&clip.flow, to.provider) {
        (Some(flow), _) => comfyui::start(api, flow).await,
        (None, Provider::OpenRouter) => openrouter::start(api, &to.model, clip).await,
        _ => on_higgsfield(api, to, clip).await,
    };
    job.map(Started::Job)
}

/// <https://localai.io/docs/features/video-generation/>
async fn localai(api: &Api, model: &str, clip: &Clip) -> Result<Found, String> {
    let seconds = clip.seconds.to_string();
    let mut body = json!({"model": model, "prompt": clip.prompt, "seconds": seconds});
    match clip.resolution.as_deref().filter(|r| r.contains('x')) {
        Some(size) => body["size"] = json!(size),
        None if clip.resolution.is_none() && clip.aspect.is_none() => {}
        None => {
            return Err("LocalAI takes the shape in pixels, as `resolution`: 832x480".to_owned());
        }
    }
    if let Some(frame) = &clip.first_frame {
        body["start_image"] = json!(B64.encode(&frame.bytes));
    }
    let reply = api.post("/video", &body).await?;
    let url = reply["data"][0]["url"].as_str();
    Ok(Found {
        url: url.ok_or("it answered without a clip")?.to_owned(),
        signed: false,
    })
}

async fn on_higgsfield(api: &Api, to: &Route, clip: &Clip) -> Result<String, String> {
    let mut body = clip.body();
    if let Some(frame) = &clip.first_frame {
        body["image_url"] = json!(higgsfield::upload(api, frame).await?);
    }
    higgsfield::start(api, &to.model, &body).await
}

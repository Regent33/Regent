//! ComfyUI runs whatever workflow it is handed. The owner saves one from it
//! (Export, API format) as `workflows/<name>.json` in Regent's home, with
//! `{{prompt}}` where the text goes, and picks it by name like a model. For
//! music `{{lyrics}}` is filled too.
//! <https://docs.comfy.org/development/comfyui-server/comms_routes>

use super::http::{Api, Found, Refused};
use super::job::{State, id_in};
use super::local::workflows;
use crate::domain::entities::ToolContext;
use reqwest::Url;
use serde_json::{Value, json};

/// The workflow called `name`, ready to run: `prompt` in place of `{{prompt}}`,
/// and `lyrics` of `{{lyrics}}`.
pub(super) fn workflow(
    ctx: &ToolContext,
    name: &str,
    prompt: &str,
    lyrics: Option<&str>,
) -> Result<Value, String> {
    if name.contains(['/', '\\', ':']) {
        return Err(format!("\"{name}\" isn't a workflow name"));
    }
    let home = ctx.regent_home().ok_or("Regent has no home folder here")?;
    let file = home.join("workflows").join(format!("{name}.json"));
    let how = format!(
        "In ComfyUI choose Export (API), write {{{{prompt}}}} where the text goes, and save it as {}",
        file.display()
    );
    let saved = std::fs::read_to_string(&file).map_err(|_| match workflows(Some(home)) {
        none if none.is_empty() => format!("There is no workflow called \"{name}\". {how}"),
        saved => format!(
            "There is no workflow called \"{name}\". Saved: {}. Leave model out to use the one the user chose",
            saved.join(", ")
        ),
    })?;
    for (hole, wanted) in [("{{prompt}}", true), ("{{lyrics}}", lyrics.is_some())] {
        if wanted && !saved.contains(hole) {
            return Err(format!(
                "The workflow \"{name}\" has no {hole} in it. {how}"
            ));
        }
    }
    let mut flow: Value = serde_json::from_str(&saved)
        .ok()
        // Saved the ordinary way it is a drawing of the workflow, not the steps.
        .filter(|flow: &Value| flow.is_object() && flow["nodes"].is_null())
        .ok_or_else(|| format!("The workflow \"{name}\" can't be run as it is saved. {how}"))?;
    fill(&mut flow, prompt, lyrics.unwrap_or_default());
    Ok(flow)
}

/// Puts the words in, and a new seed: with the saved one ComfyUI would hand
/// back the same picture every time, as its own window doesn't either.
fn fill(at: &mut Value, prompt: &str, lyrics: &str) {
    match at {
        Value::String(text) => {
            // The prompt goes last, so nothing in it is taken for a hole.
            let filled = text.replace("{{lyrics}}", lyrics);
            *text = filled.replace("{{prompt}}", prompt);
        }
        Value::Array(items) => items.iter_mut().for_each(|v| fill(v, prompt, lyrics)),
        Value::Object(fields) => {
            for (name, value) in fields {
                if matches!(name.as_str(), "seed" | "noise_seed") && value.is_u64() {
                    *value = json!(uuid::Uuid::new_v4().as_fields().0);
                } else {
                    fill(value, prompt, lyrics);
                }
            }
        }
        _ => {}
    }
}

pub(super) async fn start(api: &Api, flow: &Value) -> Result<String, String> {
    id_in(&api.post("/prompt", &json!({"prompt": flow})).await?["prompt_id"])
}

pub(super) async fn check(api: &Api, id: &str) -> Result<State, Refused> {
    let reply = match api.get(&format!("/history/{id}")).await {
        Ok(reply) => reply,
        // It keeps its jobs in memory, so once it is gone they are too.
        Err(gone) if gone.status.is_none() => return Ok(State::Failed(gone.text)),
        Err(refused) => return Err(refused),
    };
    // It is written down only once it ended.
    let Some(job) = reply.get(id) else {
        return Ok(State::Working);
    };
    if job["status"]["status_str"] == "error" {
        return Ok(State::Failed(reason(&job["status"]["messages"])));
    }
    let file = saved(&job["outputs"]).and_then(|file| {
        let part = |name: &str| file[name].as_str().unwrap_or_default();
        let query = [
            ("filename", part("filename")),
            ("subfolder", part("subfolder")),
            ("type", "output"),
        ];
        Url::parse_with_params(&api.url("/view"), query).ok()
    });
    Ok(match file {
        Some(url) => State::Done(Found {
            url: url.into(),
            signed: false,
        }),
        None => State::Failed("the workflow saved no file; it needs a Save step".to_owned()),
    })
}

/// What a Save step wrote; not a preview. A clip often comes with a still of
/// itself and its sound, and music with a drawing of it, so a clip goes first
/// and sound second.
fn saved(outputs: &Value) -> Option<&Value> {
    const CLIPS: [&str; 2] = ["mp4", "webm"];
    const SOUND: [&str; 5] = ["flac", "mp3", "wav", "opus", "ogg"];
    let rank = |file: &&Value| {
        let name = file["filename"].as_str().unwrap_or_default().to_lowercase();
        match name.rsplit('.').next().unwrap_or_default() {
            end if CLIPS.contains(&end) => 0,
            end if SOUND.contains(&end) => 1,
            _ => 2,
        }
    };
    let kinds = outputs.as_object()?.values().filter_map(Value::as_object);
    let files = kinds.flat_map(|kinds| kinds.values());
    let files = files.filter_map(Value::as_array).flatten();
    files
        .filter(|file| file["type"] == "output")
        .min_by_key(rank)
}

fn reason(messages: &Value) -> String {
    let all = messages.as_array().into_iter().flatten();
    let mut errors = all.filter(|m| m[0] == "execution_error");
    let why = errors
        .next()
        .and_then(|m| m[1]["exception_message"].as_str());
    let why = why.map_or("it was stopped", str::trim);
    why.chars().take(300).collect()
}

/// Takes it out of the queue, or stops it.
// ponytail: an older ComfyUI ignores the id and stops whatever is running.
pub(super) async fn cancel(api: &Api, id: &str) {
    let _ = api.post("/queue", &json!({"delete": [id]})).await;
    let _ = api.post("/interrupt", &json!({"prompt_id": id})).await;
}

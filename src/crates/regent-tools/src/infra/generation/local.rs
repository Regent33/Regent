//! The servers on the owner's own computer that make pictures, clips and sound:
//! which ones run, and what each has to choose from. The App and the CLI show
//! this same list. Regent starts none of them.

use super::settings::{GenerationConfig, MediaChoice, Provider};
use regent_kernel::this_computer::{LOCALHOST, connect_patience};
use serde_json::{Value, json};
use std::path::Path;
use std::time::Duration;

/// One row each, running or not. `home` is where the owner's workflows are.
pub async fn local_servers(cfg: &GenerationConfig, home: Option<&Path>) -> Vec<Value> {
    let rows = [Provider::ComfyUi, Provider::WebUi, Provider::LocalAi].map(|provider| {
        let mut saved = [&cfg.image, &cfg.video, &cfg.audio].into_iter();
        let unset = MediaChoice::default();
        // The address the owner gave it, for whichever kind they did.
        let saved = saved.find(|c| c.provider == provider && !c.base_url.is_empty());
        let base = provider
            .address(saved.unwrap_or(&unset))
            .unwrap_or_default();
        row(provider, base.trim_end_matches('/').to_owned(), home)
    });
    futures::future::join_all(rows).await
}

async fn row(provider: Provider, base: String, home: Option<&Path>) -> Value {
    let (running, choices, start) = match provider {
        Provider::ComfyUi => {
            let answer = get(&format!("{base}/system_stats")).await;
            let running = answer.is_some_and(|v| v["system"].is_object());
            let start = "Open ComfyUI, or run its main.py.";
            (running, workflows(home), start)
        }
        Provider::WebUi => {
            let answer = get(&format!("{base}/sdapi/v1/sd-models")).await;
            let found = answer.as_ref().and_then(Value::as_array);
            let start = "Start the WebUI with --api.";
            (found.is_some(), names(found, "model_name"), start)
        }
        _ => {
            // llama.cpp uses the same port and also lists models, but has no /system.
            let here = get(&format!("{base}/system")).await;
            let running = here.is_some_and(|v| v.get("backends").is_some());
            let answer = match running {
                true => get(&format!("{base}/v1/models")).await,
                false => None,
            };
            let found = answer.as_ref().and_then(|v| v["data"].as_array());
            (running, names(found, "id"), "Run: local-ai run")
        }
    };
    json!({
        "provider": provider.id(), "name": provider.label(), "base_url": base,
        "running": running, "choices": choices, "start": start,
    })
}

/// What it says, soon or not at all: a stopped one must not hold up Settings.
async fn get(url: &str) -> Option<Value> {
    let client = reqwest::Client::builder()
        .connect_timeout(connect_patience(url))
        .resolve_to_addrs("localhost", &LOCALHOST)
        .timeout(Duration::from_secs(4))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .ok()?;
    let answer = client.get(url).send().await.ok()?;
    if !answer.status().is_success() {
        return None;
    }
    answer.json().await.ok()
}

fn names(found: Option<&Vec<Value>>, field: &str) -> Vec<String> {
    let found = found.into_iter().flatten();
    let names = found.filter_map(|m| m[field].as_str());
    names.map(str::to_owned).collect()
}

/// The workflows the owner saved, whether or not ComfyUI runs now.
pub(super) fn workflows(home: Option<&Path>) -> Vec<String> {
    let dir = home.and_then(|home| std::fs::read_dir(home.join("workflows")).ok());
    let files = dir.into_iter().flatten().flatten().map(|file| file.path());
    let saved = files.filter(|file| file.extension().is_some_and(|end| end == "json"));
    let mut names: Vec<String> = saved
        .filter_map(|file| Some(file.file_stem()?.to_str()?.to_owned()))
        .collect();
    names.sort();
    names
}

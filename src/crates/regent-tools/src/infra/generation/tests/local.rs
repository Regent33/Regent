//! The list of servers on the owner's own computer.

use super::local::local_servers;
use super::rig::*;
use super::{GenerationConfig, MediaChoice, Provider};
use serde_json::{Value, json};

fn at(provider: Provider, address: &str) -> MediaChoice {
    MediaChoice {
        base_url: format!("{address}/"),
        ..chosen(provider, "")
    }
}

#[tokio::test]
async fn it_says_which_run_and_what_they_offer() {
    let one = |answers: &'static [(&str, &str)]| {
        Fake::new(move |_, line, _| {
            let known = answers.iter().find(|(asked, _)| *asked == line);
            match known {
                Some((_, said)) => Reply::Json(200, serde_json::from_str(said).unwrap()),
                None => Reply::Json(404, json!({})),
            }
        })
    };
    let comfy = one(&[("GET /system_stats", r#"{"system": {"os": "nt"}}"#)]).await;
    let webui = one(&[(
        "GET /sdapi/v1/sd-models",
        r#"[{"title": "sdxl [31e3]", "model_name": "sdxl"}]"#,
    )]);
    let webui = webui.await;
    let localai = one(&[
        ("GET /system", r#"{"backends": ["diffusers"]}"#),
        (
            "GET /v1/models",
            r#"{"data": [{"id": "flux"}, {"id": "ace-step"}]}"#,
        ),
    ]);
    let localai = localai.await;
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().join("workflows");
    std::fs::create_dir(&dir).unwrap();
    for name in ["wan.json", "flux dev.json", "notes.txt"] {
        std::fs::write(dir.join(name), "{}").unwrap();
    }
    let cfg = GenerationConfig {
        image: at(Provider::WebUi, &webui.at),
        video: at(Provider::ComfyUi, &comfy.at),
        audio: at(Provider::LocalAi, &localai.at),
    };
    let rows = local_servers(&cfg, Some(home.path())).await;
    let short = |row: &Value| json!([row["provider"], row["running"], row["choices"]]);
    let short: Vec<Value> = rows.iter().map(short).collect();
    let expected = [
        json!(["comfyui", true, ["flux dev", "wan"]]),
        json!(["webui", true, ["sdxl"]]),
        json!(["localai", true, ["flux", "ace-step"]]),
    ];
    assert_eq!(short, expected);
    assert_eq!(rows[1]["base_url"], webui.at.as_str());

    // llama.cpp on LocalAI's usual port lists models too, and makes no pictures.
    let llama = one(&[("GET /v1/models", r#"{"data": [{"id": "qwen"}]}"#)]).await;
    let cfg = GenerationConfig {
        image: at(Provider::WebUi, &llama.at),
        video: at(Provider::ComfyUi, &llama.at),
        audio: at(Provider::LocalAi, &llama.at),
    };
    for row in local_servers(&cfg, None).await {
        assert_eq!(row["running"], false, "{row}");
        assert_eq!(row["choices"], json!([]), "{row}");
        assert!(!row["start"].as_str().unwrap().is_empty());
    }
}

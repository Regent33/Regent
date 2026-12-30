//! Servers you run: what each reports, and the `providers.local` rows the App
//! and the terminal build their pickers from. Stand-in hosts only; every kind
//! is pointed at one through config, so no real local server is ever probed.

use super::{fetch_local_models, local_servers};
use crate::domain::config::{DeaconConfig, ProviderKind};
use std::io::{Read, Write};

/// A host that answers every GET with `body` (JSON).
fn host(body: &'static str) -> String {
    host_as("200 OK", "application/json", body)
}

/// A host that answers every GET with `status`, `ctype` and `body`.
fn host_as(status: &'static str, ctype: &'static str, body: &'static str) -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut buf = [0; 2048];
            let _ = stream.read(&mut buf);
            let head = format!("HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nConnection: close");
            let _ = write!(
                stream,
                "{head}\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
        }
    });
    url
}

/// A port nothing listens on: connecting is refused at once.
fn dead() -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    format!("http://{}", listener.local_addr().unwrap())
}

#[tokio::test]
async fn each_kind_lists_what_its_server_reports() {
    let ollama = host(r#"{"models":[{"name":"llama3.2:latest"}]}"#);
    let llamacpp = host(r#"{"object":"list","data":[{"id":"qwen2.5-7b.gguf"}]}"#);
    assert_eq!(
        fetch_local_models(ProviderKind::Ollama, &ollama).await,
        Some(vec!["llama3.2:latest".to_owned()])
    );
    // A base pasted with its /v1 still finds /v1/models once.
    let pasted = format!("{llamacpp}/v1");
    for base in [llamacpp.as_str(), pasted.as_str()] {
        assert_eq!(
            fetch_local_models(ProviderKind::LlamaCpp, base).await,
            Some(vec!["qwen2.5-7b.gguf".to_owned()])
        );
    }
    // Running with nothing pulled is an empty list; not running is None.
    let empty = host(r#"{"models":[]}"#);
    assert_eq!(
        fetch_local_models(ProviderKind::Ollama, &empty).await,
        Some(vec![])
    );
    assert_eq!(fetch_local_models(ProviderKind::Vllm, &dead()).await, None);
}

/// Another program on the port is not a server with no models: Apache's 404
/// page sat on llama.cpp's :8080 and was reported "running, load a model".
#[tokio::test]
async fn another_program_on_the_port_is_not_running() {
    let apache = host_as(
        "404 Not Found",
        "text/html",
        "<html><h1>Not Found</h1></html>",
    );
    let spa = host_as("200 OK", "text/html", "<!doctype html><div id=app></div>");
    let other_json = host(r#"{"status":"ok"}"#);
    for base in [&apache, &spa, &other_json] {
        assert_eq!(
            fetch_local_models(ProviderKind::LlamaCpp, base).await,
            None,
            "{base}"
        );
    }
    assert_eq!(
        fetch_local_models(ProviderKind::Ollama, &other_json).await,
        None
    );
}

#[tokio::test]
async fn every_server_you_run_gets_a_row_configured_or_not() {
    let llamacpp = host(r#"{"data":[{"id":"qwen2.5-7b.gguf"}]}"#);
    let (lm, vllm, lite) = (dead(), dead(), dead());
    let ollama = host(r#"{"models":[]}"#);
    let yaml = format!(
        "_config_version: 1
providers:
  llamacpp: {{ kind: llamacpp, base_url: '{llamacpp}' }}
  ollama: {{ kind: ollama, base_url: '{ollama}' }}
  lmstudio: {{ kind: lmstudio, base_url: '{lm}' }}
  vllm: {{ kind: vllm, base_url: '{vllm}' }}
  litellm: {{ kind: litellm, base_url: '{lite}' }}
  cloud: {{ kind: ollama-cloud, api_key_env: K }}
"
    );
    let cfg: DeaconConfig = serde_yaml::from_str(&yaml).unwrap();
    let rows = local_servers(&cfg).await;
    let kinds: Vec<_> = rows.iter().map(|r| r["kind"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["lmstudio", "llamacpp", "vllm", "litellm", "ollama"]);
    let row = |k: &str| rows.iter().find(|r| r["kind"] == k).unwrap().clone();
    let cpp = row("llamacpp");
    assert_eq!(cpp["provider"], "llamacpp");
    assert_eq!(cpp["base_url"], llamacpp.as_str());
    assert_eq!(cpp["running"], true);
    assert_eq!(cpp["models"], serde_json::json!(["qwen2.5-7b.gguf"]));
    assert_eq!(cpp["name"], "llama.cpp server");
    assert_eq!(cpp["start"], "llama-server -m <model.gguf>");
    let lm = row("lmstudio");
    assert_eq!(
        (lm["running"].clone(), lm["models"].clone()),
        (false.into(), serde_json::json!([]))
    );
    let ol = row("ollama");
    assert_eq!(
        (ol["running"].clone(), ol["load"].clone()),
        (true.into(), "ollama pull llama3.2".into())
    );
}

/// Nothing configured: each kind still has a row, at its documented port, with
/// no provider name, so a picker can offer it and add it on pick.
#[test]
fn an_unconfigured_kind_sits_at_its_default_port() {
    let cfg = DeaconConfig::default();
    let (provider, base) = super::target(&cfg, ProviderKind::LlamaCpp);
    assert_eq!(provider, None);
    assert_eq!(base, "http://localhost:8080");
}

/// A name already taken (here by the hosted service) is never reused: the
/// local server is offered under `<kind>-local` instead of clobbering it.
#[tokio::test]
async fn a_taken_name_is_never_offered_for_adding() {
    let yaml = "_config_version: 1\nproviders:\n  ollama: { kind: ollama, base_url: 'https://ollama.com', api_key_env: K }\n";
    let cfg: DeaconConfig = serde_yaml::from_str(yaml).unwrap();
    assert_eq!(super::target(&cfg, ProviderKind::Ollama).0, None);
    let rows = local_servers(&cfg).await;
    let ollama = rows.iter().find(|r| r["kind"] == "ollama").unwrap();
    assert_eq!(ollama["add_as"], "ollama-local");
    let cpp = rows.iter().find(|r| r["kind"] == "llamacpp").unwrap();
    assert_eq!(cpp["add_as"], "llamacpp");
}

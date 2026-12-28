//! End to end, like `live_switch`: the main model is switched from OpenRouter
//! to a server you run (local Ollama, a llama.cpp server). The very next turn
//! goes to THAT server with NO Authorization header, and OpenRouter's key never
//! reaches it (A5). Local listeners stand in through `base_url`; no real host,
//! server or key is used.

use super::live_switch_tests::{ENV_LOCK, Seen, boot, host, quiet};
use std::path::Path;
use std::time::{Duration, SystemTime};

const OR_KEY: &str = "or-local-test-key-not-a-secret";

/// config.yaml saved by another deacon (later mtime). `local_key` names the
/// var the local entry reads: none, or one that is unset (a server you run is
/// keyless either way).
fn save(home: &Path, primary: (&str, &str), kind: &str, local_key: &str, urls: (&str, &str)) {
    let ((provider, model), (or_url, local_url)) = (primary, urls);
    let key = if local_key.is_empty() {
        String::new()
    } else {
        format!(", api_key_env: {local_key}")
    };
    let yaml = format!(
        "memory: {{ embeddings: false }}
providers:
  openrouter: {{ kind: openrouter, base_url: '{or_url}', api_key_env: LOCAL_E2E_OR_KEY, models: [z-ai/glm] }}
  {kind}: {{ kind: {kind}, base_url: '{local_url}'{key} }}
agents_defaults:
  primary: {{ provider: {provider}, model: '{model}' }}
  auto_fallback: false
"
    );
    let file = home.join("config.yaml");
    std::fs::write(&file, yaml).unwrap();
    let later = SystemTime::now() + Duration::from_secs(5);
    let handle = std::fs::File::options().write(true).open(&file).unwrap();
    handle.set_modified(later).unwrap();
}

async fn switch_to_a_server_you_run(kind: &'static str, model: &str, local_key: &str) {
    let _env = ENV_LOCK.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().to_path_buf();
    // SAFETY: tests here that set variables hold ENV_LOCK.
    unsafe {
        std::env::set_var("REGENT_HOME", &home);
        std::env::set_var("LOCAL_E2E_OR_KEY", OR_KEY);
    }
    let (or_url, or_seen) = host("openrouter");
    let (local_url, local_seen) = host(kind);
    let urls = (or_url.as_str(), local_url.as_str());
    save(&home, ("openrouter", "z-ai/glm"), kind, local_key, urls);
    let (sessions, _dispatcher) = boot(&home, "openrouter/z-ai/glm");

    let sid = sessions.create_session().await.unwrap();
    assert_eq!(sessions.run_turn(&sid, "hi").await.unwrap(), "openrouter");
    let first = or_seen.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(first.auth, format!("Bearer {OR_KEY}"));

    save(&home, (kind, model), kind, local_key, urls);
    assert_eq!(sessions.run_turn(&sid, "again").await.unwrap(), kind);
    let next: Seen = local_seen.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(next.line, "POST /v1/chat/completions HTTP/1.1");
    assert_eq!(next.auth, "", "{kind}: no Authorization header at all");
    assert_eq!(next.body["model"], model);
    assert_eq!(sessions.model(), format!("{kind}/{model}"));
    let (_, local_rest) = quiet(&or_seen, &local_seen).await;
    assert!(
        local_rest.iter().all(|s| s.auth.is_empty()),
        "A5: no key reached {kind}"
    );
}

#[tokio::test]
async fn switching_to_local_ollama_reaches_it_with_no_key() {
    switch_to_a_server_you_run("ollama", "llama3.2", "").await;
}

/// The owner's llama.cpp server, with config naming its optional key var unset.
#[tokio::test]
async fn switching_to_a_llamacpp_server_reaches_it_with_no_key() {
    let unset = "LOCAL_E2E_LLAMACPP_KEY_THAT_IS_NOT_SET";
    switch_to_a_server_you_run("llamacpp", "qwen2.5-7b.gguf", unset).await;
}

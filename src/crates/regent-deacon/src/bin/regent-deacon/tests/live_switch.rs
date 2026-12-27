//! End to end (T4 step 7), through the deacon's own routing: another deacon
//! saves a new main model to config.yaml, on a provider other than OpenRouter
//! whose model id has a slash (NVIDIA NIM's `nvidia/nemotron-…`, also a valid
//! OpenRouter slug). The very next turn asks THAT provider's host, with ITS
//! key, for ITS id. Both hosts are local listeners standing in through
//! `base_url`, so nothing leaves the machine and no real key is used.

use super::{provider_factory_from, reload_from, routing_from};
use regent_deacon::{Dispatcher, SessionManager, load_config};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, RwLock};
use std::time::{Duration, SystemTime};

const OR_KEY: &str = "or-test-key-not-a-secret";
const NV_KEY: &str = "nv-test-key-not-a-secret";

/// What one stand-in host received: the request line, the bearer and the body.
pub(super) struct Seen {
    pub(super) line: String,
    pub(super) auth: String,
    pub(super) body: serde_json::Value,
}

/// A host that answers every chat call with its own `name` as the reply.
pub(super) fn host(name: &'static str) -> (String, Receiver<Seen>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let (mut line, mut auth, mut len) = (String::new(), String::new(), 0);
            reader.read_line(&mut line).unwrap();
            loop {
                let mut header = String::new();
                reader.read_line(&mut header).unwrap();
                let Some((key, value)) = header.trim_end().split_once(':') else {
                    break;
                };
                match key.to_ascii_lowercase().as_str() {
                    "authorization" => value.trim().clone_into(&mut auth),
                    "content-length" => len = value.trim().parse().unwrap(),
                    _ => {}
                }
            }
            let mut body = vec![0; len];
            reader.read_exact(&mut body).unwrap();
            let event = serde_json::json!({"choices": [{"index": 0,
                "delta": {"content": name}, "finish_reason": "stop"}]});
            let sse = format!("data: {event}\n\ndata: [DONE]\n\n");
            let head = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close";
            write!(
                stream,
                "{head}\r\nContent-Length: {}\r\n\r\n{sse}",
                sse.len()
            )
            .unwrap();
            let body = serde_json::from_slice(&body).unwrap_or_default();
            let line = line.trim_end().to_owned();
            tx.send(Seen { line, auth, body }).ok();
        }
    });
    (url, rx)
}

/// config.yaml as the TUI's deacon would save it, with a later mtime.
fn save(home: &Path, primary: (&str, &str), or_url: &str, nv_url: &str) {
    let (provider, model) = primary;
    let yaml = format!(
        "memory: {{ embeddings: false }}
providers:
  openrouter: {{ kind: openrouter, base_url: '{or_url}', api_key_env: T4_E2E_OR_KEY, models: [z-ai/glm] }}
  nvidia: {{ kind: nvidia, base_url: '{nv_url}', api_key_env: T4_E2E_NV_KEY, models: [nvidia/nemotron-x] }}
agents_defaults:
  primary: {{ provider: {provider}, model: {model} }}
  auto_fallback: false
"
    );
    let file = home.join("config.yaml");
    std::fs::write(&file, yaml).unwrap();
    let later = SystemTime::now() + Duration::from_secs(5);
    let handle = std::fs::File::options().write(true).open(&file).unwrap();
    handle.set_modified(later).unwrap();
}

/// Serializes the tests here that set process variables (REGENT_HOME, keys).
pub(super) static ENV_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// The deacon wired the way main.rs wires it, following config.yaml in `home`.
pub(super) fn boot(home: &Path, initial: &str) -> (Arc<SessionManager>, Arc<Dispatcher>) {
    let cfg = load_config(home).unwrap();
    let routing = Arc::new(RwLock::new(routing_from(&cfg)));
    let out_tx = regent_deacon::spawn_write_loop();
    let store = Arc::new(regent_store::Store::open(&home.join("state.db")).unwrap());
    let graph = Arc::new(regent_graph::GraphMemory::new(Arc::clone(&store)));
    let repo = regent_skills::FsSkillRepository::new(home.join("skills")).unwrap();
    let sessions = Arc::new(SessionManager::new(
        provider_factory_from(&routing, &out_tx),
        initial,
        store,
        Arc::clone(&graph),
        Arc::new(regent_skills::SkillLibrary::new(Arc::new(repo))),
        home.to_path_buf(),
        regent_agent::AgentConfig::default(),
        cfg.tools.clone(),
        out_tx.clone(),
    ));
    let live = Arc::new(crate::live::Live::start(&cfg, &graph));
    let dispatcher = Arc::new(
        Dispatcher::new(Arc::clone(&sessions), out_tx)
            .with_config(cfg)
            .with_reload(reload_from(&routing, &live))
            .with_config_file(home.to_path_buf()),
    );
    dispatcher.follow_on_turns();
    (sessions, dispatcher)
}

#[tokio::test]
async fn a_main_model_saved_elsewhere_reaches_its_own_host_with_its_own_key() {
    let _env = ENV_LOCK.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().to_path_buf();
    // SAFETY: tests here that set variables hold ENV_LOCK. REGENT_HOME
    // keeps the turn's .env re-merge inside the temp dir.
    unsafe {
        std::env::set_var("REGENT_HOME", &home);
        std::env::set_var("T4_E2E_OR_KEY", OR_KEY);
        std::env::set_var("T4_E2E_NV_KEY", NV_KEY);
    }
    let (or_url, or_seen) = host("openrouter");
    let (nv_url, nv_seen) = host("nvidia");
    save(&home, ("openrouter", "z-ai/glm"), &or_url, &nv_url);

    let (sessions, _dispatcher) = boot(&home, "openrouter/z-ai/glm");

    let sid = sessions.create_session().await.unwrap();
    assert_eq!(sessions.run_turn(&sid, "hi").await.unwrap(), "openrouter");
    let first = or_seen.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(first.auth, format!("Bearer {OR_KEY}"));
    assert_eq!(first.body["model"], "z-ai/glm");

    save(&home, ("nvidia", "nvidia/nemotron-x"), &or_url, &nv_url);
    assert_eq!(sessions.run_turn(&sid, "again").await.unwrap(), "nvidia");
    let next = nv_seen.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(next.line, "POST /v1/chat/completions HTTP/1.1");
    assert_eq!(next.auth, format!("Bearer {NV_KEY}"), "NVIDIA's own key");
    assert_eq!(next.body["model"], "nvidia/nemotron-x", "NVIDIA's own id");
    assert_eq!(sessions.model(), "nvidia/nvidia/nemotron-x");
    // A5: neither key ever reached the other host, a turn's later side calls
    // (title, review) included (critic M9): checked once both have gone quiet.
    let (or_rest, nv_rest) = quiet(&or_seen, &nv_seen).await;
    assert!(or_rest.iter().all(|s| s.auth != format!("Bearer {NV_KEY}")));
    assert!(nv_rest.iter().all(|s| s.auth != format!("Bearer {OR_KEY}")));
}

/// What each host receives until both stay quiet for half a second. Awaited,
/// not blocked on, so the turn's background calls run meanwhile.
pub(super) async fn quiet(a: &Receiver<Seen>, b: &Receiver<Seen>) -> (Vec<Seen>, Vec<Seen>) {
    let (mut from_a, mut from_b) = (Vec::new(), Vec::new());
    loop {
        tokio::time::sleep(Duration::from_millis(500)).await;
        let before = from_a.len() + from_b.len();
        from_a.extend(a.try_iter());
        from_b.extend(b.try_iter());
        if from_a.len() + from_b.len() == before {
            return (from_a, from_b);
        }
    }
}

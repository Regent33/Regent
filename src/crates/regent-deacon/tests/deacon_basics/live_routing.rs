//! A model switch reaches work that is already under way (T4 steps 5, 6):
//! a running turn takes it on its next model call, and a config.yaml saved by
//! ANOTHER deacon (the TUI's, the App's, the voice server's) reaches this one.

use crate::helpers::ScriptedProvider;
use crate::routing::{EchoModelProvider, make_manager_with_factory};
use async_trait::async_trait;
use regent_deacon::{ConfigReload, Dispatcher, SessionManager, load_config};
use regent_kernel::{ChatMessage, ToolCall};
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, ProviderError};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock, Weak};
use std::time::{Duration, SystemTime};
use tempfile::TempDir;

type Manager = Arc<OnceLock<Weak<SessionManager>>>;

/// The old model: its first call asks for a tool and, meanwhile, the user
/// switches to `m-two` (as the App's model menu would). Asked again it would
/// answer with its own name.
struct SwitchesWhileWorking {
    manager: Manager,
    calls: AtomicUsize,
}

#[async_trait]
impl ChatProvider for SwitchesWhileWorking {
    async fn complete(&self, _req: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        if self.calls.fetch_add(1, Ordering::SeqCst) > 0 {
            return Ok(ScriptedProvider::text_reply("m-one"));
        }
        self.manager
            .get()
            .and_then(Weak::upgrade)
            .unwrap()
            .set_model("m-two");
        let call = ToolCall {
            id: "c1".into(),
            name: "no_such_tool".into(),
            arguments: "{}".into(),
        };
        let mut reply = ScriptedProvider::text_reply("");
        reply.message = ChatMessage::assistant(None, vec![call]);
        reply.finish_reason = Some("tool_calls".into());
        Ok(reply)
    }

    fn model(&self) -> &str {
        "m-one"
    }
}

/// A background job is one long turn: before this, a switch reached it only
/// when the job ended. Now its next model call runs on the new model.
#[tokio::test]
async fn a_switch_while_a_turn_runs_reaches_its_next_model_call() {
    let dir = TempDir::new().unwrap();
    let manager: Manager = Arc::default();
    let old = Arc::new(SwitchesWhileWorking {
        manager: Arc::clone(&manager),
        calls: AtomicUsize::new(0),
    });
    let factory: regent_deacon::ProviderFactory = Arc::new(move |model: &str| {
        if model == "m-one" {
            Arc::clone(&old) as Arc<dyn ChatProvider>
        } else {
            Arc::new(EchoModelProvider {
                name: model.to_owned(),
            })
        }
    });
    let sm = make_manager_with_factory(&dir, "m-one", factory);
    manager.set(Arc::downgrade(&sm)).unwrap();

    let sid = sm.create_session().await.unwrap();
    assert_eq!(sm.run_turn(&sid, "do the job").await.unwrap(), "m-two");
}

fn write_config(home: &Path, provider: &str, model: &str) {
    let yaml = format!(
        "providers:
  openrouter: {{ kind: openrouter, api_key_env: T4_LIVE_OR, models: [z-ai/glm] }}
  nvidia: {{ kind: nvidia, api_key_env: T4_LIVE_NV, models: [nvidia/nemotron-x] }}
agents_defaults:
  primary: {{ provider: {provider}, model: {model} }}
"
    );
    let file = home.join("config.yaml");
    std::fs::write(&file, yaml).unwrap();
    // Coarse mtime clocks (FAT, some network drives) could hide a rewrite.
    let later = SystemTime::now() + Duration::from_secs(5);
    let handle = std::fs::File::options().write(true).open(&file).unwrap();
    handle.set_modified(later).unwrap();
}

/// The TUI's deacon saves a new main model; the App's deacon, running all
/// along, uses it on its next turn, without a restart, and names it.
#[tokio::test]
async fn a_config_yaml_saved_by_another_deacon_reaches_the_next_turn() {
    let dir = TempDir::new().unwrap();
    let home = dir.path().to_path_buf();
    write_config(&home, "openrouter", "z-ai/glm");
    let cfg = load_config(&home).unwrap();
    let factory: regent_deacon::ProviderFactory = Arc::new(|model: &str| {
        Arc::new(EchoModelProvider {
            name: model.to_owned(),
        })
    });
    let sm = make_manager_with_factory(&dir, "openrouter/z-ai/glm", factory);
    let reloads = Arc::new(AtomicUsize::new(0));
    let reload: ConfigReload = {
        let reloads = Arc::clone(&reloads);
        Arc::new(move |_| {
            reloads.fetch_add(1, Ordering::SeqCst);
        })
    };
    let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
    let dispatcher = Arc::new(
        Dispatcher::new(Arc::clone(&sm), tx)
            .with_config(cfg)
            .with_reload(reload)
            .with_config_file(home.clone()),
    );
    dispatcher.follow_on_turns();

    let sid = sm.create_session().await.unwrap();
    assert_eq!(
        sm.run_turn(&sid, "hi").await.unwrap(),
        "openrouter/z-ai/glm"
    );
    assert_eq!(reloads.load(Ordering::SeqCst), 0, "nothing changed on disk");

    write_config(&home, "nvidia", "nvidia/nemotron-x");
    assert_eq!(
        sm.run_turn(&sid, "again").await.unwrap(),
        "nvidia/nvidia/nemotron-x"
    );
    assert_eq!(reloads.load(Ordering::SeqCst), 1, "the reload hook ran");
    assert_eq!(sm.model(), "nvidia/nvidia/nemotron-x", "model.get names it");

    sm.run_turn(&sid, "third").await.unwrap();
    assert_eq!(
        reloads.load(Ordering::SeqCst),
        1,
        "no re-read while it stays put"
    );
}

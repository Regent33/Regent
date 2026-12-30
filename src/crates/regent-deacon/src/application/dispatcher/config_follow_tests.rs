//! config.yaml saved by another process, against this process's own writes:
//! the routing reloads before the model moves (critic M1), and a write made
//! here while a follow runs is never reverted by it (critic M2).

use super::super::config_ops::set_config_path;
use super::super::{ConfigReload, Dispatcher};
use crate::application::session_manager::SessionManager;
use crate::infra::config_loader::load_config;
use serde_json::json;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::{Duration, SystemTime};

fn manager(dir: &Path, model: &str) -> Arc<SessionManager> {
    let store = Arc::new(regent_store::Store::open(&dir.join("state.db")).unwrap());
    let graph = Arc::new(regent_graph::GraphMemory::new(Arc::clone(&store)));
    let skills = Arc::new(regent_skills::SkillLibrary::new(Arc::new(
        regent_skills::FsSkillRepository::new(dir.join("skills")).unwrap(),
    )));
    let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
    Arc::new(SessionManager::new(
        Arc::new(|_model: &str| unreachable!("no turn runs here")),
        model,
        store,
        graph,
        skills,
        dir.to_path_buf(),
        regent_agent::AgentConfig::default(),
        crate::domain::config::ToolsConfig::default(),
        tx,
    ))
}

fn yaml(model: &str) -> String {
    format!(
        "_config_version: 1\nproviders:\n  or:\n    kind: openrouter\n    api_key_env: K\n    models: [a, b, c]\nagents_defaults:\n  primary: {{ provider: or, model: {model} }}\n"
    )
}

/// Another process saved `model`, at an mtime this one has not seen.
fn foreign_save(home: &Path, model: &str) {
    let file = home.join("config.yaml");
    std::fs::write(&file, yaml(model)).unwrap();
    let handle = std::fs::File::options().write(true).open(&file).unwrap();
    handle
        .set_modified(SystemTime::now() + Duration::from_secs(5))
        .unwrap();
}

/// A dispatcher following `home`, whose routing reload runs `hook`.
fn dispatcher(
    home: &Path,
    sm: Arc<SessionManager>,
    hook: impl Fn(Arc<Dispatcher>) + Send + Sync + 'static,
) -> Arc<Dispatcher> {
    let slot: Arc<OnceLock<Weak<Dispatcher>>> = Arc::default();
    let reload: ConfigReload = {
        let slot = Arc::clone(&slot);
        Arc::new(move |_| {
            if let Some(d) = slot.get().and_then(Weak::upgrade) {
                hook(d);
            }
        })
    };
    let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
    let d = Dispatcher::new(sm, tx)
        .with_config(load_config(home).unwrap())
        .with_reload(reload)
        .with_config_file(home.to_path_buf());
    let d = Arc::new(d);
    slot.set(Arc::downgrade(&d)).unwrap();
    d
}

#[test]
fn a_followed_switch_reloads_the_routing_before_it_moves_the_model() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    std::fs::write(home.join("config.yaml"), yaml("a")).unwrap();
    let sm = manager(home, "or/a");
    let seen = Arc::new(Mutex::new(Vec::new()));
    let hook = {
        let (seen, sm) = (Arc::clone(&seen), Arc::clone(&sm));
        move |_| seen.lock().unwrap().push(sm.model())
    };
    let d = dispatcher(home, Arc::clone(&sm), hook);
    foreign_save(home, "b");
    d.follow_config_file();
    let at_reload = seen.lock().unwrap().clone();
    assert_eq!(
        at_reload,
        ["or/a"],
        "the model moved before the routing did"
    );
    assert_eq!(sm.model(), "or/b");
}

#[test]
fn a_write_here_during_a_follow_is_never_reverted() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().to_path_buf();
    std::fs::write(home.join("config.yaml"), yaml("a")).unwrap();
    let writer = Arc::new(Mutex::new(None));
    let started = AtomicBool::new(false);
    let hook = {
        let (home, writer) = (home.clone(), Arc::clone(&writer));
        move |d: Arc<Dispatcher>| {
            if started.swap(true, Ordering::SeqCst) {
                return;
            }
            // This process's own config.set lands while the follow applies.
            let (done, finished) = std::sync::mpsc::channel();
            let home = home.clone();
            *writer.lock().unwrap() = Some(std::thread::spawn(move || {
                let pick = json!({"provider": "or", "model": "c"});
                let (_, cfg) = set_config_path(&home, "agents_defaults.primary", &pick).unwrap();
                d.apply_config(cfg);
                let _ = done.send(());
            }));
            let _ = finished.recv_timeout(Duration::from_millis(500));
        }
    };
    let d = dispatcher(&home, manager(&home, "or/a"), hook);
    foreign_save(&home, "b");
    d.follow_config_file();
    let handle = writer.lock().unwrap().take().unwrap();
    handle.join().unwrap();
    d.follow_config_file();
    let primary = d
        .config_snapshot()
        .unwrap()
        .agents_defaults
        .primary
        .unwrap();
    assert_eq!(
        primary.model, "c",
        "the follow reverted the write made here"
    );
}

/// The voice server set the call's model at each start. It was saved as the
/// main one, and the next change of any setting took it away again: calls and
/// chat both jumped between two models (2026-12-26).
#[tokio::test]
async fn a_model_for_this_program_only_is_not_saved_and_stays() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    std::fs::write(home.join("config.yaml"), yaml("a")).unwrap();
    let sm = manager(home, "or/a");
    let d = dispatcher(home, Arc::clone(&sm), |_| {});
    let set = |params| {
        serde_json::from_value(
            json!({"jsonrpc": "2.0", "id": 1, "method": "model.set", "params": params}),
        )
        .unwrap()
    };
    d.model_set(set(json!({"model": "or/c", "save": false})));
    assert_eq!(sm.model(), "or/c");
    let saved = load_config(home).unwrap().agents_defaults.primary.unwrap();
    assert_eq!(saved.model, "a");
    foreign_save(home, "b");
    d.follow_config_file();
    assert_eq!(sm.model(), "or/c", "the main model is another matter");
    let main = d.config_snapshot().unwrap().agents_defaults.primary;
    assert_eq!(main.unwrap().model, "b", "but it did follow");
}

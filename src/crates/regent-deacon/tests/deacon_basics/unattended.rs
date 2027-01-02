//! Work nobody watches (scheduled jobs, agents on the board) runs on the model
//! and the switches of the moment. Both used to keep what Regent started with:
//! a key added during setup never reached a scheduled job until a restart.

use crate::helpers::{ScriptedProvider, make_session_manager, make_session_manager_with_tools};
use crate::routing::{EchoModelProvider, make_manager_with_factory};
use regent_cron::{CronJob, JobRunner, Schedule};
use regent_deacon::{
    DeaconConfig, ScheduledJobs, SessionManager, Takes, ToolsConfig, spawn_board_dispatcher,
};
use regent_kernel::{ChatMessage, Role, ToolCall};
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, ProviderError};
use regent_store::Store;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;
use tokio::sync::watch;

fn manager(dir: &TempDir) -> (Arc<SessionManager>, Arc<Store>) {
    let factory: regent_deacon::ProviderFactory = Arc::new(|model: &str| {
        Arc::new(EchoModelProvider {
            name: model.to_owned(),
        })
    });
    let sessions = make_manager_with_factory(dir, "m-one", factory);
    let store = Store::open(&dir.path().join("state.db")).unwrap();
    (sessions, Arc::new(store))
}

fn daily(name: &str, prompt: &str) -> CronJob {
    CronJob::new(name, Schedule::parse("daily 09:00").unwrap(), prompt, 0.0).unwrap()
}

#[tokio::test]
async fn a_scheduled_job_runs_on_the_model_chosen_since() {
    let dir = TempDir::new().unwrap();
    let (sessions, _) = manager(&dir);
    let jobs = ScheduledJobs(Arc::clone(&sessions));
    let job = daily("news", "What is new?");
    assert_eq!(jobs.run(&job).await.unwrap(), "m-one");
    sessions.set_model("m-two");
    assert_eq!(jobs.run(&job).await.unwrap(), "m-two");
}

/// A model that deletes the board task `task` if there is one, then says
/// "Tidied up.". It keeps what it was given: the names of its tools, and the
/// last result.
struct Tidier {
    task: Option<&'static str>,
    seen: Mutex<(Vec<String>, String)>,
}

impl Tidier {
    fn new(task: Option<&'static str>) -> Arc<Self> {
        let seen = Mutex::default();
        Arc::new(Self { task, seen })
    }
}

#[async_trait::async_trait]
impl ChatProvider for Tidier {
    async fn complete(&self, request: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        let last = request.messages.last().unwrap();
        let mut reply = ScriptedProvider::text_reply("Tidied up.");
        let mut seen = self.seen.lock().unwrap();
        seen.0 = request.tools.iter().map(|t| t.name.clone()).collect();
        if last.role == Role::Tool {
            seen.1 = last.content.clone().unwrap_or_default();
        } else if let Some(task) = self.task {
            let call = ToolCall {
                id: "c1".into(),
                name: "kanban".into(),
                arguments: serde_json::json!({ "action": "remove", "id": task }).to_string(),
            };
            reply.message = ChatMessage::assistant(None, vec![call]);
        }
        Ok(reply)
    }

    fn model(&self) -> &str {
        "tidier"
    }
}

/// Owner, 2026-12-26: "can you schedule a task and all types of task without
/// permission issues?" Every scheduled job was refused what asks for
/// permission, in Auto mode too.
#[tokio::test]
async fn in_auto_mode_a_scheduled_job_may_do_what_a_chat_may() {
    for auto_approve in [true, false] {
        let dir = TempDir::new().unwrap();
        let tools = ToolsConfig {
            auto_approve,
            ..ToolsConfig::default()
        };
        let model = Tidier::new(Some("t1"));
        let (sessions, _rx) = make_session_manager_with_tools(&dir, model.clone(), tools.clone());
        sessions.set_asking(&tools);
        let store = Store::open(&dir.path().join("state.db")).unwrap();
        store.ensure_board("default").unwrap();
        store.create_task("t1", "default", "Old one", "").unwrap();
        let job = daily("tidy", "Delete the old task");
        let answer = ScheduledJobs(sessions).run(&job).await.unwrap();
        assert_eq!(answer, "Tidied up.");
        let result = model.seen.lock().unwrap().1.clone();
        let left = store.list_tasks("default", None).unwrap().len();
        assert_eq!(
            left == 0,
            auto_approve,
            "Auto mode {auto_approve}: {result}"
        );
    }
}

#[tokio::test]
async fn a_scheduled_job_has_the_tools_of_a_chat_and_a_mark_of_its_own() {
    let dir = TempDir::new().unwrap();
    let model = Tidier::new(None);
    let (sessions, mut events) = make_session_manager(&dir, model.clone());
    let job = daily("mail", "Read my mail");
    ScheduledJobs(sessions).run(&job).await.unwrap();
    let tools = model.seen.lock().unwrap().0.clone();
    let has = |name: &str| tools.iter().any(|t| t == name);
    // What a job lacked, and what it must not have: a job of its own whose
    // result nobody would hear, and a question for nobody.
    // His own mouse and keyboard are there on Windows only, so far, and where
    // they are switched on, as the App and the terminal do.
    let switched_on = std::env::var("REGENT_COMPUTER_USE").is_ok_and(|on| on == "1");
    let hands = if cfg!(windows) && switched_on {
        "computer_use"
    } else {
        "open_url"
    };
    for name in [hands, "kanban", "load_tools"] {
        assert!(has(name), "{name} in {tools:?}");
    }
    assert!(!has("background_task") && !has("ask_user"), "{tools:?}");
    let born = std::iter::from_fn(|| events.try_recv().ok());
    let born: Vec<_> = born.filter(|l| l.contains("session.created")).collect();
    assert!(born[0].contains(r#""source":"cron""#), "{born:?}");
}

#[tokio::test]
async fn agents_take_board_tasks_only_while_the_switch_is_on() {
    let dir = TempDir::new().unwrap();
    let (sessions, store) = manager(&dir);
    let mut cfg = DeaconConfig::default();
    cfg.board.tick_interval_secs = 1;
    let config = watch::Sender::new(Arc::new(cfg.clone()));
    let cwd = dir.path().to_path_buf();
    let watched = config.subscribe();
    spawn_board_dispatcher(Arc::clone(&store), sessions, cwd, watched, Takes::Due);

    store.ensure_board("default").unwrap();
    store.create_task("t1", "default", "Tidy up", "").unwrap();
    store.assign_task("t1", "regent").unwrap();
    // One that nobody has is the owner's own to-do.
    store
        .create_task("mine", "default", "Return the shoes", "")
        .unwrap();
    let waits = |id: &str| {
        let waiting = store.list_tasks("default", Some("todo")).unwrap();
        waiting.iter().any(|task| task.id == id)
    };
    tokio::time::sleep(Duration::from_millis(1_300)).await;
    assert!(waits("t1"), "off is the default, and off means off");

    cfg.board.enabled = true;
    config.send_replace(Arc::new(cfg.clone()));
    for _ in 0..100 {
        if !waits("t1") {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let done = store.list_tasks("default", Some("in_review")).unwrap();
    assert_eq!(done.len(), 1, "done, and waiting for a person's review");
    assert!(waits("mine"));

    cfg.board.enabled = false;
    config.send_replace(Arc::new(cfg));
    tokio::time::sleep(Duration::from_millis(1_300)).await;
    store.create_task("t2", "default", "One more", "").unwrap();
    store.assign_task("t2", "regent").unwrap();
    tokio::time::sleep(Duration::from_millis(1_500)).await;
    assert!(waits("t2"), "switched off again, no restart needed");
}

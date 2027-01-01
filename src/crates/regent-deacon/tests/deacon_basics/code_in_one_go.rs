//! A coding task from a chat runs in one session (ADR-057). It used to read the
//! project twice, once for a plan nobody was shown, and each of its sessions
//! was gone through for things to remember: nine requests for a one-line change.

use crate::helpers::{ScriptedProvider, make_session_manager, make_session_manager_with_tools};
use crate::worker_rig::tool;
use async_trait::async_trait;
use regent_deacon::application::code_task_tool::CodeTaskTool;
use regent_deacon::application::session_manager::CodeRun;
use regent_kernel::Role;
use regent_providers::{ChatProvider, ChatRequest, ChatResponse, ProviderError};
use regent_tools::{DenyAll, ToolContext, ToolExecutor};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

/// Says "done" to everything and keeps what it was asked.
#[derive(Default)]
struct Agreeable(Mutex<Vec<ChatRequest>>);

#[async_trait]
impl ChatProvider for Agreeable {
    async fn complete(&self, req: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        self.0.lock().unwrap().push(req.clone());
        Ok(ScriptedProvider::text_reply("done"))
    }

    fn model(&self) -> &str {
        "agreeable"
    }
}

impl Agreeable {
    fn tools(&self, request: usize) -> Vec<String> {
        let asked = self.0.lock().unwrap();
        let tools = asked[request].tools.iter();
        tools.map(|tool| tool.name.clone()).collect()
    }
}

/// What the user's side said last: the first look at the files comes behind it.
fn from_the_user(request: &ChatRequest) -> String {
    let mut said = request.messages.iter().rev();
    let said = said.find(|message| message.role == Role::User);
    said.and_then(|message| message.content.clone()).unwrap()
}

/// The next message in the same chat: the session that read the project does it.
/// A new one read all of it again, for half of the price (benchmark, 2026-12-29).
#[tokio::test]
async fn the_next_task_of_a_chat_goes_on_where_the_last_one_ended() {
    let (dir, model) = (TempDir::new().unwrap(), Arc::<Agreeable>::default());
    let other = TempDir::new().unwrap();
    let (sm, _rx) = make_session_manager(&dir, Arc::clone(&model) as _);
    sm.install_admin(regent_deacon::AdminDeps::default());
    let tool = CodeTaskTool::new(Arc::downgrade(&sm), Arc::default());
    for (task, folder) in [("one", &dir), ("two", &dir), ("three", &other)] {
        let ctx = ToolContext::new(folder.path().to_path_buf(), Arc::new(DenyAll));
        tool.execute(json!({ "task": task }), &ctx).await.unwrap();
    }
    let asked = model.0.lock().unwrap();
    let said = |request: usize| format!("{:?}", asked[request].messages);
    assert!(said(1).contains("Task: one") && said(1).contains("Task: two"));
    assert_eq!(
        asked[1].system, asked[0].system,
        "the provider knows it already"
    );
    let third = said(2);
    assert!(
        third.contains("Task: three") && !third.contains("Task: one"),
        "another project"
    );
}

/// It ran for half an hour and the board was empty (owner, 2026-12-30).
#[tokio::test]
async fn a_task_stands_on_the_board_while_it_is_worked_on() {
    let (dir, model) = (TempDir::new().unwrap(), Arc::<Agreeable>::default());
    let (sm, _rx) = make_session_manager(&dir, Arc::clone(&model) as _);
    sm.install_admin(regent_deacon::AdminDeps::default());
    let chat = sm.create_session().await.unwrap();
    let tool = CodeTaskTool::new(Arc::downgrade(&sm), Arc::new(chat.to_string().into()));
    let ctx = ToolContext::new(dir.path().to_path_buf(), Arc::new(DenyAll));
    for task in ["Fold the list\nand keep it folded", "Then the menu"] {
        tool.execute(json!({ "task": task }), &ctx).await.unwrap();
    }
    let cards = sm.kanban_list(None).unwrap();
    assert_eq!(cards.len(), 1, "one card for what one message asked for");
    assert_eq!(cards[0].title, "Fold the list");
    assert_eq!(cards[0].status, "in_progress");
    sm.run_turn(&chat, "go on").await.unwrap();
    let card = &sm.kanban_list(None).unwrap()[0];
    assert_eq!(card.status, "done");
    assert_eq!(card.result.as_deref(), Some("done"), "what the chat said");
}

/// Nobody writes to a job, and the tool tells the model that the user's message
/// goes along: the coder got "check each option" and nothing else. "I need the
/// specific change", it said (a real job, 2026-12-31).
#[tokio::test]
async fn what_a_job_was_given_goes_along_and_needs_no_second_card() {
    let (dir, model) = (TempDir::new().unwrap(), Arc::<Agreeable>::default());
    let (sm, _rx) = make_session_manager(&dir, Arc::clone(&model) as _);
    sm.install_admin(regent_deacon::AdminDeps::default());
    let worker = sm.create_session().await.unwrap();
    let limits = regent_jobs::JobLimits {
        max_attempts: 1,
        timeout_secs: None,
    };
    let (jobs, given) = (sm.jobs(), "print the table in table.py");
    let (job, _) = jobs.claim("background", "table", given, limits).unwrap();
    jobs.start(&job, None).unwrap();
    jobs.attach_session(&job, worker.as_str());

    let chat = Arc::new(worker.to_string().into());
    let tool = CodeTaskTool::new(Arc::downgrade(&sm), chat);
    let ctx = ToolContext::new(dir.path().to_path_buf(), Arc::new(DenyAll));
    let part = json!({ "task": "check each option" });
    tool.execute(part.clone(), &ctx).await.unwrap();
    // Said while it works: that adds to the task, and doesn't take its place.
    ctx.outside().owner_said("in Kelvin too");
    tool.execute(part, &ctx).await.unwrap();

    let asked = model.0.lock().unwrap();
    let (first, second) = (from_the_user(&asked[0]), from_the_user(&asked[1]));
    assert!(first.contains(given), "{first}");
    assert!(first.contains("check each option"), "{first}");
    assert!(second.contains(given), "{second}");
    assert!(second.contains("in Kelvin too"), "{second}");
    assert!(sm.kanban_list(None).unwrap().is_empty(), "it has its own");
}

/// A big task was left half done after 90 steps, and its red tests took all of
/// it away (found 2027-01-01).
#[tokio::test]
async fn it_goes_on_when_the_steps_of_a_turn_are_used_up() {
    let dir = TempDir::new().unwrap();
    let steps = regent_agent::AgentConfig::default().max_iterations;
    let note = |n| json!({ "path": format!("note{n}.md"), "content": "x" });
    let mut script: Vec<_> = (0..steps).map(|n| tool("write_file", &note(n))).collect();
    script.extend(["half of it", "all of it"].map(ScriptedProvider::text_reply));
    let auto = regent_deacon::ToolsConfig {
        auto_approve: true,
        ..Default::default()
    };
    let model = ScriptedProvider::with(script);
    let (sm, _rx) = make_session_manager_with_tools(&dir, model, auto);
    let here = Some(dir.path().to_path_buf());
    let done = sm.code_start("a lot", CodeRun::Plan("P"), None, &[], here, None);
    assert_eq!(done.await.unwrap().report, "all of it");
}

async fn hand_over(dir: &TempDir, model: &Arc<Agreeable>) -> Value {
    let (sm, _rx) = make_session_manager(dir, Arc::clone(model) as _);
    sm.install_admin(regent_deacon::AdminDeps::default());
    let tool = CodeTaskTool::new(Arc::downgrade(&sm), Arc::default());
    let ctx = ToolContext::new(dir.path().to_path_buf(), Arc::new(DenyAll));
    let task = json!({"task": "make the greeting say hello"});
    let said = tool.execute(task, &ctx).await.unwrap();
    // The engine closes: what is left to learn from is gone through now.
    sm.drain().await;
    serde_json::from_str(&said).unwrap()
}

#[tokio::test]
async fn a_handed_over_task_is_one_request_when_the_model_needs_one() {
    let (dir, model) = (TempDir::new().unwrap(), Arc::<Agreeable>::default());
    let said = hand_over(&dir, &model).await;
    assert_eq!(said["report"], "done", "{said}");
    let asked = model.0.lock().unwrap();
    let all: Vec<_> = asked.iter().map(from_the_user).collect();
    assert_eq!(all.len(), 1, "no plan and no review of its own: {all:#?}");
    assert!(all[0].contains("make the greeting say hello"));
}

/// Its tools come with every request: only those that work on a project.
#[tokio::test]
async fn it_starts_with_the_tools_of_the_trade() {
    let (dir, model) = (TempDir::new().unwrap(), Arc::<Agreeable>::default());
    hand_over(&dir, &model).await;
    let tools = model.tools(0);
    for needed in [
        "read_file",
        "write_file",
        "file_edit",
        "apply_patch",
        "glob",
        "search_files",
        "terminal",
        "todo_write",
        "load_tools",
    ] {
        assert!(tools.contains(&needed.to_owned()), "{needed}: {tools:?}");
    }
    for idle in [
        "kanban",
        "play",
        "open_url",
        "camera_capture",
        "session_list",
    ] {
        assert!(!tools.contains(&idle.to_owned()), "{idle}: {tools:?}");
    }
}

/// Nor the list of Regent's own commands; his values stay (ADR-028).
#[tokio::test]
async fn it_is_told_who_he_is_but_not_what_the_owner_can_type() {
    let (dir, model) = (TempDir::new().unwrap(), Arc::<Agreeable>::default());
    hand_over(&dir, &model).await;
    let told = model.0.lock().unwrap()[0].system.clone();
    assert!(told.contains("## Your constitution"));
    assert!(!told.contains("## Your commands"));
    assert!(told.contains(regent_agent::CODING_PROMPT));
}

/// `regent code` shows a plan and waits for a yes, so it keeps both steps; what
/// the user wrote is in the second one, and only that is learned from.
#[tokio::test]
async fn a_plan_the_user_saw_is_still_followed() {
    let (dir, model) = (TempDir::new().unwrap(), Arc::<Agreeable>::default());
    let (sm, _rx) = make_session_manager(&dir, Arc::clone(&model) as _);
    let here = || Some(dir.path().to_path_buf());
    let (_, plan) = sm.code_plan("greet", None, here(), None).await.unwrap();
    sm.code_start("greet", CodeRun::Plan(&plan), None, &[], here(), None)
        .await
        .unwrap();
    sm.drain().await;
    let asked = model.0.lock().unwrap();
    let reviews = |r: &&ChatRequest| r.system.contains("You are the background reviewer");
    assert_eq!(asked.iter().filter(reviews).count(), 1);
    assert!(from_the_user(&asked[1]).contains("Approved plan:\ndone"));
}

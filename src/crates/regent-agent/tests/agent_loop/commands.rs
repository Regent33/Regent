//! A command that needs no model: the tool runs at once, and the history reads
//! as if Regent had answered the usual way.

use crate::helpers::{ScriptedProvider, call, text_response, tool_call_response};
use async_trait::async_trait;
use regent_agent::{Agent, AgentConfig};
use regent_kernel::{RegentError, Role, ToolDefinition};
use regent_store::Store;
use regent_tools::{
    AllowAll, ApprovalDecision, ApprovalHandler, DenyAll, ToolCatalog, ToolContext, ToolExecutor,
};
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Counts its runs, and fails when told to.
struct Hand(Arc<AtomicUsize>);

#[async_trait]
impl ToolExecutor for Hand {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        if args.get("final").is_some() {
            let asked = ctx.approval.request_final("hand", "send it", "").await;
            if asked.denied() {
                return Ok(json!({"error": "denied"}).to_string());
            }
        }
        Ok(match (args.get("fail"), args.get("end")) {
            (Some(_), _) => json!({"error": "paused: the user is using the mouse"}),
            (_, Some(_)) => json!({"ok": true, "said": "Nothing moved."}),
            _ => json!({"ok": true, "action": "scroll down"}),
        }
        .to_string())
    }
}

struct Rig {
    agent: Agent,
    store: Arc<Store>,
    ran: Arc<AtomicUsize>,
    _dir: tempfile::TempDir,
}

fn rig(approval: Arc<dyn ApprovalHandler>, replies: Vec<regent_providers::ChatResponse>) -> Rig {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open(&dir.path().join("state.db")).unwrap());
    let ran = Arc::new(AtomicUsize::new(0));
    let mut catalog = ToolCatalog::new();
    let definition = ToolDefinition {
        name: "hand".into(),
        description: "hand".into(),
        parameters: json!({"type": "object"}),
        toolset: "test".into(),
    };
    let hand = Arc::new(Hand(Arc::clone(&ran)));
    catalog.register(definition, hand).unwrap();
    let agent = Agent::new(
        ScriptedProvider::scripted(replies),
        Arc::new(catalog),
        Arc::clone(&store),
        ToolContext::new(std::env::temp_dir(), approval),
        "system",
        AgentConfig::default(),
    )
    .unwrap();
    Rig {
        agent,
        store,
        ran,
        _dir: dir,
    }
}

fn roles(rig: &Rig) -> Vec<Role> {
    let rows = rig.store.get_conversation(rig.agent.session_id()).unwrap();
    rows.iter().map(|row| row.message.role).collect()
}

#[tokio::test]
async fn a_command_runs_without_the_model_and_is_remembered() {
    // The one scripted answer is for the question after it.
    let mut rig = rig(
        Arc::new(AllowAll),
        vec![text_response("You asked me to scroll.")],
    );
    let done = rig
        .agent
        .run_command(
            "Scroll down.",
            "hand",
            &json!({"way": "down"}),
            "Scrolled down.",
        )
        .await;
    assert_eq!(done.as_deref(), Some("Scrolled down."));
    assert_eq!(rig.ran.load(Ordering::SeqCst), 1);
    assert_eq!(
        roles(&rig),
        [Role::User, Role::Assistant, Role::Tool, Role::Assistant]
    );
    let rows = rig.store.get_conversation(rig.agent.session_id()).unwrap();
    assert_eq!(rows[0].message.content.as_deref(), Some("Scroll down."));
    assert_eq!(rows[3].message.content.as_deref(), Some("Scrolled down."));

    let reply = rig.agent.run_turn("What did I just ask?").await.unwrap();
    assert_eq!(reply, "You asked me to scroll.");
}

#[tokio::test]
async fn a_command_that_failed_leaves_no_trace_so_the_model_can_answer() {
    let mut rig = rig(Arc::new(AllowAll), vec![]);
    let done = rig
        .agent
        .run_command("Scroll down.", "hand", &json!({"fail": 1}), "Done.")
        .await;
    assert_eq!(done, None);
    assert!(roles(&rig).is_empty());
    let unknown = rig
        .agent
        .run_command("Scroll down.", "foot", &json!({}), "Done.")
        .await;
    assert_eq!(unknown, None, "a tool this session lacks");
}

#[tokio::test]
async fn a_command_never_runs_where_someone_would_be_asked() {
    let mut rig = rig(Arc::new(DenyAll), vec![]);
    let done = rig
        .agent
        .run_command("Scroll down.", "hand", &json!({}), "Done.")
        .await;
    assert_eq!(done, None);
    assert_eq!(rig.ran.load(Ordering::SeqCst), 0);
}

/// The owner is asked only before what can't be undone, Auto mode on or off.
struct Careful(bool);

#[async_trait]
impl ApprovalHandler for Careful {
    async fn request(&self, _: &str, _: &str, _: &str) -> ApprovalDecision {
        match self.0 {
            true => ApprovalDecision::Approve,
            false => panic!("a card would show where none can"),
        }
    }
    async fn request_final(&self, _: &str, _: &str, _: &str) -> ApprovalDecision {
        panic!("a card would show where none can")
    }
    fn asks_only_before_final(&self) -> bool {
        true
    }
    fn approves_alone(&self) -> bool {
        self.0
    }
}

#[tokio::test]
async fn what_can_not_be_undone_is_left_to_a_turn_that_can_ask() {
    for auto in [true, false] {
        let mut rig = rig(Arc::new(Careful(auto)), vec![]);
        let mut run = async |args: Value| {
            let done = rig.agent.run_command("Press it.", "hand", &args, "Done.");
            done.await
        };
        assert_eq!(run(json!({"final": 1})).await, None);
        assert_eq!(run(json!({})).await.as_deref(), Some("Done."));
    }
}

#[tokio::test]
async fn it_says_what_really_came_of_it() {
    let mut rig = rig(Arc::new(AllowAll), vec![]);
    let args = json!({"end": 1});
    let said = rig
        .agent
        .run_command("Scroll down.", "hand", &args, "Scrolled down.");
    assert_eq!(said.await.as_deref(), Some("Nothing moved."));
    let rows = rig.store.get_conversation(rig.agent.session_id()).unwrap();
    assert_eq!(rows[3].message.content.as_deref(), Some("Nothing moved."));
}

/// "Undo" and "zoom in" may be about what Regent just did or drew.
#[tokio::test]
async fn it_knows_when_the_last_answer_did_something() {
    let mut rig = rig(
        Arc::new(AllowAll),
        vec![
            text_response("Here.\n```present\n{}\n```"),
            text_response("Sure."),
            tool_call_response(vec![call("c1", "hand", json!({}))]),
            text_response("Moved it."),
            text_response("Any time."),
        ],
    );
    assert!(!rig.agent.just_did_something());
    for (words, did) in [
        ("Draw it", true),
        ("Thanks", false),
        ("Move the file", true),
        ("Thank you", false),
    ] {
        rig.agent.run_turn(words).await.unwrap();
        assert_eq!(rig.agent.just_did_something(), did, "{words}");
    }
}

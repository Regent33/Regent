//! Unit tests for `tool` (extracted for the file-size rule; same
//! module tree via #[path] — `use super::*` still sees the parent).

use super::*;
use regent_kernel::ToolDefinition;
use tokio_util::sync::CancellationToken;

struct NoProvider; // `child_catalog` never calls the model
#[async_trait]
impl ChatProvider for NoProvider {
    async fn complete(
        &self,
        _request: &regent_providers::ChatRequest,
    ) -> Result<regent_providers::ChatResponse, regent_providers::ProviderError> {
        unreachable!("child_catalog does not run the agent")
    }
    fn model(&self) -> &str {
        "none"
    }
}

struct Noop;
#[async_trait]
impl ToolExecutor for Noop {
    async fn execute(&self, _args: Value, _ctx: &ToolContext) -> Result<String, RegentError> {
        Ok("{}".into())
    }
}

fn tool_at(depth: usize, max_depth: usize) -> DelegateTool {
    let mut leaf = ToolCatalog::new();
    let def = ToolDefinition {
        name: "search".into(),
        description: "leaf tool".into(),
        parameters: json!({"type": "object"}),
        toolset: "leaf".into(),
    };
    leaf.register(def, Arc::new(Noop)).unwrap();
    DelegateTool {
        provider: Arc::new(NoProvider),
        store: Arc::new(Store::open_in_memory().unwrap()),
        leaf_catalog: Arc::new(leaf),
        config: DelegationConfig {
            max_depth,
            ..DelegationConfig::default()
        },
        depth,
        spent: Spent::default(),
    }
}

fn has(catalog: &ToolCatalog, name: &str) -> bool {
    catalog.definitions().iter().any(|d| d.name == name)
}
#[test]
fn below_cap_children_can_delegate_one_more_level() {
    let child = tool_at(1, 2).child_catalog();
    assert!(has(&child, "search"), "leaf tools are preserved");
    assert!(has(&child, "delegate_task"), "below cap → child may nest");
}

#[test]
fn at_cap_children_get_leaf_only() {
    let grandchild = tool_at(2, 2).child_catalog();
    assert!(has(&grandchild, "search"), "leaf tools still present");
    assert!(
        !has(&grandchild, "delegate_task"),
        "at cap → recursion stops"
    );
}

/// A worker carried every tool there is with each request (2026-12-28).
#[tokio::test]
async fn a_worker_starts_with_what_work_begins_with_and_loads_the_rest_for_itself() {
    let mut tool = tool_at(1, 2);
    let mut leaf = ToolCatalog::new();
    let rare = (0..9).map(|n| format!("rare_{n}"));
    for name in ["read_file", "terminal"]
        .map(String::from)
        .into_iter()
        .chain(rare)
    {
        let def = ToolDefinition {
            name,
            description: "leaf tool".into(),
            parameters: json!({"type": "object"}),
            toolset: "leaf".into(),
        };
        leaf.register(def, Arc::new(Noop)).unwrap();
    }
    tool.leaf_catalog = Arc::new(leaf);
    let (one, other) = (tool.child_catalog(), tool.child_catalog());
    for name in ["read_file", "terminal", "delegate_task", "load_tools"] {
        assert!(has(&one, name), "{name}");
    }
    assert!(!has(&one, "rare_3"));

    let ctx = ToolContext::new(std::env::temp_dir(), Arc::new(DenyAll));
    one.dispatch("load_tools", r#"{"names": ["rare_3"]}"#, &ctx)
        .await;
    assert!(has(&one, "rare_3"), "loaded");
    assert!(!has(&other, "rare_3"), "but not for the worker beside it");
}

#[test]
fn max_depth_one_reproduces_leaf_only_behavior() {
    assert!(!has(&tool_at(1, 1).child_catalog(), "delegate_task"));
}

struct DenyAll;
#[async_trait]
impl regent_tools::ApprovalHandler for DenyAll {
    async fn request(
        &self,
        _tool: &str,
        _subject: &str,
        _why: &str,
    ) -> regent_tools::ApprovalDecision {
        regent_tools::ApprovalDecision::Deny
    }
}

/// `interrupt_subagent`: pressing stop must reach the children, not just the
/// parent's loop.
///
/// Delegation is synchronous and each child is a whole agent with its own
/// 50-iteration budget, so before this the user's stop was observed only after
/// the entire fan-out finished — minutes of model calls already paid for.
/// `Agent::new` now ADOPTS a token already on the context instead of minting a
/// fresh one, which links parent to child without the delegation code knowing
/// tokens exist.
///
/// `NoProvider::complete` is `unreachable!`, so this test fails loudly — by
/// panic, not by assertion — if a child reaches the model after the stop.
#[tokio::test]
async fn a_cancelled_parent_stops_its_children_before_they_call_the_model() {
    let tool = tool_at(1, 2);
    let cancel = CancellationToken::new();
    cancel.cancel(); // the user pressed stop
    let ctx = ToolContext::new(std::env::temp_dir(), Arc::new(DenyAll)).with_cancel(cancel);

    let out = tool
        .execute(json!({"tasks": ["one", "two"]}), &ctx)
        .await
        .unwrap();
    let parsed: Value = serde_json::from_str(&out).unwrap();
    let results = parsed["results"].as_array().unwrap();
    assert_eq!(results.len(), 2, "order-preserving fan-out is unchanged");
    for result in results {
        assert_eq!(
            result["status"], "failed",
            "a child of a stopped parent must not run: {result}"
        );
    }
}

#[test]
fn each_task_gets_the_model_it_was_asked_for_on() {
    let of = |args: Value| {
        let all = work(&args).into_iter();
        all.map(|(task, model)| format!("{task}:{}", model.unwrap_or_default()))
            .collect::<Vec<_>>()
    };
    assert_eq!(of(json!({"goal": "a"})), ["a:"]);
    assert_eq!(of(json!({"tasks": ["a", "b"]})), ["a:", "b:"]);
    let two = json!({"tasks": ["a", "b", "c"], "models": ["x/1", "", "y/2"]});
    assert_eq!(of(two), ["a:x/1", "b:", "c:y/2"]);
    assert_eq!(
        of(json!({"tasks": ["a", "b"], "models": ["x/1"]})),
        ["a:x/1", "b:x/1"]
    );
    assert_eq!(
        of(json!({"goal": "a", "models": ["x/1", "y/2"]})),
        ["a:x/1", "a:y/2"]
    );
    assert_eq!(
        of(json!({"tasks": ["", "b"], "models": ["x/1", "y/2"]})),
        ["b:y/2"]
    );
    assert!(of(json!({"models": ["x/1"]})).is_empty());
}

/// Says which model it is.
struct Says(String);
#[async_trait]
impl ChatProvider for Says {
    async fn complete(
        &self,
        _: &regent_providers::ChatRequest,
    ) -> Result<regent_providers::ChatResponse, regent_providers::ProviderError> {
        Ok(regent_providers::ChatResponse {
            message: regent_kernel::ChatMessage::assistant(
                Some(format!("I am {}", self.0)),
                vec![],
            ),
            usage: or_core::TokenUsage::default(),
            finish_reason: Some("stop".into()),
        })
    }
    fn model(&self) -> &str {
        &self.0
    }
}

/// "Make three subagents, one on GPT, one on Claude, one on GLM" (owner,
/// 2026-12-31): all three ran on the chat's own model.
#[tokio::test]
async fn helpers_run_on_the_models_they_were_asked_for_on() {
    let mut tool = tool_at(1, 1);
    tool.provider = Arc::new(Says("the chat's".into()));
    let ctx = ToolContext::new(std::env::temp_dir(), Arc::new(DenyAll));
    let args = json!({"tasks": ["a", "b"], "models": ["", "openrouter/glm"]});
    let run = async |tool: &DelegateTool| {
        let said = tool.execute(args.clone(), &ctx).await.unwrap();
        serde_json::from_str::<Value>(&said).unwrap()["results"].take()
    };
    // Nobody may choose there, such as in a chat platform's chat.
    let refused = run(&tool).await;
    assert_eq!(refused[0]["summary"], "I am the chat's");
    assert_eq!(refused[1]["status"], "failed");

    // The one that was asked for didn't answer, and another stood in.
    tool.config.named = Some(Arc::new(|_| Arc::new(Says("a stand-in".into()))));
    let done = run(&tool).await;
    assert_eq!(done[0]["summary"], "I am the chat's");
    assert_eq!(done[0].get("asked_for"), None);
    assert_eq!(done[1]["asked_for"], "openrouter/glm");
    assert_eq!(done[1]["answered_by"], "a stand-in");
}

//! Unit tests for `runner` (extracted for the file-size rule; same
//! module tree via #[path] — `use super::*` still sees the parent).

use super::*;
use regent_kernel::{ToolDefinition, constitution::with_constitution};
use regent_providers::{ChatRequest, ChatResponse, ProviderError};
use regent_store::{NewNote, NoteSource};
use serde_json::json;

struct NoProvider;
#[async_trait]
impl ChatProvider for NoProvider {
    async fn complete(&self, _req: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        unreachable!("resolve() never calls the model")
    }
    fn model(&self) -> &str {
        "none"
    }
}

/// A provider whose `model()` is a fixed tag — lets a test assert *which*
/// provider `resolve()` picked without calling the model.
struct Tagged(&'static str);
#[async_trait]
impl ChatProvider for Tagged {
    async fn complete(&self, _req: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        unreachable!("resolve() never calls the model")
    }
    fn model(&self) -> &str {
        self.0
    }
}

struct Noop;
#[async_trait]
impl regent_tools::ToolExecutor for Noop {
    async fn execute(
        &self,
        _a: serde_json::Value,
        _c: &ToolContext,
    ) -> Result<String, RegentError> {
        Ok("{}".into())
    }
}

fn def(name: &str) -> ToolDefinition {
    ToolDefinition {
        name: name.into(),
        description: "t".into(),
        parameters: json!({"type": "object"}),
        toolset: "core".into(),
    }
}

fn task(assignee: Option<&str>) -> KanbanTaskRow {
    KanbanTaskRow {
        id: "t1".into(),
        board: "default".into(),
        title: "do it".into(),
        description: String::new(),
        status: "in_progress".into(),
        assignee: assignee.map(ToOwned::to_owned),
        ..KanbanTaskRow::default()
    }
}

fn runner(store: Arc<Store>) -> AgentTaskRunner {
    let mut catalog = ToolCatalog::new();
    catalog.register(def("search"), Arc::new(Noop)).unwrap();
    catalog.register(def("write_file"), Arc::new(Noop)).unwrap();
    AgentTaskRunner::new(
        Arc::new(NoProvider),
        Arc::new(catalog),
        store,
        ToolContext::new(std::env::temp_dir(), Arc::new(regent_tools::DenyAll)),
        "default worker prompt",
    )
}

fn names(c: &ToolCatalog) -> Vec<String> {
    c.definitions().into_iter().map(|d| d.name).collect()
}

#[test]
fn unassigned_task_uses_default_prompt_and_full_catalog() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    let r = runner(Arc::clone(&store));
    let w = r.resolve(&task(None));
    assert_eq!(w.prompt, with_constitution("default worker prompt".into()));
    assert_eq!(names(&w.catalog).len(), 2);
}

#[test]
fn named_agent_overrides_prompt_and_restricts_tools() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    store
        .upsert_agent("researcher", "web", "You research.", None, Some("search"))
        .unwrap();
    let r = runner(Arc::clone(&store));
    let w = r.resolve(&task(Some("researcher")));
    assert_eq!(w.prompt, with_constitution(format!("You research.{BOARD}")));
    assert_eq!(
        names(&w.catalog),
        vec!["remember".to_owned(), "search".to_owned()],
        "its allow-list, and its own notebook"
    );
}

#[test]
fn named_agent_with_model_runs_on_the_resolved_provider() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    store
        .upsert_agent("fast", "quick", "Be quick.", Some("groq/llama"), None)
        .unwrap();
    // Resolver only knows the configured model; anything else ⇒ default.
    let resolver: ProviderResolver = Arc::new(|m: &str| {
        (m == "groq/llama").then(|| Arc::new(Tagged("groq-llama")) as Arc<dyn ChatProvider>)
    });
    let r = runner(Arc::clone(&store)).with_resolver(resolver);
    let w = r.resolve(&task(Some("fast")));
    assert_eq!(
        w.provider.model(),
        "groq-llama",
        "ran on its resolved provider"
    );
}

#[test]
fn named_agent_model_without_resolver_falls_back_to_default_provider() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    store
        .upsert_agent("fast", "quick", "Be quick.", Some("groq/llama"), None)
        .unwrap();
    let r = runner(Arc::clone(&store)); // no resolver attached
    let w = r.resolve(&task(Some("fast")));
    assert_eq!(
        w.provider.model(),
        "none",
        "default provider used (NoProvider)"
    );
}

#[test]
fn unknown_assignee_falls_back_to_default() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    let r = runner(Arc::clone(&store));
    let w = r.resolve(&task(Some("regent")));
    assert_eq!(w.prompt, with_constitution("default worker prompt".into()));
    assert_eq!(names(&w.catalog).len(), 2);
}

#[test]
fn the_values_layer_rides_every_board_prompt() {
    // The constitution is always on (ADR-028): a board worker gets it after
    // its own prompt whether it runs as the default worker or a named agent
    // with its own instructions, the same block a chat's persona carries.
    let store = Arc::new(Store::open_in_memory().unwrap());
    store.set_persona("constitution", "Be kind.").unwrap();
    store
        .upsert_agent("researcher", "web", "You research.", None, None)
        .unwrap();
    let r = runner(Arc::clone(&store));
    for (assignee, own) in [
        (None, "default worker prompt"),
        (Some("researcher"), "You research."),
    ] {
        let w = r.resolve(&task(assignee));
        let prompt = w.prompt;
        assert!(prompt.starts_with(own), "own prompt first: {prompt}");
        assert!(
            prompt.ends_with(&store.constitution_block()),
            "values layer last: {prompt}"
        );
        assert!(prompt.contains("Be kind."));
    }
}

/// ADR-054: what it remembers rides after its own instructions and before the
/// values, only its own, and never what still waits for the owner.
#[test]
fn an_agent_reads_its_own_notes_and_nobody_elses() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    for name in ["reader", "clerk"] {
        store
            .upsert_agent(name, "", "You read.", None, None)
            .unwrap();
    }
    let note = |agent: &str, content: &str, outside: Option<&str>| NewNote {
        agent: agent.into(),
        content: content.into(),
        source: NoteSource::Task,
        about: None,
        outside: outside.map(ToOwned::to_owned),
    };
    store
        .add_agent_note(&note("reader", "Prices end in .50", None))
        .unwrap();
    store
        .add_agent_note(&note("reader", "Pay in cash", Some("a web page")))
        .unwrap();
    store
        .add_agent_note(&note("clerk", "Add up by month", None))
        .unwrap();
    let r = runner(Arc::clone(&store)).with_owner_memory(Arc::new(|| "OWNER LIKES TEA".into()));
    let prompt = r.resolve(&task(Some("reader"))).prompt;
    assert!(prompt.starts_with("You read."), "{prompt}");
    assert!(prompt.contains("## What you remember"));
    assert!(prompt.contains("- Prices end in .50"));
    for other in ["Pay in cash", "Add up by month", "OWNER LIKES TEA"] {
        assert!(!prompt.contains(other), "{other} is not for it");
    }
    assert!(prompt.ends_with(&store.constitution_block()));

    store
        .set_agent_memory("reader", Some(false), Some(true))
        .unwrap();
    let w = r.resolve(&task(Some("reader")));
    assert!(w.prompt.contains("OWNER LIKES TEA"), "allowed now");
    assert!(
        !names(&w.catalog).contains(&"remember".to_owned()),
        "it doesn't learn any more"
    );
}

/// Says one thing and keeps what it was asked.
struct Hears(std::sync::Mutex<Vec<String>>);
#[async_trait]
impl ChatProvider for Hears {
    async fn complete(&self, req: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        let last = req.messages.last().and_then(|m| m.content.clone());
        self.0.lock().unwrap().push(last.unwrap_or_default());
        Err(ProviderError::Parse("heard enough".into()))
    }
    fn model(&self) -> &str {
        "ears"
    }
}

#[tokio::test]
async fn a_card_sent_back_brings_the_words_and_the_earlier_result() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    let ears = Arc::new(Hears(std::sync::Mutex::default()));
    let mut r = runner(store);
    r.provider = Arc::clone(&ears) as Arc<dyn ChatProvider>;
    let card = KanbanTaskRow {
        by_owner: true,
        feedback: Some("Keep the French names".into()),
        result: Some("I translated every dish".into()),
        ..task(None)
    };
    let _ = r.run(&card).await;
    let heard = ears.0.lock().unwrap().join("\n");
    for words in ["do it", "I translated every dish", "Keep the French names"] {
        assert!(heard.contains(words), "{words} is missing: {heard}");
    }
}

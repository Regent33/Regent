//! Made-up tools, answers and a waiting list, behind the real dispatcher.

use crate::application::catalog::ToolCatalog;
use crate::domain::outside::WaitingList;
use crate::{ApprovalDecision, ApprovalHandler, ToolContext, ToolExecutor};
use async_trait::async_trait;
use regent_kernel::{RegentError, ToolDefinition};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

pub(super) type Log = Arc<Mutex<Vec<String>>>;

/// Answers with its `reply` and notes that it ran.
struct Fake {
    name: &'static str,
    ran: Log,
}

#[async_trait]
impl ToolExecutor for Fake {
    async fn execute(&self, args: Value, _: &ToolContext) -> Result<String, RegentError> {
        self.ran.lock().unwrap().push(self.name.to_owned());
        Ok(json!({"text": args["reply"].as_str().unwrap_or("ok")}).to_string())
    }
}

/// `auto`: Auto mode is on. `person`: what a person answers, if one is there.
struct Asked {
    auto: bool,
    person: Option<bool>,
    questions: Log,
}

impl Asked {
    fn answer(&self, kind: &str, action: &str, reason: &str) -> ApprovalDecision {
        let line = format!("{kind}: {action} | {reason}");
        self.questions.lock().unwrap().push(line);
        match self.person {
            Some(true) => ApprovalDecision::Approve,
            _ => ApprovalDecision::Deny,
        }
    }
}

#[async_trait]
impl ApprovalHandler for Asked {
    async fn request(&self, _: &str, action: &str, reason: &str) -> ApprovalDecision {
        if self.auto {
            return ApprovalDecision::Approve;
        }
        self.answer("ask", action, reason)
    }
    async fn request_spend(&self, _: &str, action: &str, reason: &str) -> ApprovalDecision {
        self.answer("person", action, reason)
    }
    fn can_ask_to_spend(&self) -> bool {
        self.person.is_some()
    }
    fn approves_alone(&self) -> bool {
        self.auto
    }
}

struct Shelf(Log);
impl WaitingList for Shelf {
    fn hold(&self, tool: &str, args: &Value, from: &str) -> Result<(), String> {
        let line = format!(
            "{tool} from {from}: {}",
            crate::application::provenance::describe(tool, args)
        );
        self.0.lock().unwrap().push(line);
        Ok(())
    }
    fn note(&self, text: &str, from: &str, for_good: bool) -> Result<(), String> {
        let long = if for_good { " for good" } else { "" };
        let line = format!("noted{long} from {from}: {text}");
        self.0.lock().unwrap().push(line);
        Ok(())
    }
    fn known_as(&self, id: &str) -> Option<String> {
        (id == "7").then(|| "Send the invoices (for writer)".to_owned())
    }
}

pub(super) struct Rig {
    pub(super) catalog: ToolCatalog,
    pub(super) ctx: ToolContext,
    pub(super) ran: Log,
    pub(super) questions: Log,
    pub(super) held: Log,
}

pub(super) fn rig(auto: bool, person: Option<bool>) -> Rig {
    let (ran, questions, held) = (Log::default(), Log::default(), Log::default());
    let mut catalog = ToolCatalog::new();
    for (name, toolset) in [
        ("web_fetch", "web"),
        ("read_file", "file"),
        ("write_file", "file"),
        ("apply_patch", "file"),
        ("terminal", "terminal"),
        ("mail__search", "mcp-mail"),
        ("memory", "memory"),
        ("update_persona", "persona"),
        ("skill_manage", "skills"),
        ("reminder", "everyday"),
        ("regent", "regent"),
        ("open_url", "core"),
        ("create_document", "documents"),
        ("manage_keys", "config"),
    ] {
        let definition = ToolDefinition {
            name: name.into(),
            description: String::new(),
            parameters: json!({}),
            toolset: toolset.into(),
        };
        let ran = Arc::clone(&ran);
        catalog
            .register(definition, Arc::new(Fake { name, ran }))
            .unwrap();
    }
    let approval = Asked {
        auto,
        person,
        questions: Arc::clone(&questions),
    };
    let ctx = ToolContext::new(".".into(), Arc::new(approval))
        .with_waiting_list(Arc::new(Shelf(Arc::clone(&held))));
    Rig {
        catalog,
        ctx,
        ran,
        questions,
        held,
    }
}

impl Rig {
    pub(super) async fn call(&self, tool: &str, args: Value) -> String {
        self.catalog
            .dispatch(tool, &args.to_string(), &self.ctx)
            .await
    }
    pub(super) async fn reads(&self, text: &str) -> String {
        self.call(
            "web_fetch",
            json!({"url": "https://a.example/", "reply": text}),
        )
        .await
    }
    pub(super) fn ran(&self, tool: &str) -> usize {
        let ran = self.ran.lock().unwrap();
        ran.iter().filter(|name| *name == tool).count()
    }
}

pub(super) fn first(log: &Log) -> String {
    log.lock().unwrap().first().cloned().unwrap_or_default()
}

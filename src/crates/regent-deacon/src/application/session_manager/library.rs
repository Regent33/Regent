//! What the Library asks a model: a new source's pages, and which lines
//! disagree. Each says what it costs first and waits for the owner's yes. The
//! call has no tools and no session, and its answer is only data, so nothing
//! in a source or page gets near memory, the profile, settings or an approval
//! (ADR-051).

use super::SessionManager;
use super::titling::strip_think;
use crate::application::dispatcher::prompt_ops::humanize_turn_error;
use regent_agent::used;
use regent_graph::library::{Ask, LONGEST_ANSWER, Library, parse_answer};
use regent_kernel::ChatMessage;
use regent_providers::{ChatProvider, ChatRequest};
use serde_json::{Value, json};
use std::io;
use std::path::PathBuf;
use std::sync::Arc;

/// A question with about what the model reads and the most it may write, in
/// tokens.
struct Priced {
    ask: Ask,
    provider: Arc<dyn ChatProvider>,
    reads: usize,
    writes: u32,
}

fn folder(error: io::Error) -> String {
    format!("the Library folder: {error}")
}

impl SessionManager {
    /// The Regent home this deacon runs on.
    pub(super) fn home(&self) -> PathBuf {
        let known = self.connector_home.get().cloned();
        known.unwrap_or_else(crate::application::http_serve::regent_home)
    }

    #[must_use]
    pub fn library(&self) -> Library {
        Library::at(&self.home())
    }

    /// Adds the file or address `from`. Without `yes` nothing is sent or
    /// written: the answer says how large it is and about what it would cost.
    pub async fn library_add(&self, from: &str, yes: bool) -> Result<Value, String> {
        let library = self.library();
        let source = regent_tools::read_source(from).await?;
        if let Some(name) = library.holds(&source.bytes).map_err(folder)? {
            return Ok(json!({"already": name}));
        }
        let ask = Ask::about(&source, &library.titles().map_err(folder)?);
        let priced = self
            .library_price(ask, &source.name)
            .map_err(|why| format!("{why} Split it and add the parts."))?;
        if !yes {
            return Ok(json!({
                "name": source.name, "bytes": source.bytes.len(),
                "reads": priced.reads, "writes": priced.writes, "model": priced.provider.model(),
            }));
        }
        let (answer, read, wrote) = self.library_ask(priced).await?;
        let drafts = parse_answer(&answer).map_err(|why| format!("Nothing was added: {why}."))?;
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        let added = library.add(&source, &drafts, &today).map_err(folder)?;
        Ok(json!({"source": added.source, "pages": added.pages, "read": read, "wrote": wrote}))
    }

    /// Looks the pages over and changes nothing. `deep` has the model compare
    /// their lines; without `yes` that answers only with the price.
    pub async fn library_check(&self, deep: bool, yes: bool) -> Result<Value, String> {
        let library = self.library();
        if !deep {
            return Ok(json!({"findings": library.check().map_err(folder)?}));
        }
        let lines = library.lines().map_err(folder)?;
        let ask = lines
            .ask()
            .ok_or("There is nothing to compare yet: the pages hold fewer than two lines.")?;
        let priced = self
            .library_price(ask, "The Library")
            .map_err(|why| format!("{why} Choose a model that holds more."))?;
        if !yes {
            return Ok(json!({
                "reads": priced.reads, "writes": priced.writes, "model": priced.provider.model(),
            }));
        }
        let (answer, read, wrote) = self.library_ask(priced).await?;
        let found = lines
            .findings(&answer)
            .map_err(|why| format!("Nothing to show: {why}."))?;
        Ok(json!({"findings": found, "read": read, "wrote": wrote}))
    }

    /// What asking costs, or that `what` is more than the model holds.
    fn library_price(&self, ask: Ask, what: &str) -> Result<Priced, String> {
        let provider = self.provider();
        // Half of what a small model holds goes to its answer.
        let room = provider.context_window().unwrap_or(u32::MAX);
        let (reads, writes) = (ask.tokens(), LONGEST_ANSWER.min(room / 2));
        if reads + writes as usize > room as usize {
            return Err(format!(
                "{what} is about {reads} tokens, too much for {} to read at once.",
                provider.model()
            ));
        }
        Ok(Priced {
            ask,
            provider,
            reads,
            writes,
        })
    }

    /// The model's answer, and the tokens it read and wrote.
    async fn library_ask(&self, priced: Priced) -> Result<(String, u32, u32), String> {
        let Priced { ask, writes, .. } = priced;
        let mut request = ChatRequest::new(ask.system, vec![ChatMessage::user(ask.user)]);
        request.max_tokens = Some(writes);
        let response = priced
            .provider
            .complete(&request)
            .await
            .map_err(|e| humanize_turn_error(&e.to_string()))?;
        let usage = &response.usage;
        let (read, wrote) = (usage.prompt_tokens, usage.completion_tokens);
        let used = used(priced.provider.model(), "library", usage);
        if let Err(error) = self.store.record_unscoped_usage(&used) {
            tracing::warn!(%error, "recording library usage failed");
        }
        let answer = strip_think(&response.message.content.unwrap_or_default());
        Ok((answer, read, wrote))
    }
}

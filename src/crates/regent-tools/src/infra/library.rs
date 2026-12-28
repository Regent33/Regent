//! `library`: the owner's Library, for the model to search and read. It only
//! reads. Its pages say what other people's documents say, so the result counts
//! as text from outside (`application::provenance`, ADR-051).

use crate::ToolCatalog;
use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use regent_graph::library::Library;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use serde_json::{Value, json};
use std::io;
use std::path::Path;
use std::sync::Arc;

mod source;
pub use source::read_source;

#[must_use]
pub fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "library".into(),
        description: "Search the user's Library: pages Regent wrote from the files and links they \
                      added. `query` finds the claims that answer a question, each with its \
                      source; `page` reads one whole page. Name the sources in your answer."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "query": {"type": "string"},
                "page": {"type": "string", "description": "A page's title."}
            }
        }),
        toolset: "library".into(),
    }
}

struct LibraryTool {
    library: Library,
}

#[async_trait]
impl ToolExecutor for LibraryTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        if ctx.is_untrusted() {
            return Ok(tool_error_json(
                "the Library is the owner's own: this chat can't read it",
            ));
        }
        let library = self.library.clone();
        let answer = tokio::task::spawn_blocking(move || answer(&library, &args))
            .await
            .map_err(|e| RegentError::Tool {
                tool: "library".into(),
                message: e.to_string(),
            })?;
        Ok(answer.unwrap_or_else(|e| tool_error_json(format!("the Library can't be read: {e}"))))
    }
}

fn answer(library: &Library, args: &Value) -> io::Result<String> {
    let given = |key: &str| args[key].as_str().map(str::trim).filter(|s| !s.is_empty());
    if let Some(title) = given("page") {
        return Ok(match library.page(title)? {
            Some(text) => json!({"page": title, "text": text}).to_string(),
            None => tool_error_json(format!("no page is called '{title}': search with `query`")),
        });
    }
    let Some(query) = given("query") else {
        return Ok(tool_error_json("give `query` or `page`"));
    };
    let claims: Vec<_> = library
        .search(query)?
        .into_iter()
        .map(|c| json!({"page": c.page, "claim": c.claim, "source": c.source}))
        .collect();
    Ok(json!({"claims": claims}).to_string())
}

/// Adds `library` over the Regent home `home`.
pub fn register_library_tool(catalog: &mut ToolCatalog, home: &Path) -> Result<(), RegentError> {
    let library = Library::at(home);
    catalog.register(definition(), Arc::new(LibraryTool { library }))
}

#[cfg(test)]
#[path = "library/tests/tool.rs"]
mod tests;

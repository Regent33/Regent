//! The first look at the project a new session works in. Split from
//! `prefetch.rs` (file-size rule).

use super::Agent;
use super::prefetch::Read;
use regent_tools::infra::project::rules_for;
use std::time::Duration;

/// One of these, and the folder is a project. Any other folder may hold private
/// things, and nobody asked about its files yet, but for a coding task: that is
/// about the files here.
const PROJECT: [&str; 7] = [
    ".git",
    "Cargo.toml",
    "package.json",
    "pyproject.toml",
    "requirements.txt",
    "go.mod",
    "pom.xml",
];
/// More files than this, and the list says less than it costs. The look ends
/// there, so a big project is no slower than a small one.
const GLANCE: usize = 80;
/// Nobody waits longer for it.
const GLANCE_WAIT: Duration = Duration::from_millis(150);

impl Agent {
    /// A new session in a project: its first message carries the project's rules
    /// (`infra::project`) and the list of its files, as calls the model could have made.
    /// Most of its work began with that look, a whole step (2026-12-28). Not on a
    /// resumed session, and never over a read that is already waiting.
    pub async fn look_at_the_project(&mut self) -> bool {
        if !self.transcript.is_empty() || !self.prefetched.is_empty() {
            return false;
        }
        let here = self.tool_context.cwd.clone();
        let rules = rules_for(&here);
        let coding = self.config.source == "code";
        if rules.is_empty() && !coding && !PROJECT.iter().any(|name| here.join(name).exists()) {
            return false;
        }
        for file in rules {
            // Short, as the model would write it; above the folder in full.
            let path = file.strip_prefix(&here).unwrap_or(&file);
            // With a range comes all that one read holds, not only the beginning.
            let args = serde_json::json!({ "path": path, "offset": 1 });
            // Above the folder lies the rest of the project: of that, its rules.
            let context = self.tool_context.clone().allow_subtree(file.clone());
            let read = self.catalog.run_read_only("read_file", &args, &context);
            if let Some(text) = read.await {
                self.keep("read_file", args.to_string(), Read::Ready(text));
            }
        }
        let all = serde_json::json!({ "pattern": "**/*", "max_results": GLANCE });
        // On the side: a list with a stranger's file in it is dropped, and then
        // it counts for nothing. Else every chat in such a folder began as one
        // that had read a page.
        let aside = self.tool_context.for_job();
        let look = self.catalog.run_read_only("glob", &all, &aside);
        if let Ok(Some(files)) = tokio::time::timeout(GLANCE_WAIT, look).await
            && files.starts_with(r#"{"files":[""#)
            && files.ends_with(r#""truncated":false}"#)
            && aside.outside().source().is_none()
        {
            self.keep("glob", all.to_string(), Read::Ready(files));
        }
        !self.prefetched.is_empty()
    }
}

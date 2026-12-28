//! A step the user has already asked for while they are still talking: "Open
//! Notepad and type hello" has Notepad open before the sentence ends. Like a
//! look made ahead (`prefetch`), it joins the transcript after their words,
//! as if the model had made it, so the model goes on from there.

use super::Agent;
use super::prefetch::Read;
use serde_json::Value;

impl Agent {
    /// Runs `tool(args)` now, for the turn still being spoken. `false`: not
    /// done, and it is the turn's to do. Never where someone would be asked.
    pub async fn step_ahead(&mut self, tool: &str, args: &Value) -> bool {
        let arguments = args.to_string();
        if self.done_ahead(tool, &arguments).is_some() {
            return true;
        }
        if !self.tool_context.approval.approves_alone() {
            return false;
        }
        let Some(result) = self.act(tool, &arguments).await else {
            return false;
        };
        // A look begun when they started talking shows the screen before this.
        let looked = self
            .prefetched
            .extract_if(.., |p| {
                matches!(p.result, Read::Screen(_) | Read::Looked(_))
            })
            .last();
        self.keep(tool, arguments, Read::Done(result));
        if let Some(look) = looked
            && let Ok(args) = serde_json::from_str(&look.call.arguments)
            && let Some(read) = self.read(&look.call.name, &args).await
        {
            self.keep(&look.call.name, look.call.arguments.clone(), read);
        }
        true
    }

    /// The result of this very step, if it was done for the words now ending.
    pub(super) fn done_ahead(&self, tool: &str, arguments: &str) -> Option<String> {
        self.prefetched.iter().find_map(|p| match &p.result {
            Read::Done(result)
                if p.is_fresh() && p.call.name == tool && p.call.arguments == arguments =>
            {
                Some(result.clone())
            }
            _ => None,
        })
    }
}

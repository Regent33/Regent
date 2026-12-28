//! A command understood without a model ("scroll down"): one tool call, at
//! once. The history then reads as if the model had made it, so "what did you
//! just do?" has an answer.

use super::Agent;
use regent_kernel::{ChatMessage, RegentError, Role, ToolCall};
use regent_tools::Unasked;
use serde_json::Value;
use std::sync::Arc;

impl Agent {
    /// Runs `tool(args)` for what the user `heard` said. What to tell them:
    /// `said`, or what the tool says came of it instead. `None`: it did not
    /// happen and nothing was recorded, so the words can still go to the
    /// model. Never runs where someone would be asked first: there is no turn
    /// here to show a card on.
    pub async fn run_command(
        &mut self,
        heard: &str,
        tool: &str,
        args: &Value,
        said: &str,
    ) -> Option<String> {
        let approval = &self.tool_context.approval;
        // Asked only before what can't be undone, which `act` then refuses.
        if !approval.approves_alone() && !approval.asks_only_before_final() {
            return None;
        }
        self.reset_interrupt();
        let arguments = args.to_string();
        // Done while they were still speaking: not a second time.
        let result = match self.done_ahead(tool, &arguments) {
            Some(result) => Some(result),
            None => self.act(tool, &arguments).await,
        };
        let result = result?;
        let came_of_it = serde_json::from_str::<Value>(&result).ok();
        let said = came_of_it
            .and_then(|v| Some(v.get("said")?.as_str()?.to_owned()))
            .unwrap_or_else(|| said.to_owned());
        // A read made while they spoke shows the screen before this.
        self.prefetched.clear();
        let call = ToolCall {
            id: format!("command_{}", self.transcript.messages().len()),
            name: tool.to_owned(),
            arguments,
        };
        let done = ChatMessage::tool_result(&call.id, tool, result);
        let messages = [
            ChatMessage::user(heard),
            ChatMessage::assistant(None, vec![call]),
            done,
            ChatMessage::assistant(Some(said.clone()), vec![]),
        ];
        // It happened: a lost record must not send the words to the model,
        // which would do it a second time.
        if let Err(error) = self.remember(messages).await {
            tracing::warn!(%error, "a command ran but was not recorded");
        }
        Some(said)
    }

    /// The tool's result, or `None` when it did not do it, or would first
    /// have asked.
    pub(super) async fn act(&self, tool: &str, arguments: &str) -> Option<String> {
        let mut context = self.tool_context.clone();
        context.approval = Arc::new(Unasked(context.approval));
        let result = self.catalog.dispatch(tool, arguments, &context).await;
        let value: Value = serde_json::from_str(&result).ok()?;
        value.get("error").is_none().then_some(result)
    }

    async fn remember(&mut self, messages: [ChatMessage; 4]) -> Result<(), RegentError> {
        for message in messages {
            self.transcript.push(message.clone())?;
            self.persist(message, None, None).await?;
        }
        Ok(())
    }

    /// Whether the last answer drew something or used a tool other than the
    /// mouse and keyboard. "Undo" and "zoom in" may then be about that.
    #[must_use]
    pub fn just_did_something(&self) -> bool {
        self.transcript
            .messages()
            .iter()
            .rev()
            .take_while(|m| m.role != Role::User)
            .any(|m| {
                m.tool_name.as_deref().is_some_and(|t| t != "computer_use")
                    || m.content.as_deref().is_some_and(|c| c.contains("```"))
            })
    }
}

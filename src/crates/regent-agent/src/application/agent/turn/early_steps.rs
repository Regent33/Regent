//! Steps on the screen, begun while the model still writes the rest of them.
//! Each goes through the tool as if it had come alone, with every check and
//! question it has. What isn't done when the answer is whole is run as always.

use super::turn_support::{has, is_error};
use crate::application::agent::Agent;
use regent_kernel::ToolCall;
use regent_providers::{CallSink, ChatRequest};
use regent_tools::Steps;
use regent_tools::infra::computer_use::early::{Written, of_a_list, rest, whole};
use serde_json::{Value, json};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::sync::{mpsc, oneshot};

const TOOL: &str = "computer_use";

/// What ran before the answer was whole.
#[derive(Default)]
pub(crate) struct Ran {
    steps: Vec<Value>,
    answers: Vec<String>,
    /// The last of them did not work out, so nothing after it is done.
    pub(super) failed: bool,
    /// For the steps after these: what is in front, and when it holds still.
    pub(super) order: Steps,
}

/// The steps of one answer, as they come.
pub(super) type Coming = mpsc::UnboundedReceiver<Value>;

/// Hears the steps of the answer to `request`, if it can have any.
pub(super) fn listen(request: &mut ChatRequest) -> Option<Coming> {
    request.on_call = None;
    if !request.tools.iter().any(|tool| tool.name == TOOL) {
        return None;
    }
    let (tx, rx) = mpsc::unbounded_channel();
    let written = Mutex::new(Written::default());
    request.on_call = Some(CallSink::new(move |name, piece| {
        if name == TOOL {
            let mut written = written.lock().unwrap_or_else(|e| e.into_inner());
            for step in written.push(piece) {
                tx.send(step).ok();
            }
        }
    }));
    Some(rx)
}

impl Agent {
    /// Does the steps as they come, until the answer is whole (`ended`) or one
    /// of them fails. One that was begun is always finished.
    pub(super) async fn run_early(
        &self,
        mut coming: Coming,
        mut ended: oneshot::Receiver<()>,
        spoke: &AtomicBool,
    ) -> Ran {
        let mut ran = Ran::default();
        while !ran.failed {
            let step = tokio::select! {
                biased;
                _ = &mut ended => break,
                step = coming.recv() => step,
            };
            let Some(step) = step else { break };
            // Like words that were said: this answer can't be asked for again.
            spoke.store(true, Ordering::Release);
            let ctx = self.tool_context.clone().with_steps(ran.order.then(true));
            let args = of_a_list(&step).to_string();
            let answer = self.catalog.dispatch(TOOL, &args, &ctx).await;
            ran.failed = is_error(&answer) || has(&answer, "not_done");
            ran.steps.push(step);
            ran.answers.push(answer);
        }
        if !ran.steps.is_empty() {
            tracing::info!(
                steps = ran.steps.len(),
                "steps done while the rest was written"
            );
        }
        ran
    }
}

impl Ran {
    pub(super) fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// Leaves in `call` what is still to do of it. `Some`: nothing is, and
    /// this is its answer.
    pub(super) fn rest_of(&self, call: &mut ToolCall) -> Option<String> {
        let args: Value = serde_json::from_str(&call.arguments).unwrap_or_default();
        let left = rest(&args, &self.steps);
        match left {
            Some(left) if !self.failed => {
                call.arguments = left.to_string();
                return None;
            }
            _ => {}
        }
        let (last, before) = self.answers.split_last()?;
        let last = match self.failed {
            true => {
                let mut last: Value = serde_json::from_str(last).unwrap_or_default();
                let all = args["then"].as_array().map_or(0, Vec::len) + 1;
                last["steps_never_done"] = json!(all.saturating_sub(self.steps.len()));
                whole(&last.to_string(), before)
            }
            // The end of the list can't be read: that is known only now.
            false => whole(
                &json!({
                    "error": "the list of steps could not be read to its end: only those in \
                              steps_done were done. Look at the screen, then plan the rest."
                })
                .to_string(),
                &self.answers,
            ),
        };
        Some(last)
    }

    /// The answer for the whole call, once its rest gave `result`.
    pub(super) fn whole(&self, result: &str) -> String {
        whole(result, &self.answers)
    }
}

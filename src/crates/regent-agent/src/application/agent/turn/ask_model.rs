//! The provider round trip: interruptible, and restarted once when the
//! Gatekeeper names a tool the model is about to need (see `early_tools`).

use super::early_steps::{Coming, listen};
use crate::application::agent::Agent;
use crate::application::agent::head_start::HeadStart;
use regent_kernel::{RegentError, ToolDefinition};
use regent_providers::{ChatRequest, ChatResponse};
use std::sync::PoisonError;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::sync::oneshot;

impl Agent {
    pub(super) async fn ask_model(
        &mut self,
        request: &mut ChatRequest,
        definitions: &mut Vec<ToolDefinition>,
    ) -> Result<ChatResponse, RegentError> {
        // Only the turn's first call can gain: later ones already know.
        let mut open = self.turn_api_calls == 0;
        let mut ahead = open.then(|| self.take_head_start(request)).flatten();
        loop {
            let spoke = AtomicBool::new(false);
            // An answer that is already on its way has nobody listening.
            let coming = match ahead {
                None if self.delta_sink.is_some() => listen(request),
                _ => None,
            };
            {
                let call = self.complete(request, &spoke, ahead.take(), coming);
                tokio::pin!(call);
                loop {
                    tokio::select! {
                        biased;
                        () = self.cancel.cancelled() => return Err(RegentError::Interrupted),
                        result = &mut call => {
                            self.early_tools.take();
                            return result;
                        }
                        groups = self.early_tools.offered(), if open => {
                            open = false;
                            // Words already said can't be unsaid: too late.
                            if spoke.load(Ordering::Acquire) {
                                continue;
                            }
                            let shown = groups.iter().map(|g| self.catalog.reveal(g));
                            if shown.sum::<usize>() > 0 {
                                break;
                            }
                        }
                    }
                }
            }
            *definitions = self.catalog.definitions();
            request.tools.clone_from(definitions);
            request.on_thinking = request.on_thinking.take().map(|sink| sink.from_now());
            self.note_cache_reset("tiering");
            // The dropped call was sent, and its tokens are never reported.
            self.spent.missed_one();
            tracing::debug!("tools loaded early; model call restarted");
        }
    }

    pub(super) async fn complete(
        &self,
        request: &ChatRequest,
        spoke: &AtomicBool,
        ahead: Option<HeadStart>,
        coming: Option<Coming>,
    ) -> Result<ChatResponse, RegentError> {
        let half_said = || (self.half_said.lock()).unwrap_or_else(PoisonError::into_inner);
        half_said().clear();
        let on_delta = |fragment: &str| {
            if let Some(sink) = &self.delta_sink {
                spoke.store(true, Ordering::Release);
                half_said().push_str(fragment);
                sink(fragment);
            }
        };
        if let Some(ahead) = ahead
            && let Some(answer) = ahead.replay(request.on_thinking.as_ref(), &on_delta).await
        {
            let answer = answer?;
            half_said().clear();
            return Ok(answer);
        }
        let answer = match (&self.delta_sink, coming) {
            (Some(_), Some(coming)) => {
                let (end, ended) = oneshot::channel();
                let answer = async {
                    let answer = self.provider.complete_streaming(request, &on_delta).await;
                    end.send(()).ok();
                    answer
                };
                let (answer, ran) = tokio::join!(answer, self.run_early(coming, ended, spoke));
                let answer = answer?;
                *self
                    .ran_early
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner) = ran;
                answer
            }
            (Some(_), None) => self.provider.complete_streaming(request, &on_delta).await?,
            (None, _) => self.provider.complete(request).await?,
        };
        half_said().clear();
        Ok(answer)
    }
}

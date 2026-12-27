//! Sending a request that carries a picture. A model can be listed as seeing
//! and still turn one down, or take it and never answer. The request then goes
//! again without it, once, the way it went before pictures were sent.

use super::{OpenAiCompatChat, openrouter_discovery_base};
use crate::domain::contracts::DeltaSink;
use crate::domain::entities::{ChatRequest, ChatResponse};
use crate::domain::errors::ProviderError;
use crate::infra::openai_stream::stream_once;
use crate::infra::seeing;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// How long a model may keep a picture before its first word, thought or tool
/// call. Of 13 real reads the slowest was finished, not just begun, in 5.3 s
/// (first words came after 1.5 to 3.3 s, 2026-12-23). One model that stalled on
/// pictures never answered at all, and the request's own limit is ten minutes:
/// a call can't be silent that long.
pub(in crate::infra) const FIRST_SIGN: Duration = Duration::from_secs(6);

impl OpenAiCompatChat {
    /// `request`, which has a picture, with `limit` for the first sign of an
    /// answer. Once there is one, it may take as long as any other.
    pub(in crate::infra) async fn send_picture(
        &self,
        request: &ChatRequest,
        on_delta: DeltaSink<'_>,
        limit: Duration,
    ) -> Result<ChatResponse, ProviderError> {
        let begun = AtomicBool::new(false);
        let silent = async {
            tokio::time::sleep(limit).await;
            if begun.load(Ordering::Relaxed) {
                std::future::pending::<()>().await;
            }
        };
        let why = tokio::select! {
            biased;
            sent = stream_once(&self.client, &self.config, request, on_delta, &begun) => match sent {
                Err(error) if about_the_picture(&error) => error.to_string(),
                sent => return sent,
            },
            () = silent => format!("no answer began in {limit:?}"),
        };
        tracing::warn!(model = %self.config.model, why, "picture not taken; sent without it");
        // The rest of this turn, and the next looks, don't wait for it again.
        seeing::forget(
            &openrouter_discovery_base(&self.config.base_url),
            &self.config.model,
        );
        let plain = request.for_model(false);
        stream_once(&self.client, &self.config, &plain, on_delta, &begun).await
    }
}

/// Too big for the host, or no host this account allows takes one.
fn about_the_picture(error: &ProviderError) -> bool {
    matches!(
        error,
        ProviderError::Api {
            status: 400 | 404 | 413 | 415 | 422,
            ..
        }
    )
}

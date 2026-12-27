//! Models used on somebody's ChatGPT plan, through OpenAI's own "Sign in with
//! ChatGPT" for open-source apps. The same models as with an API key, but the
//! Responses format, and a token that lasts an hour instead of a key.
//! <https://developers.openai.com/siwc/token-sharing-open-source>

mod answer;
mod refusal;
mod request;
mod thoughts;

use crate::domain::contracts::{AccessTokens, ChatProvider, DeltaSink};
use crate::domain::entities::{ChatRequest, ChatResponse};
use crate::domain::errors::ProviderError;
use crate::domain::thinking::{ThinkingSink, WithoutThinking};
use crate::effort::{self, OPENAI};
use crate::fast::{self, FastMode};
use crate::infra::http::{self, REQUEST_TIMEOUT, network_error, run_with_retry};
use crate::infra::sse::Events;
use answer::{Answer, Heard};
use async_trait::async_trait;
use futures::StreamExt;
use or_core::RetryPolicy;
pub use refusal::{PLAN, SIGN_IN_AGAIN, plan_says};
use reqwest::{Client, Response};
use serde_json::Value;
use std::sync::{Arc, Mutex};
use std::time::Duration;
pub(crate) use thoughts::is_sealed;

pub struct ChatGptChat {
    url: String,
    model: String,
    tokens: Arc<dyn AccessTokens>,
    client: Client,
    /// The settings this model or plan turned down before.
    unknown: Mutex<Vec<&'static str>>,
}

impl ChatGptChat {
    /// `base` is OpenAI's, but for a test.
    #[must_use]
    pub fn new(base: &str, model: &str, tokens: Arc<dyn AccessTokens>) -> Self {
        Self {
            url: format!("{base}/v1/responses"),
            model: model.to_owned(),
            tokens,
            client: Client::builder()
                .connect_timeout(Duration::from_secs(10))
                .build()
                .unwrap_or_else(|_| Client::new()),
            unknown: Mutex::default(),
        }
    }

    async fn post(&self, token: &str, body: &Value) -> Result<Response, ProviderError> {
        let request = self.client.post(&self.url).bearer_auth(token);
        let sent = request.timeout(REQUEST_TIMEOUT).json(body).send().await;
        sent.map_err(|e| network_error(&e))
    }

    async fn ask(
        &self,
        request: &ChatRequest,
        on_delta: DeltaSink<'_>,
    ) -> Result<ChatResponse, ProviderError> {
        let mut body = request::body(&self.model, &request.for_model(true));
        fast::apply(request, self.fast_mode(), false, &mut body);
        let heard = request.on_thinking.as_ref();
        self.send(body, heard, on_delta).await
    }

    /// One question about one picture, outside any chat.
    pub async fn look(
        &self,
        question: &str,
        data_url: &str,
        think: bool,
    ) -> Result<String, ProviderError> {
        let body = request::look(&self.model, question, data_url, think);
        let answer = self.send(body, None, &|_| {}).await?.message.content;
        answer.ok_or_else(|| ProviderError::Empty {
            provider: self.model.clone(),
        })
    }

    async fn send(
        &self,
        mut body: Value,
        on_thinking: Option<&ThinkingSink>,
        on_delta: DeltaSink<'_>,
    ) -> Result<ChatResponse, ProviderError> {
        for setting in self.unknown.lock().unwrap().iter() {
            leave_out(&mut body, setting);
        }
        let mut token = self.tokens.token(None).await?;
        let mut renewed = false;
        // Ends: a token is renewed once, and a setting is left out once. The
        // list of what a plan doesn't take says nothing about Fast mode
        // (2026-12-27), so a refusal of it is never the answer.
        loop {
            let response = self.post(&token, &body).await?;
            let status = response.status().as_u16();
            if (200..=299).contains(&status) {
                return self.hear(response, on_thinking, on_delta).await;
            }
            if status == 401 && !renewed {
                renewed = true;
                token = self.tokens.token(Some(&token)).await?;
                continue;
            }
            let wait = http::retry_after_ms(response.headers());
            let why = response.text().await.unwrap_or_default();
            match refusal::unknown_setting(status, &why) {
                Some(setting) if leave_out(&mut body, setting) => {
                    self.unknown.lock().unwrap().push(setting);
                }
                _ if !refusal::used_up(&why) && leave_out(&mut body, refusal::FAST) => {}
                _ => return Err(refusal::of_status(status, wait, &why)),
            }
        }
    }

    async fn hear(
        &self,
        response: Response,
        on_thinking: Option<&ThinkingSink>,
        on_delta: DeltaSink<'_>,
    ) -> Result<ChatResponse, ProviderError> {
        let mut stream = response.bytes_stream();
        let (mut events, mut answer) = (Events::default(), Answer::default());
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| network_error(&e))?;
            for event in events.push(&chunk) {
                match (answer.push(&event)?, on_thinking) {
                    (Heard::Words(words), _) => on_delta(&words),
                    (Heard::Thought(thought), Some(sink)) => sink.send(&thought),
                    _ => {}
                }
            }
        }
        Ok(answer.finish(&self.model))
    }
}

/// Whether there was anything to leave out.
fn leave_out(body: &mut Value, setting: &str) -> bool {
    if setting == refusal::FAST {
        let body = body.as_object_mut();
        return body.is_some_and(|body| body.remove(setting).is_some());
    }
    let reasoning = body.get_mut("reasoning").and_then(Value::as_object_mut);
    reasoning.is_some_and(|reasoning| reasoning.remove(setting).is_some())
}

#[async_trait]
impl ChatProvider for ChatGptChat {
    async fn complete(&self, request: &ChatRequest) -> Result<ChatResponse, ProviderError> {
        // This service only streams.
        let ask = || self.ask(request, &|_| {});
        run_with_retry(&RetryPolicy::default_llm(), ask).await
    }

    /// Once: words that were said can't be taken back.
    async fn complete_streaming(
        &self,
        request: &ChatRequest,
        on_delta: DeltaSink<'_>,
    ) -> Result<ChatResponse, ProviderError> {
        self.ask(request, on_delta).await
    }

    fn model(&self) -> &str {
        &self.model
    }

    fn sees_pictures(&self) -> bool {
        true
    }

    fn fast_mode(&self) -> FastMode {
        match self.unknown.lock().unwrap().contains(&refusal::FAST) {
            true => FastMode::No,
            false => fast::at(OPENAI, &self.model),
        }
    }

    fn without_thinking(&self) -> WithoutThinking {
        effort::without_thinking(OPENAI, &self.model).0
    }
}

#[cfg(test)]
#[path = "tests/chatgpt.rs"]
mod tests;

//! Models used on somebody's ChatGPT plan, through OpenAI's own "Sign in with
//! ChatGPT" for open-source apps. The same models as with an API key, but the
//! Responses format, and a token that lasts an hour instead of a key.
//! <https://developers.openai.com/siwc/token-sharing-open-source>

mod answer;
mod lanes;
mod refusal;
mod request;
mod thoughts;

use crate::domain::contracts::{AccessTokens, ChatProvider, DeltaSink};
use crate::domain::entities::{ChatRequest, ChatResponse};
use crate::domain::errors::ProviderError;
use crate::domain::thinking::WithoutThinking;
use crate::effort::{self, OPENAI};
use crate::fast::{self, FastMode};
use crate::infra::http::{self, REQUEST_TIMEOUT, network_error, run_with_retry};
use crate::infra::sse::Events;
use answer::{Answer, Heard};
use async_trait::async_trait;
use futures::StreamExt;
use or_core::RetryPolicy;
pub use refusal::{PLAN, SIGN_IN_AGAIN, plan_says};
use reqwest::{Client, RequestBuilder, Response};
use serde_json::{Value, json};
use std::mem::take;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
pub(crate) use thoughts::is_sealed;

pub struct ChatGptChat {
    url: String,
    model: String,
    tokens: Arc<dyn AccessTokens>,
    client: Client,
    /// The settings this model or plan turned down before.
    unknown: Mutex<Vec<&'static str>>,
    /// The chat of the last answer, and the answer's name.
    last: Mutex<Option<(String, String)>>,
}

impl ChatGptChat {
    /// `base` is OpenAI's, but for a test.
    #[must_use]
    pub fn new(base: &str, model: &str, tokens: Arc<dyn AccessTokens>) -> Self {
        Self {
            url: format!("{base}/v1/responses"),
            model: model.to_owned(),
            tokens,
            client: http::client()
                .connect_timeout(Duration::from_secs(10))
                .build()
                .unwrap_or_else(|_| Client::new()),
            unknown: Mutex::default(),
            last: Mutex::default(),
        }
    }

    fn post(&self, token: &str, body: &Value) -> RequestBuilder {
        let request = self.client.post(&self.url).bearer_auth(token);
        let request = match body[request::CHAT].as_str() {
            Some(lane) => request.header(request::SAME_COMPUTER, lane),
            None => request,
        };
        request.timeout(REQUEST_TIMEOUT).json(body)
    }

    async fn ask(
        &self,
        request: &ChatRequest,
        on_delta: DeltaSink<'_>,
    ) -> Result<ChatResponse, ProviderError> {
        let mut body = request::body(&self.model, &request.for_model(true));
        if let Some(chat) = &request.chat {
            body[request::CHAT] = json!(lanes::name(chat, &body));
        }
        fast::apply(request, self.fast_mode(), fast::PLAN, &mut body);
        if let Some((chat, answer)) = self.last.lock().unwrap().as_ref()
            && request.chat.as_ref() == Some(chat)
        {
            body[request::COMPARE] = json!({ "comparison_response_id": answer });
        }
        self.send(body, Some(request), on_delta).await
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
        heard: Option<&ChatRequest>,
        on_delta: DeltaSink<'_>,
    ) -> Result<ChatResponse, ProviderError> {
        for setting in self.unknown.lock().unwrap().iter() {
            leave_out(&mut body, setting);
        }
        let asked = Instant::now();
        let mut token = self.tokens.token(None).await?;
        let mut renewed = false;
        // Ends: a token is renewed once, and a setting is left out once. The
        // list of what a plan doesn't take says nothing about Fast mode
        // (2026-12-27), so a refusal of it is never the answer.
        loop {
            let response = http::send(self.post(&token, &body)).await?;
            let status = response.status().as_u16();
            if (200..=299).contains(&status) {
                return self.hear(response, heard, on_delta, asked).await;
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
        heard: Option<&ChatRequest>,
        on_delta: DeltaSink<'_>,
        asked: Instant,
    ) -> Result<ChatResponse, ProviderError> {
        let on_thinking = heard.and_then(|request| request.on_thinking.as_ref());
        let ms = || asked.elapsed().as_millis() as u64;
        let (accepted_ms, mut first_ms) = (ms(), None);
        let limits = refusal::limits(response.headers());
        let mut stream = response.bytes_stream();
        let (mut events, mut answer) = (Events::default(), Answer::default());
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| network_error(&e))?;
            for event in events.push(&chunk) {
                if first_ms.is_none() && answer::is_output(&event) {
                    first_ms = Some(ms());
                }
                if let Some(sink) = heard.and_then(|request| request.on_call.as_ref()) {
                    sink.event(&event);
                }
                match (answer.push(&event)?, on_thinking) {
                    (Heard::Words(words), _) => on_delta(&words),
                    (Heard::Thought(thought), Some(sink)) => sink.send(&thought),
                    _ => {}
                }
            }
        }
        let (context, anew) = (take(&mut answer.context), take(&mut answer.anew));
        let chat = heard.and_then(|request| request.chat.clone());
        if let Some(chat) = chat.filter(|_| !answer.id.is_empty()) {
            *self.last.lock().unwrap() = Some((chat, take(&mut answer.id)));
        }
        let answer = answer.finish(&self.model);
        // Where the seconds of an answer went: waiting to begin, or writing.
        tracing::info!(
            model = self.model,
            accepted_ms,
            first_ms = first_ms.unwrap_or_default(),
            total_ms = ms(),
            input = answer.usage.prompt_tokens,
            cached = answer.usage.cache_read_tokens.unwrap_or_default(),
            written = answer.usage.cache_write_tokens.unwrap_or_default(),
            output = answer.usage.completion_tokens,
            context,
            anew,
            limits,
            "answer from the plan"
        );
        Ok(answer)
    }
}

/// Whether there was anything to leave out.
fn leave_out(body: &mut Value, setting: &str) -> bool {
    match setting {
        request::CUT => return request::without_cuts(body),
        request::LATER => return request::all_at_the_start(body),
        _ => {}
    }
    if [refusal::FAST, request::CHAT, request::COMPARE].contains(&setting) {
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
#[path = "tests/price.rs"]
mod price;
#[cfg(test)]
#[path = "tests/chatgpt.rs"]
mod tests;

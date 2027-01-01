//! regent-providers — chat providers with native tool calling (canonical
//! `shared/infrastructure/http`, LLM edge).
//!
//! Clean-architecture internal layout: `domain/` (the `ChatProvider`
//! contract, request/response entities, typed errors), `application/`
//! (the sticky failover chain orchestrator), `infra/` (OpenAI-compatible
//! wire adapters + HTTP implementation). Retry/backoff/token accounting
//! reuse `or-core`; upstreaming a tool-call-native contract into Orchustr
//! is the long-term path (ADR-002).

pub mod application;
pub mod domain;
pub mod factory;
pub mod infra;
pub mod provider_kind;

pub use application::gone;
pub use application::orchestrators::{
    ActiveChangeFn, FallbackChat, FallbackHealth, credit_notice, with_credit_notice,
};
pub use application::unavailable::Unavailable;
pub use domain::contracts::{AccessTokens, ChatProvider};
pub use domain::entities::{CachePolicy, CacheTtl, ChatRequest, ChatResponse, THIS_CHAT};
pub use domain::errors::ProviderError;
pub use domain::model_windows::window_for_model;
pub use domain::thinking::{ThinkingSink, WithoutThinking};
pub use domain::writing::CallSink;
pub use infra::anthropic_chat::{AnthropicChat, AnthropicChatConfig};
pub use infra::chatgpt::{ChatGptChat, PLAN, SIGN_IN_AGAIN, plan_says};
pub use infra::openai_compat::{OpenAiCompatChat, OpenAiCompatChatConfig};
pub use provider_kind::{MAX_KEY_SLOTS, ProviderKind};

mod credit;
pub use credit::{Credit, ask_again_in};
mod effort;
pub use effort::Effort;
mod fast;
pub use fast::FastMode;
mod own_server;

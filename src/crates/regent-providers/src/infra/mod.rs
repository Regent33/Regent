pub mod adapters;
pub mod anthropic;
pub mod anthropic_chat;
pub mod chatgpt;
mod cost;
pub mod http;
pub mod openai_compat;
mod openai_stream;
mod seeing;
mod sse;
pub(crate) mod unthinking;
pub(crate) mod window_discovery;

#[cfg(test)]
#[path = "tests/thinking.rs"]
mod thinking_tests;

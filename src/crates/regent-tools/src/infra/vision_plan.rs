//! Pictures for a model on the owner's ChatGPT plan. That has no address and no
//! key to send one with, so the engine, which is signed in, asks it.

use std::future::Future;
use std::pin::Pin;
use std::sync::OnceLock;

/// Stands where the address of a picture model would.
pub const PLAN: &str = "chatgpt-plan";

/// One question about one picture.
pub struct Look {
    pub model: String,
    pub question: String,
    pub data_url: String,
    pub think: bool,
}

pub type Answer = Pin<Box<dyn Future<Output = Result<String, String>> + Send>>;

static ASK: OnceLock<fn(Look) -> Answer> = OnceLock::new();

/// Who asks. The first one stays.
pub fn on_plan(ask: fn(Look) -> Answer) {
    let _ = ASK.set(ask);
}

pub(super) async fn look(look: Look) -> Result<String, String> {
    match ASK.get() {
        Some(ask) => ask(look).await,
        None => Err("this program isn't signed in to ChatGPT".into()),
    }
}

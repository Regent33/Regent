//! Models that a provider says aren't there: taken away, or not for this
//! account. A stand-in like that looks like any other in Settings.

use std::collections::BTreeSet;
use std::sync::{Mutex, MutexGuard, PoisonError};

type Models = BTreeSet<(String, String)>;

// ponytail: per program, and forgotten when it ends; it is found out again at
// the next try.
static GONE: Mutex<Models> = Mutex::new(BTreeSet::new());

fn models() -> MutexGuard<'static, Models> {
    GONE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// It answered 404. OpenRouter also does for a model that somebody's privacy
/// settings block; that one is there.
pub fn note(provider: &str, model: &str, body: &str) {
    if !body.contains("data policy") {
        models().insert((provider.to_owned(), model.to_owned()));
    }
}

/// It answers after all.
pub fn back(provider: &str, model: &str) {
    models().remove(&(provider.to_owned(), model.to_owned()));
}

#[must_use]
pub fn is_gone(provider: &str, model: &str) -> bool {
    models().contains(&(provider.to_owned(), model.to_owned()))
}

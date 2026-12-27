//! What asks a model for the least thinking, as OpenRouter's catalogue says:
//! `none` where it can stop, else its lowest level. Read from the same download
//! as the windows (`window_discovery`).

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

/// Lowest first. `none` is for a model that can stop, so it isn't here.
const LEVELS: [&str; 6] = ["minimal", "low", "medium", "high", "xhigh", "max"];

static LEAST: Mutex<BTreeMap<String, Option<&'static str>>> = Mutex::new(BTreeMap::new());

#[derive(serde::Deserialize)]
struct Catalog {
    data: Vec<Entry>,
}
#[derive(serde::Deserialize)]
struct Entry {
    id: String,
    reasoning: Option<Reasoning>,
}
#[derive(serde::Deserialize)]
struct Reasoning {
    mandatory: Option<bool>,
    supported_efforts: Option<Vec<String>>,
}

impl Reasoning {
    fn least(self) -> &'static str {
        if self.mandatory != Some(true) {
            return "none";
        }
        let has = self.supported_efforts.unwrap_or_default();
        let lowest = LEVELS
            .into_iter()
            .find(|level| has.iter().any(|h| h == level));
        // Without a list OpenRouter picks the nearest level by itself.
        lowest.unwrap_or("low")
    }
}

/// Remembers every model in `body`.
pub(crate) fn note_catalog(endpoint: &str, body: &str) {
    let Ok(catalog) = serde_json::from_str::<Catalog>(body) else {
        return;
    };
    let mut least = LEAST.lock().unwrap_or_else(PoisonError::into_inner);
    for model in catalog.data {
        let key = format!("{endpoint}::{}", model.id);
        least.insert(key, model.reasoning.map(Reasoning::least));
    }
}

/// `None`: not listed, or the catalogue isn't in yet. `Some(None)`: it never
/// thinks.
pub(crate) fn least(endpoint: &str, model: &str) -> Option<Option<&'static str>> {
    let least = LEAST.lock().unwrap_or_else(PoisonError::into_inner);
    least.get(&format!("{endpoint}::{model}")).copied()
}

#[cfg(test)]
#[path = "tests/unthinking.rs"]
mod tests;

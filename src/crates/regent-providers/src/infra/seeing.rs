//! Which models can be sent a picture, as OpenRouter's catalogue says. Read
//! from the same download as the windows (`window_discovery`): until it is in,
//! or for a model it doesn't list, the answer is no.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

/// One slow moment isn't a model that can't see. It was, until Regent was
/// closed, and every look then took the longer way.
const REST: Duration = Duration::from_secs(600);
static TIRED: Mutex<BTreeMap<String, Instant>> = Mutex::new(BTreeMap::new());

static SEEING: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

#[derive(serde::Deserialize)]
struct Catalog {
    data: Vec<Entry>,
}
#[derive(serde::Deserialize)]
struct Entry {
    id: String,
    architecture: Option<Architecture>,
}
#[derive(serde::Deserialize)]
struct Architecture {
    input_modalities: Option<Vec<String>>,
}

impl Entry {
    fn takes_images(&self) -> bool {
        let architecture = self.architecture.as_ref();
        architecture
            .and_then(|a| a.input_modalities.as_ref())
            .is_some_and(|takes| takes.iter().any(|m| m == "image"))
    }
}

/// Remembers every model in `body` that takes an image.
pub(crate) fn note_catalog(endpoint: &str, body: &str) {
    let Ok(catalog) = serde_json::from_str::<Catalog>(body) else {
        return;
    };
    let mut seeing = SEEING.lock().unwrap_or_else(PoisonError::into_inner);
    for model in catalog.data {
        if model.takes_images() {
            seeing.insert(format!("{endpoint}::{}", model.id));
        }
    }
}

/// It didn't take one after all: not asked again for a while.
pub(crate) fn forget(endpoint: &str, model: &str) {
    let mut tired = TIRED.lock().unwrap_or_else(PoisonError::into_inner);
    tired.insert(format!("{endpoint}::{model}"), Instant::now());
}

#[must_use]
pub(crate) fn sees_pictures(endpoint: &str, model: &str) -> bool {
    let name = format!("{endpoint}::{model}");
    let seeing = SEEING.lock().unwrap_or_else(PoisonError::into_inner);
    let tired = TIRED.lock().unwrap_or_else(PoisonError::into_inner);
    seeing.contains(&name) && tired.get(&name).is_none_or(|since| since.elapsed() >= REST)
}

#[cfg(test)]
#[path = "tests/seeing_midturn.rs"]
mod midturn_tests;
#[cfg(test)]
#[path = "tests/seeing.rs"]
mod tests;

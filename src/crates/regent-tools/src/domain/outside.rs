//! Who wrote the words: the owner, or something Regent read (ADR-051).
//!
//! A web page, an email, a screen or a connector's reply can hold text written
//! to steer the model, and the model can't always tell. So the tools keep
//! track, below the model: whether this conversation has read anything from
//! outside, and what the owner said themselves. What would outlive the
//! conversation, or carry its words out, is checked against both
//! (`application::provenance`).
//!
//! ponytail: words are compared, not meaning. Saying "remember that" about a
//! page doesn't make its text the owner's own, so it waits for their OK.

use super::signing::asks_to_sign;
use super::view::View;
use regent_kernel::Picture;
use serde_json::Value;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

mod addresses;
mod context;
mod lists;
mod places;
mod words;
pub use places::known_source;
use words::{asked_for, said_by};

/// How much of each side is remembered: the newest part.
const OWNER_LIMIT: usize = 64 * 1024;
const READ_LIMIT: usize = 256 * 1024;

/// Where something waits until the owner says yes (`infra::held`).
pub trait WaitingList: Send + Sync {
    /// Keeps the call for the owner to approve. `Err` says why it couldn't.
    fn hold(&self, tool: &str, args: &Value, from: &str) -> Result<(), String>;
    /// Saves a plain fact at once, marked as something `from` said.
    fn note(&self, text: &str, from: &str, for_good: bool) -> Result<(), String>;
    /// What the owner knows by this number: a task on the board, a job.
    fn known_as(&self, _id: &str) -> Option<String> {
        None
    }
}

#[derive(Default, Clone)]
struct Known {
    /// What was read first: "a web page". `None`: nothing from outside yet.
    from: Option<&'static str>,
    /// The outside text itself, to tell a link on a page from a made-up one.
    read: String,
    /// The owner's own words, lowercase.
    said: String,
    /// Their last message alone, and what was set or pressed for it since, by
    /// name; `None` once something without a name was.
    asked: String,
    /// The same as they wrote it.
    message: String,
    touched: Option<Vec<String>>,
    /// They were asked for a signature, and curves were drawn: said once.
    pen: bool,
    /// How many times they spoke.
    questions: usize,
    /// How often something was read, and not only seen on the screen.
    texts: usize,
    /// They let programs run: for which of their messages, and how much had
    /// been read by then.
    programs: Option<(usize, usize)>,
    /// They let code run in Blender, and how much had been read by then.
    code: Option<usize>,
    /// Connector tools they let act after something was read, and how much had
    /// been read by then.
    acting: Vec<(String, usize)>,
    /// Services that may still spend their credits for this message, and on how
    /// many things.
    spending: Vec<(String, usize)>,
    /// Letters nobody gave that went out in addresses since the owner spoke.
    carried: usize,
    /// How often something from outside was read.
    reads: usize,
    /// Files made in this conversation.
    made: Vec<std::path::PathBuf>,
}

/// One conversation's record, shared by every clone of its context: a helper
/// that reads a page has read it for the whole conversation.
#[derive(Default)]
pub struct Outside {
    known: Mutex<Known>,
    /// A picture a tool took, until the agent sends it with this turn. Never
    /// copied to a review or a job.
    picture: Mutex<Option<Picture>>,
    /// How the last such picture lies on the screen (`domain::view`).
    view: Mutex<Option<View>>,
    /// What the last look named to the model.
    named: Mutex<Vec<String>>,
    waiting: Option<Arc<dyn WaitingList>>,
    unattended: bool,
}

impl Outside {
    fn known(&self) -> MutexGuard<'_, Known> {
        self.known.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Records text that came from outside the owner.
    pub fn read(&self, from: &'static str, text: &str) {
        let mut known = self.known();
        known.from.get_or_insert(from);
        known.texts += usize::from(!matches!(from, "the screen" | "a picture"));
        known.reads += 1;
        append(&mut known.read, text, READ_LIMIT);
    }

    /// Records the owner's own words. Only a surface that knows a person typed
    /// or said them may call this: never for a job, a helper or a review.
    pub fn owner_said(&self, words: &str) {
        let mut known = self.known();
        known.carried = 0;
        known.questions += 1;
        known.asked = words.to_lowercase();
        known.message = words.to_owned();
        known.touched = Some(Vec::new());
        known.pen = false;
        // A yes holds on while nothing new came from outside.
        let reads = known.reads;
        known.acting.retain(|(_, then)| *then == reads);
        known.spending.clear();
        // One message, one line (`words::asked_for`).
        let line = words.to_lowercase().replace(['\r', '\n'], " ");
        append(&mut known.said, &line, OWNER_LIMIT);
    }

    /// A step for their last message set or pressed what is called `names`.
    pub(crate) fn touch(&self, names: &[&str]) {
        let mut known = self.known();
        match (names, &mut known.touched) {
            ([], touched) => *touched = None,
            (_, Some(touched)) => touched.extend(names.iter().map(|n| (*n).to_owned())),
            (_, None) => {}
        }
    }

    /// Whether they asked for a signature, the first time this is asked.
    pub(crate) fn wants_a_pen(&self) -> bool {
        let mut known = self.known();
        !known.pen && asks_to_sign(&known.asked) && {
            known.pen = true;
            true
        }
    }

    /// Their last message, and all that was touched for it, when that is known.
    pub(crate) fn asked_and_touched(&self) -> Option<(String, Vec<String>)> {
        let known = self.known();
        Some((known.asked.clone(), known.touched.clone()?))
    }

    /// Which of the owner's messages is being answered: it only ever grows.
    #[must_use]
    pub fn questions(&self) -> usize {
        self.known().questions
    }

    /// What this conversation read from outside, if anything.
    #[must_use]
    pub fn source(&self) -> Option<&'static str> {
        self.known().from
    }

    /// How often something from outside was read: it only ever grows.
    #[must_use]
    pub fn reads(&self) -> usize {
        self.known().reads
    }

    /// Where `text`, a fact to keep, may have come from, or `None` when nothing
    /// was read or the owner said it themselves.
    #[must_use]
    pub fn source_of(&self, text: &str) -> Option<&'static str> {
        let known = self.known();
        known.from.filter(|_| !said_by(&known.said, text))
    }

    /// What may have asked for `text` to be done, a job, a setting or a
    /// deletion, or `None` when nothing was read or the owner asked for just that.
    #[must_use]
    pub fn asked_by(&self, text: &str) -> Option<&'static str> {
        let known = self.known();
        known.from.filter(|_| !asked_for(&known.said, text))
    }

    /// What was read, while the owner hasn't let programs run. A yes is for the
    /// whole answer it was given in, and for later ones until something new is
    /// read: asked again about the same page, people only learn to click (the
    /// owner, 2026-12-29). What only stood on the screen doesn't count: they
    /// watch it.
    pub(crate) fn programs_wait(&self) -> Option<&'static str> {
        let known = self.known();
        let may = |(message, texts)| message == known.questions || texts == known.texts;
        known
            .from
            .filter(|_| known.texts > 0 && !known.programs.is_some_and(may))
    }

    pub(crate) fn let_programs_run(&self) {
        let mut known = self.known();
        known.programs = Some((known.questions, known.texts));
    }

    #[must_use]
    pub fn waiting_list(&self) -> Option<&Arc<dyn WaitingList>> {
        self.waiting.as_ref()
    }

    /// Nobody is watching: a job or the review after a chat never asks.
    #[must_use]
    pub fn unattended(&self) -> bool {
        self.unattended
    }
}

/// Keeps the newest `limit` bytes.
fn append(to: &mut String, text: &str, limit: usize) {
    to.push('\n');
    to.push_str(text);
    if to.len() > limit {
        let mut cut = to.len() - limit;
        while !to.is_char_boundary(cut) {
            cut += 1;
        }
        to.drain(..cut);
    }
}

impl Outside {
    fn with(&self, waiting: Option<Arc<dyn WaitingList>>, unattended: bool) -> Self {
        Self {
            known: Mutex::new(self.known().clone()),
            view: Mutex::default(),
            named: Mutex::default(),
            picture: Mutex::default(),
            waiting,
            unattended,
        }
    }
}

#[cfg(test)]
#[path = "tests/outside.rs"]
mod tests;

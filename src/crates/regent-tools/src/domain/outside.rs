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

mod context;
mod words;
use words::{said_by, words};

/// How much of each side is remembered: the newest part.
const OWNER_LIMIT: usize = 64 * 1024;
const READ_LIMIT: usize = 256 * 1024;

/// Where something waits until the owner says yes (`infra::held`).
pub trait WaitingList: Send + Sync {
    /// Keeps the call for the owner to approve. `Err` says why it couldn't.
    fn hold(&self, tool: &str, args: &Value, from: &str) -> Result<(), String>;
    /// Saves a plain fact at once, marked as something `from` said.
    fn note(&self, text: &str, from: &str) -> Result<(), String>;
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
    touched: Option<Vec<String>>,
    /// They were asked for a signature, and curves were drawn: said once.
    pen: bool,
    /// How many times they spoke.
    questions: usize,
    /// Letters nobody gave that went out in addresses since the owner spoke.
    carried: usize,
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
        append(&mut known.read, text, READ_LIMIT);
    }

    /// Leaves a picture for the agent to send. Whatever is written on it counts
    /// as read from outside, also what no text reader found.
    pub fn hand_over(&self, from: &'static str, picture: Picture) {
        self.read(from, "");
        *self.picture() = Some(picture);
    }

    /// Every place from here on is one in this picture; `None`: on the screen.
    pub fn look_through(&self, view: Option<View>) {
        *self.view.lock().unwrap_or_else(PoisonError::into_inner) = view;
    }

    #[must_use]
    pub fn view(&self) -> Option<View> {
        *self.view.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The picture a tool left, once.
    #[must_use]
    pub fn take_picture(&self) -> Option<Picture> {
        self.picture().take()
    }

    fn picture(&self) -> MutexGuard<'_, Option<Picture>> {
        let slot = self.picture.lock();
        slot.unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Records the owner's own words. Only a surface that knows a person typed
    /// or said them may call this: never for a job, a helper or a review.
    pub fn owner_said(&self, words: &str) {
        let mut known = self.known();
        known.carried = 0;
        known.questions += 1;
        known.asked = words.to_lowercase();
        known.touched = Some(Vec::new());
        known.pen = false;
        append(&mut known.said, &words.to_lowercase(), OWNER_LIMIT);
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

    /// Where `text` may have come from, or `None` when nothing was read or the
    /// owner said it themselves.
    #[must_use]
    pub fn source_of(&self, text: &str) -> Option<&'static str> {
        let known = self.known();
        known.from.filter(|_| !said_by(&known.said, text))
    }

    /// How many letters of `address` came from neither the owner nor anything
    /// read. A page's own links carry none; an address made up to take the
    /// conversation's words along carries all of them.
    #[must_use]
    pub fn unseen(&self, address: &str) -> usize {
        let known = self.known();
        let lower = address.to_lowercase();
        lower
            .split(['/', '?', '&', '=', '#', ';'])
            .zip(address.split(['/', '?', '&', '=', '#', ';']))
            .filter(|(lower, piece)| !known.read.contains(piece) && !known.said.contains(lower))
            .map(|(_, piece)| piece.chars().count())
            .sum()
    }

    /// A mail address in `text` the owner never named, once something outside
    /// was read. `dana@acme.com` is known to someone who said "Dana".
    #[must_use]
    pub fn stranger(&self, text: &str) -> Option<String> {
        let known = self.known();
        known.from?;
        let said = words(&known.said);
        text.split(|c: char| c.is_whitespace() || "\"'()<>,;:".contains(c))
            .filter(|word| {
                word.split_once('@')
                    .is_some_and(|(_, host)| host.contains('.'))
            })
            .map(str::to_lowercase)
            .find(|word| {
                let name = word.split('@').next().unwrap_or_default();
                !known.said.contains(word.as_str()) && !words(name).iter().any(|w| said.contains(w))
            })
    }

    /// Adds what an address carried to the running count and returns it.
    pub fn carry(&self, letters: usize) -> usize {
        let mut known = self.known();
        known.carried += letters;
        known.carried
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

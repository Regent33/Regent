//! Answering a card out loud (or typed). A short "yes" or "no" said while a
//! permission card is up answers it; what's said while any other card is up
//! is its answer. Both used to start a new turn instead, which cancelled the
//! waiting action and had Regent ask all over again.

pub use super::yes_no::yes_or_no;
use super::yes_no::{MAX_WORDS, mostly_regent, only_yes_or_no, owners_yes_or_no, words};
use regent_kernel::contracts::questionnaire::{Question, QuestionKind, parse_text_answer};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The deacon gives up on a card after this long (`APPROVAL_TIMEOUT`,
/// regent-deacon `session_manager/hooks.rs`); after that the card is gone.
const CARD_LIFE: Duration = Duration::from_secs(120);
/// A card's prompt may still be playing after it is answered or dropped, so
/// its words stay Regent's for this long after.
const ECHO_TAIL: Duration = Duration::from_secs(10);

/// The one-question card a call session waits on.
struct Card {
    questionnaire: String,
    question: Question,
    /// What Regent said to ask it: on a card that takes words, only an exact
    /// repeat of it is the mic hearing Regent.
    prompt: Vec<String>,
    /// Every word Regent said this turn, the prompt included. Heard back,
    /// they are him, never the owner (A7).
    regent: Vec<String>,
    asked: Instant,
    /// When it was answered or dropped; then it waits no more, but its words
    /// stay Regent's for [`ECHO_TAIL`].
    gone: Option<Instant>,
    /// Answered out loud or tapped, not timed out.
    answered: bool,
    /// No turn waits for it: anything but a yes or no is a new request. When
    /// everything said before it has been heard, only its own words are his.
    free: Option<Instant>,
}

impl Card {
    /// Its answer. It waits no more.
    fn take(&mut self, given: Value, now: Instant) -> Heard {
        (self.gone, self.answered) = (Some(now), true);
        Heard::Answer(json!({
            "questionnaire_id": self.questionnaire,
            "answers": [[self.question.id, given]],
            "cancelled": false,
        }))
    }
}

/// What words heard while a card may be up are.
#[derive(Debug, PartialEq)]
pub enum Heard {
    /// The card's answer, to send; the card is taken.
    Answer(Value),
    /// Mostly Regent's own recent words: his voice back through the mic. No
    /// answer, and nothing starts, at any length.
    Echo,
    /// Not plainly an answer, or its yes or no is a word Regent just said:
    /// the card stays up and nothing starts. Starting a turn here cancelled
    /// the waiting action, and Regent asked all over again (A7).
    Waits,
    /// No card waits, or this is a new request: a new turn.
    NewTurn,
}

/// The card each call session is waiting on.
#[derive(Default)]
pub struct PendingCards(Mutex<HashMap<String, Card>>);

impl PendingCards {
    /// Remembers `questionnaire` when it asks a single question, with
    /// `said`, everything Regent has said out loud this turn.
    pub fn put(&self, session: &str, questionnaire: &Value, said: &str) {
        self.up(session, questionnaire, said, None);
    }

    /// A card asked once the turn is over. It can be left unanswered. `quiet`:
    /// when the caller will have heard all of `said`.
    pub fn put_free(&self, session: &str, questionnaire: &Value, said: &str, quiet: Instant) {
        self.up(session, questionnaire, said, Some(quiet));
    }

    fn up(&self, session: &str, questionnaire: &Value, said: &str, free: Option<Instant>) {
        let questions = questionnaire.get("questions").and_then(Value::as_array);
        let [question] = questions.map_or(&[][..], Vec::as_slice) else {
            return;
        };
        let text = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).map(str::to_owned);
        if let (Some(qid), Ok(parsed)) = (
            text(questionnaire, "id"),
            serde_json::from_value::<Question>(question.clone()),
        ) {
            let prompt = words(&text(question, "prompt").unwrap_or_default());
            let mut regent = words(said);
            regent.extend_from_slice(&prompt);
            let card = Card {
                questionnaire: qid,
                question: parsed,
                prompt,
                regent,
                asked: Instant::now(),
                gone: None,
                answered: false,
                free,
            };
            self.lock().insert(session.to_owned(), card);
        }
    }

    /// What `heard` is to `session`'s card, judged against everything Regent
    /// said this turn: his own voice back through the mic must never approve
    /// it, nor start a turn that cuts it off. A yes-or-no card takes a plain
    /// yes or no in the owner's own word; longer than an answer is a request.
    pub fn answer(&self, session: &str, heard: &str) -> Heard {
        self.judge(session, heard, true, Instant::now())
    }

    /// Typed words are the owner's own, never echo and never held: a yes or
    /// no answers a yes-or-no card, anything else is a new turn (A7 I1).
    pub fn answer_typed(&self, session: &str, typed: &str) -> Heard {
        self.judge(session, typed, false, Instant::now())
    }

    fn judge(&self, session: &str, heard: &str, spoken: bool, now: Instant) -> Heard {
        let mut cards = self.lock();
        let Some(card) = cards.get_mut(session) else {
            return Heard::NewTurn;
        };
        if card.gone.is_none() && now.duration_since(card.asked) >= CARD_LIFE {
            card.gone = Some(card.asked + CARD_LIFE);
        }
        let heard_words = words(heard);
        let regent: &[String] = if spoken { &card.regent } else { &[] };
        if let Some(gone) = card.gone {
            let tail = spoken && now.duration_since(gone) < ECHO_TAIL;
            // The owner's yes again (or ASR splitting one reply in two): a
            // turn would cut off the action it just approved (A7 N4). A no
            // still starts one, so "stop" can stop that action.
            let again = card.answered && yes_or_no(heard) == Some(true);
            let echo = match card.free {
                None => tail && (again || mostly_regent(&heard_words, regent)),
                Some(_) => tail && card.answered && only_yes_or_no(&heard_words, &[]).is_some(),
            };
            return if echo { Heard::Echo } else { Heard::NewTurn };
        }
        if let Some(quiet) = card.free {
            let his: &[String] = match spoken {
                true if now >= quiet => &card.prompt,
                _ => regent,
            };
            return match (
                only_yes_or_no(&heard_words, his),
                only_yes_or_no(&heard_words, &[]),
            ) {
                (Some(yes), _) => card.take(json!({"kind": "confirmed", "yes": yes}), now),
                (None, Some(_)) => Heard::Waits,
                (None, None) => Heard::NewTurn,
            };
        }
        let confirm = card.question.kind == QuestionKind::Confirm;
        let echo = spoken
            && if confirm {
                heard_words.is_empty() || mostly_regent(&heard_words, regent)
            } else {
                heard.trim().is_empty() || (!heard_words.is_empty() && heard_words == card.prompt)
            };
        if echo {
            return Heard::Echo;
        }
        let given = if confirm {
            match (owners_yes_or_no(&heard_words, regent), yes_or_no(heard)) {
                (Some(yes), _) => json!({"kind": "confirmed", "yes": yes}),
                // Its yes or no is a word Regent just said, not the owner's.
                (None, Some(_)) => return Heard::Waits,
                (None, None) if !spoken || heard_words.len() > MAX_WORDS => {
                    return Heard::NewTurn;
                }
                (None, None) => return Heard::Waits,
            }
        } else {
            match serde_json::to_value(parse_text_answer(&card.question, heard)) {
                Ok(given) => given,
                Err(_) => return Heard::NewTurn,
            }
        };
        card.take(given, now)
    }

    /// The card was tapped: it waits no more, and its words stay Regent's for
    /// [`ECHO_TAIL`].
    pub fn clear(&self, session: &str) {
        if let Some(card) = self.lock().get_mut(session) {
            card.gone.get_or_insert_with(Instant::now);
            card.answered = true;
        }
    }

    /// Drops the session's card when the turn that asked it ends, and the one
    /// the turn before left behind.
    #[must_use]
    pub fn guard(self: &Arc<Self>, session: &str) -> CardGuard {
        self.lock().remove(session);
        CardGuard(Arc::clone(self), session.to_owned())
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, Card>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

pub struct CardGuard(Arc<PendingCards>, String);

impl Drop for CardGuard {
    // Removed, not just gone: an echo tail that outlived its turn swallowed
    // the owner's next request built from the card's words (A7 N2).
    fn drop(&mut self) {
        self.0.lock().remove(&self.1);
    }
}

#[cfg(test)]
#[path = "spoken_answer_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "spoken_echo_tests.rs"]
mod echo_tests;

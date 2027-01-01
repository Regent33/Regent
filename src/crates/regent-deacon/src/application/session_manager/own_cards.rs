//! The cards a chat takes on itself (ADR-054). They end with its answer, unless
//! it gave the work to a background job: then the job's end moves the card.

use super::SessionManager;
use regent_store::Store;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

/// So much of the words is a card's title.
const TITLE: usize = 90;

/// What a chat began in this turn.
#[derive(Default)]
pub(super) struct Begun {
    /// The cards it took on, and whether it made them for that.
    cards: Vec<(String, bool)>,
    /// Background jobs that no card shows yet.
    jobs: Vec<String>,
}

impl Begun {
    /// One card for each job, whichever of the two came first.
    fn tie(&mut self, store: &Store) {
        while !self.jobs.is_empty() && !self.cards.is_empty() {
            let (job, (card, _)) = (self.jobs.remove(0), self.cards.remove(0));
            if let Err(error) = store.set_card_job(&card, &job) {
                tracing::warn!(%error, card, job, "a card doesn't know its job");
            }
        }
    }
}

/// By the chat's id.
pub(super) type OwnCards = Arc<Mutex<HashMap<String, Begun>>>;

impl SessionManager {
    /// Remembers which cards this chat takes on, to close them with its turn.
    pub(super) fn board_taken(&self, sid: &Arc<OnceLock<String>>) -> regent_tools::BoardTaken {
        let (own, sid) = (Arc::clone(&self.own_cards), Arc::clone(sid));
        let store = Arc::clone(&self.store);
        Arc::new(move |id, made| {
            let Some(sid) = sid.get() else { return };
            let mut own = own.lock().unwrap_or_else(|e| e.into_inner());
            let begun = own.entry(sid.clone()).or_default();
            begun.cards.push((id.to_owned(), made));
            begun.tie(&store);
        })
    }

    /// This chat's own work stands on the board while it goes on, unless the
    /// chat filed it itself: a coding task ran for half an hour and the board
    /// was empty (owner, 2026-12-30).
    pub(crate) fn work_begun(&self, chat: &str, words: &str, from: Option<&str>) {
        let filed = {
            let own = self.own_cards.lock().unwrap_or_else(|e| e.into_inner());
            own.get(chat).is_some_and(|begun| !begun.cards.is_empty())
        };
        if filed {
            return;
        }
        let Some(card) = self.card_at_work(words) else {
            return;
        };
        if let Some(from) = from {
            self.card_heard(&card, from);
        }
        let mut own = self.own_cards.lock().unwrap_or_else(|e| e.into_inner());
        let begun = own.entry(chat.to_owned()).or_default();
        begun.cards.push((card, true));
    }

    /// A new card in "working on it", named after the first line of `words`.
    fn card_at_work(&self, words: &str) -> Option<String> {
        let words = words.trim();
        let line = words.lines().next().unwrap_or_default();
        let title: String = line.chars().take(TITLE).collect();
        let more = if title == words { "" } else { words };
        let made = self.kanban_create(&title, more, None, false);
        let taken = made.and_then(|id| {
            self.store.claim_task(&id, "regent")?;
            Ok(id)
        });
        match taken {
            Ok(id) => {
                self.board_changed(&id);
                Some(id)
            }
            Err(error) => {
                tracing::warn!(%error, "work that goes on isn't on the board");
                None
            }
        }
    }

    /// A background job that no card shows gets one, if it still runs.
    fn show_job(&self, job: &str) {
        let running = || self.jobs().live().into_iter().find(|row| row.id == job);
        let Some(card) = running().and_then(|row| self.card_at_work(&row.label)) else {
            return;
        };
        if let Err(error) = self.store.set_card_job(&card, job) {
            tracing::warn!(%error, card, job, "a card doesn't know its job");
        }
        if running().is_none() {
            self.job_card_over(job, false);
        }
    }

    /// This chat gave its work to `job`: the card goes along.
    pub(crate) fn card_to_job(&self, chat: &str, job: &str) {
        {
            let mut own = self.own_cards.lock().unwrap_or_else(|e| e.into_inner());
            let begun = own.entry(chat.to_owned()).or_default();
            begun.jobs.push(job.to_owned());
            begun.tie(&self.store);
        }
        self.board_changed("");
    }

    fn card_of_job(&self, job: &str, status: &str) -> Option<String> {
        let mut cards = self.kanban_list(Some(status)).ok()?.into_iter();
        let its = cards.find(|card| card.job_id.as_deref() == Some(job));
        its.map(|card| card.id)
    }

    /// Whether the job says itself, on its card, that it got stuck.
    pub(crate) fn job_got_stuck(&self, job: &str) -> bool {
        self.card_of_job(job, "blocked").is_some()
    }

    /// A check of the work found this still open: the card says why, like one that
    /// the worker blocks itself.
    pub(super) fn block_job_card(&self, job: &str, why: &str) {
        let Some(card) = self.card_of_job(job, "in_progress") else {
            return;
        };
        if let Err(error) = self.store.block_card(&card, Some(why)) {
            tracing::warn!(%error, job, "a stuck job's card doesn't say why");
        }
    }

    /// What the job is told about its card: it filed a second one, and that one
    /// alone said what stopped it (live, 2026-12-29).
    pub(crate) fn about_its_card(&self, job: &str) -> String {
        match self.card_of_job(job, "in_progress") {
            None => String::new(),
            Some(card) => format!(
                "[This job is on the user's board as {card}; make no other card. If you can't do \
                 what is asked, or only a part, 'block' that card with what stops you before you \
                 report.]\n\n"
            ),
        }
    }

    /// The job is over: its card waits for a look, or is blocked.
    pub(crate) fn job_card_over(&self, job: &str, stuck: bool) {
        match self.store.settle_job_card(job, stuck) {
            Ok(Some((card, _))) => self.board_changed(&card),
            Ok(None) => {}
            Err(error) => tracing::warn!(%error, job, "a job's card could not be moved"),
        }
    }

    /// The turn is over: done with an answer, else not done after all. `from`:
    /// what the chat had read from outside, which its answer may repeat.
    pub(super) fn settle_own_cards(
        &self,
        sid: &regent_kernel::SessionId,
        answer: Option<&str>,
        from: Option<&str>,
    ) {
        let begun = {
            let mut own = self.own_cards.lock().unwrap_or_else(|e| e.into_inner());
            own.remove(&sid.to_string()).unwrap_or_default()
        };
        for job in begun.jobs {
            self.show_job(&job);
        }
        for (id, made) in begun.cards {
            if let Some(from) = from {
                self.card_heard(&id, from);
            }
            match self.store.settle_own_card(&id, answer, made) {
                Ok(true) => self.board_changed(&id),
                Ok(false) => {}
                Err(error) => tracing::warn!(%error, id, "a card could not be closed"),
            }
        }
    }
}

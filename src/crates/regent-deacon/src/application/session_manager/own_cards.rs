//! The cards a chat takes on itself (ADR-054). They end with its answer, unless
//! it gave the work to a background job: then the job's end moves the card.

use super::SessionManager;
use regent_store::Store;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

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

    /// The turn is over: done with an answer, else not done after all.
    pub(super) fn settle_own_cards(&self, sid: &regent_kernel::SessionId, done: bool) {
        let begun = {
            let mut own = self.own_cards.lock().unwrap_or_else(|e| e.into_inner());
            own.remove(&sid.to_string()).unwrap_or_default()
        };
        for (id, made) in begun.cards {
            match self.store.settle_own_card(&id, done, made) {
                Ok(true) => self.board_changed(&id),
                Ok(false) => {}
                Err(error) => tracing::warn!(%error, id, "a card could not be closed"),
            }
        }
    }
}

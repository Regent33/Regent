//! Cards on the work board, as the App, the terminal and the `regent` tool
//! handle them (ADR-054). The loop that has them done is `board_dispatch`.

use super::SessionManager;
use super::build::DEACON_BOARD;
use crate::domain::entities::RpcNotification;
use crate::domain::errors::DeaconError;
use regent_store::{KanbanTaskRow, NewNote, NoteSource};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;

/// The cards each chat's own agent took on in its turn, by the chat's id, and
/// whether it made them for that.
pub(super) type OwnCards = Arc<std::sync::Mutex<HashMap<String, Vec<(String, bool)>>>>;

impl SessionManager {
    /// Adds a card, handed to `agent` if one is named; returns its id.
    pub fn kanban_create(
        &self,
        title: &str,
        description: &str,
        agent: Option<&str>,
        by_owner: bool,
    ) -> Result<String, DeaconError> {
        self.store.ensure_board(DEACON_BOARD)?;
        let id = format!("task_{}", uuid::Uuid::new_v4().simple());
        let card = (id.as_str(), DEACON_BOARD);
        self.store
            .create_card(card, (title, description), agent, by_owner)?;
        self.board_changed(&id);
        Ok(id)
    }

    pub fn kanban_list(&self, status: Option<&str>) -> Result<Vec<KanbanTaskRow>, DeaconError> {
        Ok(self.store.list_tasks(DEACON_BOARD, status)?)
    }

    pub fn kanban_show(&self, id: &str) -> Result<Option<KanbanTaskRow>, DeaconError> {
        Ok(self.store.find_task(id)?)
    }

    /// Hands a card that isn't being worked on to `worker`, or to nobody.
    pub fn kanban_assign(&self, id: &str, worker: &str) -> Result<bool, DeaconError> {
        self.moved(id, self.store.assign_task(id, worker)?)
    }

    /// Corrects what a card asks for. False while an agent works on it: that
    /// one has read the old words already.
    pub fn kanban_edit(
        &self,
        id: &str,
        words: (Option<&str>, Option<&str>),
        by_owner: bool,
    ) -> Result<bool, DeaconError> {
        let busy = self.store.find_task(id)?.is_some_and(|card| card.running);
        self.moved(id, !busy && self.store.edit_card(id, words, by_owner)?)
    }

    /// Moves a card by hand. False while an agent works on it: stop it first.
    pub fn kanban_set_status(&self, id: &str, status: &str) -> Result<bool, DeaconError> {
        let busy = self.store.find_task(id)?.is_some_and(|card| card.running);
        self.moved(id, !busy && self.store.set_task_status(id, status)?)
    }

    /// Has a waiting or blocked card done now, also while agents don't take
    /// cards by themselves.
    pub fn kanban_start(&self, id: &str) -> Result<bool, DeaconError> {
        self.started_here().insert(id.to_owned());
        self.moved(id, self.store.want_card(id)?)
    }

    /// Stops the run, in whichever Regent process it is; a card that only
    /// waited for its turn just waits again.
    pub fn kanban_stop(&self, id: &str) -> Result<bool, DeaconError> {
        let card = self.store.find_task(id)?.filter(|card| card.running);
        let stopped = match card.and_then(|card| card.job_id) {
            Some(job) => self.jobs.request_cancel(&job),
            None => self.store.leave_card(id)?,
        };
        self.moved(id, stopped)
    }

    /// Every card an agent works on, or that somebody started: the emergency
    /// stop. How many were stopped.
    pub fn stop_cards(&self) -> usize {
        let cards = self.kanban_list(None).unwrap_or_default();
        let begun = cards.iter().filter(|card| card.running || card.wanted);
        begun
            .filter(|card| self.kanban_stop(&card.id).unwrap_or(false))
            .count()
    }

    /// Back to its agent with what was wrong, and started again. `None`: it
    /// can't be sent back now. Said by the owner, the words are also kept as a
    /// note of that agent; a note that can't be kept never holds up the card.
    pub fn kanban_send_back(
        &self,
        id: &str,
        words: &str,
        by_owner: bool,
    ) -> Result<Option<Value>, DeaconError> {
        let Some(card) = self.store.find_task(id)? else {
            return Ok(None);
        };
        if !self.store.send_card_back(id, words, by_owner)? {
            return Ok(None);
        }
        self.started_here().insert(id.to_owned());
        let agent = match (card.assignee.as_deref()).filter(|_| by_owner) {
            Some(name) => self.store.find_agent(name)?.filter(|agent| agent.learns),
            None => None,
        };
        let kept = agent.map(|agent| {
            self.store.add_agent_note(&NewNote {
                agent: agent.name,
                content: words.to_owned(),
                source: NoteSource::SentBack,
                about: Some(card.title.clone()),
                outside: None,
            })
        });
        self.read_result(&card);
        self.moved(id, true)?;
        Ok(Some(match kept {
            None => json!({"remembered": false}),
            Some(Ok(_)) => json!({"remembered": true}),
            Some(Err(why)) => json!({"remembered": false, "why": why.to_string()}),
        }))
    }

    /// The result is good: the card is done.
    pub fn kanban_accept(&self, id: &str) -> Result<bool, DeaconError> {
        if let Some(card) = self.store.find_task(id)? {
            self.read_result(&card);
        }
        self.moved(id, self.store.transition_task(id, "in_review", "done")?)
    }

    /// Takes a card off the board. False while an agent works on it.
    pub fn kanban_remove(&self, id: &str) -> Result<bool, DeaconError> {
        let busy = self.store.find_task(id)?.is_some_and(|card| card.running);
        self.moved(id, !busy && self.store.drop_card(id)?)
    }

    /// The owner has seen what came of it: no chat needs to tell them again.
    fn read_result(&self, card: &KanbanTaskRow) {
        if let Some(job) = &card.job_id {
            self.jobs.mark_delivered(std::slice::from_ref(job));
        }
    }

    fn moved(&self, id: &str, moved: bool) -> Result<bool, DeaconError> {
        if moved {
            self.board_changed(id);
        }
        Ok(moved)
    }

    /// A card moved: the loop looks at the board, the client draws it anew.
    pub(crate) fn board_changed(&self, id: &str) {
        self.board_bell.notify_one();
        self.card_moves(id);
    }

    /// Only the client: an agent took a step, or is done.
    pub(crate) fn card_moves(&self, id: &str) {
        self.emit_event("kanban.changed", json!({ "id": id }));
    }

    /// `board_changed`, for the `kanban` tool. It outlives no session: a tool
    /// that held this manager would keep it alive for good.
    pub(super) fn board_watch(&self) -> regent_tools::BoardWatch {
        let (bell, client) = (self.board_bell(), self.out_tx.clone());
        Arc::new(move |id| {
            bell.notify_one();
            let event = RpcNotification::new("kanban.changed", json!({ "id": id }));
            if let Ok(line) = serde_json::to_string(&event) {
                client.send(line).ok();
            }
        })
    }

    /// Remembers which cards this chat takes on, to close them with its turn.
    pub(super) fn board_taken(
        &self,
        sid: &Arc<std::sync::OnceLock<String>>,
    ) -> regent_tools::BoardTaken {
        let (own, sid) = (Arc::clone(&self.own_cards), Arc::clone(sid));
        Arc::new(move |id, made| {
            let Some(sid) = sid.get() else { return };
            let mut own = own.lock().unwrap_or_else(|e| e.into_inner());
            own.entry(sid.clone())
                .or_default()
                .push((id.to_owned(), made));
        })
    }

    /// The turn is over: done with an answer, else not done after all. Work it
    /// left to a background job goes on, so its card stays until the next turn.
    pub(super) fn settle_own_cards(&self, sid: &regent_kernel::SessionId, done: bool) {
        let sid = sid.to_string();
        let take = || {
            self.own_cards
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .remove(&sid)
        };
        let job_of_it = |job: &regent_store::domain::job_entities::JobRow| {
            job.parent_session_id.as_deref() == Some(&sid)
        };
        if done && self.jobs().live().iter().any(job_of_it) {
            return;
        }
        for (id, made) in take().unwrap_or_default() {
            match self.store.settle_own_card(&id, done, made) {
                Ok(true) => self.board_changed(&id),
                Ok(false) => {}
                Err(error) => tracing::warn!(%error, id, "a card could not be closed"),
            }
        }
    }

    fn started_here(&self) -> std::sync::MutexGuard<'_, std::collections::HashSet<String>> {
        self.started_here.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Whether somebody started this card through this engine.
    pub(crate) fn was_started_here(&self, id: &str) -> bool {
        self.started_here().contains(id)
    }

    pub(crate) fn board_bell(&self) -> Arc<tokio::sync::Notify> {
        Arc::clone(&self.board_bell)
    }

    /// Everything Regent knows about the person, for an agent that may read it.
    pub(crate) fn owner_memory(&self) -> String {
        let memory = self.graph.render_prompt_block().unwrap_or_else(|error| {
            tracing::warn!(%error, "an agent works without the owner's memory");
            String::new()
        });
        format!("{}\n\n{memory}", self.store.about_block())
    }
}

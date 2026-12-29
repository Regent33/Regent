//! Agents at work on the board (ADR-054): a loop gives waiting cards to their
//! agents, one card for each agent and several agents at a time. A card somebody
//! started is always done; the others only while `board.enabled` is on. The
//! switch, the model, the keys and the pace are read anew for every round; a
//! card already begun is finished.

use crate::application::board_run::{Recorded, Run, Steps, resolver};
use crate::application::session_manager::SessionManager;
use crate::domain::config::DeaconConfig;
use regent_agent::{AgentReviewer, AgentTaskRunner, BoardDispatcher};
use regent_store::{KanbanTaskRow, Store};
use regent_tools::{DenyAll, ToolCatalog, ToolContext};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::watch;
use tokio::task::JoinSet;

/// The board every deacon session shares (matches `session_manager/build.rs`).
const DEFAULT_BOARD: &str = "default";

const WORKER_PROMPT: &str =
    "You are Regent running a board task. Do the task, then briefly summarize what you did.";

/// How often the board is looked at while agents only do what somebody started:
/// a card can be started in another Regent window, which can't ring here.
const LOOK_EVERY: Duration = Duration::from_secs(20);

/// A card a chat took on and never came back to in half a day: Regent was closed.
const LEFT_AFTER_SECS: f64 = 12.0 * 3600.0;

/// A card whose run has ended this long ago without being moved was lost.
const LOST_AFTER_SECS: f64 = 60.0;

/// The context a board worker or reviewer acts in: `DenyAll` approvals and
/// the same path jail as every session, rooted at the deacon's cwd. They act
/// with no one watching, so an unjailed context was the widest reach in the
/// deacon (critic round 2 #3).
fn worker_context(cwd: PathBuf) -> ToolContext {
    ToolContext::new_sandboxed(cwd.clone(), cwd, Arc::new(DenyAll))
}

/// Which cards an engine's loop may take.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Takes {
    /// Every card that is due: this engine stays.
    Due,
    /// Only what was started through it: it belongs to one terminal command and
    /// ends with it, and somebody else's card would end half done.
    ItsOwn,
}

/// Spawns the loop.
pub fn spawn_board_dispatcher(
    store: Arc<Store>,
    sessions: Arc<SessionManager>,
    cwd: PathBuf,
    mut config: watch::Receiver<Arc<DeaconConfig>>,
    takes: Takes,
) {
    let mut board = Board {
        jobs: sessions.jobs(),
        store,
        sessions,
        cwd,
        takes,
        tools: None,
    };
    tokio::spawn(async move {
        let bell = board.sessions.board_bell();
        let mut working = JoinSet::new();
        loop {
            let cfg = Arc::clone(&config.borrow_and_update());
            let pause = match cfg.board.enabled {
                true => Duration::from_secs(cfg.board.tick_interval_secs.max(1)),
                false => LOOK_EVERY,
            };
            tokio::select! {
                () = bell.notified() => {}
                () = tokio::time::sleep(pause) => {}
                Some(_) = working.join_next(), if !working.is_empty() => {}
                changed = config.changed() => {
                    if changed.is_err() {
                        return;
                    }
                }
            }
            let cfg = Arc::clone(&config.borrow());
            board.round(&cfg, &mut working);
        }
    });
}

struct Board {
    store: Arc<Store>,
    sessions: Arc<SessionManager>,
    jobs: Arc<regent_jobs::JobLedger>,
    cwd: PathBuf,
    takes: Takes,
    /// Built for the first card: a Regent whose board is unused pays nothing.
    tools: Option<Arc<ToolCatalog>>,
}

impl Board {
    /// Starts what may be started now.
    fn round(&mut self, cfg: &DeaconConfig, working: &mut JoinSet<()>) {
        while working.try_join_next().is_some() {}
        // After an emergency stop nothing begins before they say something.
        if regent_tools::infra::computer_use::human::halted() {
            return;
        }
        // A run whose engine was closed is over: then its card can be let go.
        self.jobs.recover();
        match self.store.block_lost_cards(LOST_AFTER_SECS) {
            Ok(0) => {}
            Ok(_) => self.sessions.card_moves(""),
            Err(error) => tracing::warn!(%error, "the board could not be looked after"),
        }
        if let Ok(1..) = self.store.close_left_cards(LEFT_AFTER_SECS) {
            self.sessions.card_moves("");
        }
        let room = cfg.board.max_per_tick.max(1).saturating_sub(working.len());
        let mut cards = match self.store.next_cards(DEFAULT_BOARD, cfg.board.enabled) {
            Ok(cards) => cards,
            Err(error) => {
                tracing::warn!(%error, "the board could not be read");
                return;
            }
        };
        cards.retain(|c| self.takes == Takes::Due || self.sessions.was_started_here(&c.id));
        if cards.is_empty() || room == 0 {
            return;
        }
        self.sessions.follow_config();
        // Fail closed: the owner's sandbox and switched-off tools hold for
        // these agents too, or they get no tools and no card.
        let catalog = match self.catalog() {
            Ok(catalog) => catalog,
            Err(why) => {
                tracing::error!(why, "board tasks wait: the tools were refused");
                (cards.iter().filter(|card| card.wanted)).for_each(|card| self.refuse(card, &why));
                return;
            }
        };
        for card in cards.into_iter().take(room) {
            self.begin(card, &catalog, cfg, working);
        }
    }

    fn catalog(&mut self) -> Result<Arc<ToolCatalog>, String> {
        if let Some(catalog) = &self.tools {
            return Ok(Arc::clone(catalog));
        }
        let built = self.sessions.core_catalog_for("board");
        let catalog = Arc::new(built.map_err(|error| error.to_string())?);
        self.tools = Some(Arc::clone(&catalog));
        Ok(catalog)
    }

    /// Takes a card and opens its run before anything else may look at the
    /// board, so no agent gets a second card and no window sees it idle.
    fn take(&self, card: &KanbanTaskRow) -> Option<Run> {
        if !self.store.claim_task(&card.id, "regent").unwrap_or(false) {
            return None; // Another Regent was quicker.
        }
        match Run::open(Arc::clone(&self.jobs), &self.store, card) {
            Ok(run) => Some(run),
            Err(why) => {
                tracing::warn!(why, card = card.id, "a card could not be started");
                self.store.set_task_status(&card.id, "blocked").ok();
                self.sessions.card_moves(&card.id);
                None
            }
        }
    }

    fn begin(
        &self,
        card: KanbanTaskRow,
        catalog: &Arc<ToolCatalog>,
        cfg: &DeaconConfig,
        working: &mut JoinSet<()>,
    ) {
        let Some(run) = self.take(&card) else { return };
        let mut watched = (**catalog).clone();
        watched.add_hook(Steps::of(&run, &card.id, &self.sessions));
        let board = self.dispatcher(run, Arc::new(watched), cfg);
        let sessions = Arc::clone(&self.sessions);
        sessions.card_moves(&card.id);
        working.spawn(async move {
            let id = card.id.clone();
            match board.run_claimed(card).await {
                Ok(done) => tracing::info!(task = done.id, status = done.status, "board task"),
                Err(error) => tracing::warn!(%error, task = id, "board task failed"),
            }
            sessions.card_moves(&id);
        });
    }

    /// Somebody started this card and it can't be done: it says why.
    fn refuse(&self, card: &KanbanTaskRow, why: &str) {
        if let Some(run) = self.take(card) {
            self.jobs.fail(&run.id, run.attempt, why);
            self.store.set_task_status(&card.id, "blocked").ok();
            self.sessions.card_moves(&card.id);
        }
    }

    fn dispatcher(
        &self,
        run: Run,
        catalog: Arc<ToolCatalog>,
        cfg: &DeaconConfig,
    ) -> BoardDispatcher {
        let provider = self.sessions.provider();
        let owner = Arc::clone(&self.sessions);
        let context = || worker_context(self.cwd.clone());
        let inner = AgentTaskRunner::new(
            Arc::clone(&provider),
            Arc::clone(&catalog),
            Arc::clone(&self.store),
            context(),
            WORKER_PROMPT,
        )
        .with_resolver(resolver(cfg))
        .with_step_gate(self.sessions.ear(&run.id))
        .with_owner_memory(Arc::new(move || owner.owner_memory()));
        let reviewer = AgentReviewer::new(provider, catalog, Arc::clone(&self.store), context());
        BoardDispatcher::new(
            Arc::clone(&self.store),
            Arc::new(Recorded { inner, run }),
            "regent",
        )
        .with_reviewer(Arc::new(reviewer))
    }
}

#[cfg(test)]
mod tests {
    /// Critic round 2 #3: workers act with no one watching, so they get the
    /// same path jail as every session, rooted at the deacon's cwd.
    #[test]
    fn board_workers_are_jailed_to_the_deacon_cwd() {
        let dir = tempfile::tempdir().unwrap();
        let ctx = super::worker_context(dir.path().to_path_buf());
        assert!(ctx.is_sandboxed());
        let outside = dir.path().parent().unwrap().join("elsewhere.txt");
        assert!(ctx.resolve(outside.to_str().unwrap()).is_err());
    }
}

//! Gatekeeper turn setup (plan §4.1, §15.1). As a turn is submitted, Jev is
//! asked how it should start and the ledger records what Regent would do. The
//! turn never waits for the answer, and one that lands after it is dropped.
//!
//! Two answers are acted on, each under its own switch: the tools the turn
//! needs are offered to the running agent (`turn_setup.mode: on`), and a yes
//! to "is this build work?" delivers `using-superpowers` as a context note
//! (`superpowers.mode: on`, Part B).

use super::SessionManager;
use crate::application::gatekeeper_runtime::GatekeeperRuntime;
use crate::domain::config::GatekeeperConfig;
use regent_gatekeeper::questions::turn_setup::{self, GROUPS, Situation};
use regent_gatekeeper::questions::turn_setup_label;
use regent_gatekeeper::{Answer, BackendId, DecisionContext, DecisionKind, Mode, Reading};
use regent_kernel::SessionId;
use serde_json::Value;
use std::collections::BTreeMap;
use std::ops::RangeInclusive;
use std::sync::atomic::Ordering;
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio_util::sync::CancellationToken;

/// How long shadow waits for Jev, whatever the acting deadline: long enough
/// to learn its real speed and answers, never in the turn's way.
const SHADOW_WAIT: Duration = Duration::from_millis(2500);

/// The same for a model on this computer: its first answer waits until the
/// server has read the model from disk.
const LOCAL_WAIT: Duration = Duration::from_secs(12);

/// What the dispatcher knows about a submitted turn.
pub struct TurnFacts {
    /// The message as submitted, before attachment lines are added.
    pub text: String,
    pub has_attachment: bool,
    pub editor_open: bool,
    /// Cancelled when the turn ends, so an answer that lands later is dropped.
    pub turn_over: CancellationToken,
}

/// Whether Jev is asked about a turn at all: turn setup, or the acting
/// superpowers switch, and never on voice (unless `calls`), chat-platform
/// (keyed) or sandboxed sessions.
fn asks(cfg: &GatekeeperConfig, voice: bool, keyed: bool, sandboxed: bool) -> bool {
    let setup = cfg.decisions.turn_setup_mode(cfg.mode) != Mode::Off;
    let acting = cfg.decisions.superpowers_mode(cfg.mode) == Mode::On;
    let voice_ok = !voice || cfg.decisions.turn_setup.calls;
    (setup || acting) && voice_ok && !keyed && !sandboxed
}

/// The actions one reading asks for; none for a contradiction.
fn actions(reading: &Reading) -> Vec<String> {
    match reading {
        Reading::Act { action, .. } => action.split(',').map(str::to_owned).collect(),
        Reading::Contradiction => Vec::new(),
    }
}

/// The tools behind the `preload:<group>` actions, group by group.
fn tools_to_load(actions: &[String]) -> Vec<Vec<String>> {
    let wanted = |group: &str| {
        actions
            .iter()
            .any(|a| a.strip_prefix("preload:") == Some(group))
    };
    let groups = GROUPS.iter().filter(|(group, ..)| wanted(group));
    groups
        .map(|(.., tools)| tools.iter().map(|t| (*t).to_owned()).collect())
        .collect()
}

/// The owner's own words. Clients append their notes after a blank line in
/// brackets (Regent anywhere's note, a selected folder); those never go.
#[must_use]
pub fn own_words(text: &str) -> &str {
    text.split("\n\n[").next().unwrap_or(text).trim()
}

impl SessionManager {
    /// Spawned: the turn never waits for it. What comes back is told the
    /// number of the row this turn's answer is written to, for its label.
    pub fn spawn_turn_setup(
        self: &Arc<Self>,
        runtime: &Arc<GatekeeperRuntime>,
        session_id: &SessionId,
        facts: TurnFacts,
    ) -> UnboundedReceiver<i64> {
        let (sessions, runtime, sid) = (Arc::clone(self), Arc::clone(runtime), session_id.clone());
        let (logged, row) = unbounded_channel();
        let ask = async move { sessions.ask_turn_setup(&runtime, &sid, facts, logged).await };
        tokio::spawn(ask);
        row
    }

    async fn ask_turn_setup(
        &self,
        runtime: &GatekeeperRuntime,
        sid: &SessionId,
        facts: TurnFacts,
        logged: UnboundedSender<i64>,
    ) {
        let cfg = runtime.config();
        let (keyed, light) = {
            let entries = self.entries.lock().await;
            let Some(entry) = entries.get(sid) else {
                return;
            };
            // Keyed sessions carry third-party text: platforms are opt-in (Phase 4).
            (
                entry.conversation_key.is_some(),
                entry.light.load(Ordering::Relaxed),
            )
        };
        let voice = super::session_ctx::env_flag("REGENT_VOICE");
        if !asks(&cfg, voice, keyed, regent_tools::sandbox_enabled()) {
            return;
        }
        let message = own_words(&facts.text);
        if message.is_empty() {
            return;
        }
        let Ok(state) = turn_setup::state(message, facts.has_attachment, facts.editor_open) else {
            return;
        };
        let screen = regent_tools::infra::computer_use::is_enabled();
        // `tier` waits for `model.fast` (Phase 3.1): nothing faster to route to.
        let questions = turn_setup::questions(false, screen);
        let situation = Situation {
            has_attachment: facts.has_attachment,
            light,
        };
        // Even a late answer is read: whether it is still wanted is the
        // turn's to say (`turn_over`), not the shadow deadline's.
        let answered = Arc::new(OnceLock::new());
        let heard = Arc::clone(&answered);
        let interpret = move |a: &BTreeMap<String, Answer>| {
            let reading = turn_setup::read(a, situation);
            let _ = heard.set(actions(&reading));
            reading
        };
        // Shadow waits past the acting deadline (live 2026-10-19: Jev on
        // OpenRouter took 0.9-1.3 s against 450 ms, so every turn timed out
        // and nothing was learnt). A later answer is kept, marked late.
        let act_within = Duration::from_millis(u64::from(cfg.decisions.turn_setup.deadline_ms));
        // Acting, it is in time until the model speaks: nothing to mark late.
        let acts = cfg.decisions.turn_setup_mode(cfg.mode) == Mode::On;
        let ctx = DecisionContext {
            session_id: Some(sid.to_string()),
            interpret: Some(&interpret),
            act_within: (!acts).then_some(act_within),
            logged: Some(logged),
        };
        let local = cfg.backends.first().map(|b| b.kind) == Some(BackendId::Local);
        let wait = if local { LOCAL_WAIT } else { SHADOW_WAIT };
        let deadline = act_within.max(wait);
        let cancel = CancellationToken::new();
        let kind = DecisionKind::TurnSetup;
        let gatekeeper = runtime.gatekeeper();
        gatekeeper
            .decide_with(kind, state, &questions, deadline, &cancel, &ctx)
            .await;
        let wanted = answered.get().map_or(&[][..], Vec::as_slice);
        if facts.turn_over.is_cancelled() {
            return;
        }
        if acts {
            self.offer_tools(sid, tools_to_load(wanted)).await;
        }
        let acting = cfg.decisions.superpowers_mode(cfg.mode) == Mode::On;
        // A turn that ends between this check and the lock inside
        // `deliver_superpowers` still gets the note, on its next request: it is
        // sticky by design, so a late yes is delivered next turn, not lost.
        if acting && wanted.iter().any(|a| a == "superpowers") {
            self.deliver_superpowers(sid).await;
        }
    }

    /// Hands tools to the session's agent, which may be mid-turn (its lock
    /// held), so this goes through the handle.
    async fn offer_tools(&self, sid: &SessionId, tools: Vec<Vec<String>>) {
        if tools.is_empty() {
            return;
        }
        let entries = self.entries.lock().await;
        if let Some(entry) = entries.get(sid) {
            entry.early_tools.offer(tools);
        }
    }
}

impl SessionManager {
    /// Called as a turn that began at `since` finishes: labels its own row
    /// with what the turn actually did (plan §15.1, step 2.4). Spawned; a
    /// quick turn ends before Jev's answer lands, and `row` waits for that.
    pub fn label_turn_setup(
        self: &Arc<Self>,
        session_id: &SessionId,
        since: f64,
        mut row: UnboundedReceiver<i64>,
    ) {
        let (store, sid) = (Arc::clone(&self.store), session_id.clone());
        let turn = since..=regent_store::now_epoch();
        tokio::spawn(async move {
            if let Some(row) = row.recv().await {
                tokio::task::spawn_blocking(move || write_label(&store, row, &sid, &turn));
            }
        });
    }
}

/// Labels decision `row` with the tools used in `sid` during `turn`. Best
/// effort, and nothing to do for a fallback: it has no answers to score.
fn write_label(
    store: &regent_store::Store,
    row: i64,
    sid: &SessionId,
    turn: &RangeInclusive<f64>,
) -> Option<()> {
    let decided = store.unlabelled_gatekeeper_decision(row).ok()??;
    let answers: Value = serde_json::from_str(decided.answers_json.as_deref()?).ok()?;
    let messages = store.get_conversation(sid).ok()?;
    let calls: Vec<(&str, Value)> = messages
        .iter()
        .filter(|m| turn.contains(&m.timestamp))
        .flat_map(|m| &m.message.tool_calls)
        .map(|c| {
            (
                c.name.as_str(),
                serde_json::from_str(&c.arguments).unwrap_or(Value::Null),
            )
        })
        .collect();
    let label = turn_setup_label::label(&answers, &calls).to_string();
    store
        .label_gatekeeper_decision(row, &label, turn_setup_label::SOURCE)
        .ok()
        .map(|_| ())
}

#[cfg(test)]
#[path = "tests/turn_setup.rs"]
mod tests;

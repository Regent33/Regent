//! What the agent's in-process `regent` tool may run (research finding 17).
//!
//! The tool forwards a method straight into the deacon's dispatcher, the one
//! every client drives. It used to refuse seven lifecycle methods and allow the
//! rest — so each method added to the router became agent-reachable without
//! anyone deciding it should (`pty.*` shipped with a comment saying the agent
//! could not reach it). This table is **default-deny**: a method not listed
//! here is refused, and a test holds the table against the router, so a new
//! method fails CI until someone classifies it.

/// Who is driving a dispatcher.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Caller {
    /// A client over stdio (the CLI, the app, the voice server): the owner.
    #[default]
    Owner,
    /// The agent's `regent` tool. `untrusted` = this session's messages come
    /// from outside users (a chat platform, a webhook, or `REGENT_SANDBOX`).
    Agent { untrusted: bool },
}

impl Caller {
    #[must_use]
    pub fn is_agent(self) -> bool {
        matches!(self, Caller::Agent { .. })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Access {
    /// Read-only and private-data-free: any session's agent.
    Any,
    /// The owner's own (trusted) sessions only.
    Trusted,
    /// Never the agent: drives a live turn, answers an approval, opens a shell,
    /// writes keys through the App's surface, or moves the agent's own jail.
    Owner,
}

use Access::{Any, Owner, Trusted};

#[rustfmt::skip]
const METHODS: &[(&str, Access)] = &[
    ("health", Any), ("version", Any), ("commands.list", Any), ("tools.list", Any),
    ("skills.list", Any), ("skills.view", Any), ("model.get", Any), ("model.list", Any),
    ("providers.catalog", Any),
    ("update.status", Trusted), ("status.get", Trusted), ("insights.get", Trusted),
    ("usage.get", Trusted),
    // Whether other people reach Regent through a messaging app is the owner's.
    ("gateway.status", Trusted), ("gateway.set", Owner),
    ("persona.get", Trusted), ("persona.set", Trusted),
    ("profile.list", Trusted), ("profile.create", Trusted), ("profile.switch", Trusted),
    // Deleting a profile erases what it knows about the owner, like `memory.forget`.
    ("profile.rename", Trusted), ("profile.delete", Owner),
    // Photos, in full: nothing for the agent's context.
    ("picture.list", Owner), ("picture.set", Owner),
    ("kanban.create", Trusted), ("kanban.list", Trusted), ("kanban.show", Trusted),
    ("kanban.assign", Trusted), ("kanban.edit", Trusted), ("kanban.set_status", Trusted),
    ("kanban.start", Trusted), ("kanban.stop", Trusted), ("kanban.send_back", Trusted), ("kanban.tell", Trusted),
    ("kanban.archive", Trusted), ("kanban.unarchive", Trusted),
    // Saying a result is good, and taking a card off the board, is a person's.
    ("kanban.accept", Owner), ("kanban.remove", Owner),
    ("agents.list", Trusted), ("agents.show", Trusted), ("agents.set", Trusted),
    ("agents.remove", Trusted), ("agents.notes", Trusted),
    // What Regent wants an agent to know waits for the owner's yes, which is
    // theirs to give: a page he read must not end up as something it believes.
    ("agents.remember", Trusted), ("agents.keep_note", Owner), ("agents.forget_note", Owner),
    ("skills.create", Trusted), ("skills.opt_out", Trusted), ("skills.opt_in", Trusted),
    ("memory.pending", Trusted), ("memory.reject", Trusted), ("memory.list", Trusted),
    ("memory.graph", Trusted), ("memory.pin", Trusted), ("memory.unpin", Trusted),
    // Erasing the owner's data is theirs to do (critic round 3 #12); the
    // agent forgets through its own memory tool, which follows trust.
    ("memory.forget", Owner),
    // Adding spends money and opens any file. Pages are text from outside, and
    // only the `library` tool hands them over marked as that (ADR-051).
    ("library.add", Owner), ("library.list", Owner), ("library.show", Owner),
    ("library.graph", Owner), ("library.check", Owner),
    ("model.set", Trusted), ("providers.list", Trusted), ("providers.models", Trusted),
    ("providers.test", Trusted), ("providers.local", Trusted), ("providers.remove", Owner), ("providers.prices", Trusted), ("mom.run", Trusted),
    // Whose account it is, and what it may be used for, is the owner's.
    ("chatgpt.sign_in", Owner), ("chatgpt.sign_out", Owner), ("chatgpt.status", Owner),
    ("generation.local", Trusted),
    // config.set is further limited by `owner_only_changes`; config.get masks
    // the HTTP token for the agent.
    ("config.get", Trusted), ("config.set", Trusted), ("env.list", Trusted),
    ("voice.status", Trusted), ("voice.models", Trusted), ("voice.set", Trusted),
    ("voice.ensure_models", Trusted), ("voice.test", Trusted),
    // The call voice: reading the choice is harmless; changing it, listing
    // or testing spends the owner's key and sends replies to a third party.
    ("voice.live", Owner), ("voice.live_set", Owner),
    ("voice.call_voice", Trusted), ("voice.call_voice_set", Owner),
    ("voice.gender", Trusted), ("voice.gender_set", Owner),
    ("voice.call_voice_test", Owner), ("voice.voices", Owner),
    // The call's listening, likewise: changing or testing it sends the
    // owner's voice to a third party on the owner's key.
    ("voice.call_listen", Trusted), ("voice.call_listen_set", Owner),
    ("voice.call_listen_test", Owner),
    // Regent anywhere: whether Ctrl + Alt hears the owner and reads the
    // screen from any app. Only the owner turns that on.
    ("voice.anywhere", Trusted), ("voice.anywhere_set", Owner),
    ("cron.list", Trusted), ("cron.add", Trusted), ("cron.remove", Trusted),
    ("cron.set_enabled", Trusted), ("cron.run", Trusted), ("cron.edit", Trusted),
    ("job.list", Trusted), ("job.get", Trusted), ("job.cancel", Trusted),
    ("job.steer", Trusted), ("job.pause", Trusted), ("job.resume", Trusted),
    // Undo rewrites the owner's files from Regent's copies: theirs to run.
    ("job.diff", Trusted), ("job.undo", Owner),
    ("session.list", Trusted), ("session.history", Trusted), ("session.export", Trusted),
    ("session.search", Trusted), ("session.rename", Trusted), ("session.pin", Trusted),
    ("session.archive", Trusted), ("session.delete", Owner),
    ("session.backfill_titles", Trusted),
    // Chats the owner had with other tools: theirs to bring in and take out.
    ("import.list", Owner), ("import.start", Owner), ("import.undo", Owner),
    ("context.budget", Trusted), ("profile.estimate", Trusted), ("profile.report", Trusted),
    ("artifacts.list", Trusted), ("artifacts.get", Trusted), ("artifacts.delete", Owner),
    // Regent Create's page: reading is harmless; restoring and exporting write
    // into the owner's project folders (artifacts/create), so they stay the
    // owner's. A chat platform's projects live apart, in artifacts/chat/create.
    ("create.list", Trusted), ("create.get", Trusted),
    ("create.archive", Owner), ("create.delete", Owner),
    ("create.restore", Owner), ("create.export", Owner),
    ("image.get", Trusted), ("workspace.get", Trusted), ("logs.tail", Trusted), ("logs.note", Owner),
    ("git.status", Trusted), ("git.diff", Trusted),
    // The Gatekeeper layer (ADR-047): the agent may read its status; settings,
    // tests and benches are the owner's (they send data and spend money).
    ("gatekeeper.status", Trusted), ("gatekeeper.set", Owner), ("gatekeeper.test", Owner),
    ("gatekeeper.bench", Owner),
    // Phase 2: reading the evidence is fine; labels are the owner's eval set.
    ("gatekeeper.ledger", Trusted), ("gatekeeper.why", Trusted), ("gatekeeper.report", Trusted),
    ("gatekeeper.label", Owner),
    // The live turn and the human's side of the approval channel.
    ("session.create", Owner), ("session.resume", Owner), ("prompt.submit", Owner),
    ("attachment.put", Owner), ("code.plan", Owner), ("code.start", Owner),
    ("turn.interrupt", Owner), ("approval.respond", Owner), ("question.respond", Owner),
    // Sets up a session's next turn and reads the screen (Regent anywhere).
    ("session.prefetch", Owner),
    ("turn.instant", Owner), ("turn.ahead", Owner), ("turn.head_start", Owner),
    ("turn.record", Owner),
    // The names of the owner's open apps, and which are kept from Regent.
    ("screen.hidden", Owner),
    ("session.rewind", Owner), ("session.compact", Owner),
    ("session.aside", Owner),
    // Words into a running turn, a copy of a chat, and its files put back.
    ("session.steer", Owner), ("session.branch", Owner), ("session.files", Owner),
    ("session.rollback", Owner),
    // Staged memory from outside users waits for the owner, not the agent.
    ("memory.approve", Owner),
    // Keys: the App's surface. The agent has `manage_keys` (writes refused in
    // untrusted sessions), so these are a second, unchecked path.
    ("env.set", Owner), ("env.unset", Owner), ("env.activate", Owner), ("env.check", Owner),
    // Moving a key between vars writes the owner's secrets file.
    ("keys.migrations", Owner), ("keys.move", Owner),
    // The coding panel's own file/shell/git surface. The agent has jailed,
    // rule-checked tools for all of it; these would skip the jail and rules.
    ("workspace.set", Owner), ("workspace.tree", Owner), ("workspace.read", Owner),
    ("workspace.write", Owner), ("workspace.create", Owner),
    ("pty.open", Owner), ("pty.write", Owner), ("pty.resize", Owner), ("pty.close", Owner),
    ("git.commit", Owner), ("git.push", Owner),
    // Part H: the agent may read what protects it; switching its sandbox off,
    // widening its network and removing the labels are the owner's.
    ("mcp.credential", Owner), ("mcp.authorize", Owner), ("mcp.finish", Owner),
    ("mcp.edit", Owner),
    // Names only; the addresses and commands in `mcp.list` are the owner's.
    // `connectors.add` answers with a plan and changes nothing. The steps are
    // the engine's, as the owner, after a person's yes (`connect_for_them`).
    ("connectors.list", Trusted), ("connectors.add", Trusted),
    ("mcp.list", Owner), ("mcp.add", Owner), ("mcp.connect", Owner),
    ("mcp.set", Owner), ("mcp.disconnect", Owner), ("mcp.remove", Owner),
    ("sandbox.status", Trusted), ("sandbox.set", Owner), ("sandbox.allow", Owner),
    ("sandbox.deny", Owner), ("sandbox.unlabel", Owner), ("sandbox.builds_off", Owner),
    ("sandbox.vm_setup", Owner), ("sandbox.vm_remove", Owner),
];

/// Why `caller` may not run `method`, or `None` when it may.
#[must_use]
pub fn refusal(caller: Caller, method: &str) -> Option<String> {
    let Caller::Agent { untrusted } = caller else {
        return None;
    };
    let access = METHODS.iter().find(|(m, _)| *m == method).map(|(_, a)| *a);
    match access {
        Some(a) if open(a, untrusted) => None,
        Some(Trusted) => Some(format!(
            "'{method}' isn't available here: this session's messages come from outside \
             users, so the agent may only read status. The owner can run it from the \
             Regent CLI or app."
        )),
        Some(_) => Some(format!(
            "'{method}' is owner-only: the agent can't run it. Tell the user the exact \
             `regent` command or app setting to use instead."
        )),
        None => Some(unknown(method, untrusted)),
    }
}

fn open(access: Access, untrusted: bool) -> bool {
    access == Any || (access == Trusted && !untrusted)
}

/// A method that doesn't exist (the router test holds the table to it): say
/// so and name what this caller may run in that family, so a guessed name
/// (`agents.create`) turns into the real one (`agents.set`) instead of a
/// dead end. "owner-only" sent a model to the terminal, which refuses too.
fn unknown(method: &str, untrusted: bool) -> String {
    let (family, verb) = method.split_once('.').unwrap_or((method, ""));
    let runnable: Vec<&str> = METHODS
        .iter()
        .filter(|(m, a)| m.split_once('.').is_some_and(|(f, _)| f == family) && open(*a, untrusted))
        .map(|(m, _)| *m)
        .collect();
    let mut text = format!("'{method}' isn't a Regent method.");
    if runnable.is_empty() {
        text.push_str(" Use one from this tool's description.");
        return text;
    }
    let makes = ["create", "add", "new", "make", "save", "update", "edit"].contains(&verb);
    let maker = ["create", "add", "set"]
        .iter()
        .map(|v| format!("{family}.{v}"))
        .find(|m| runnable.contains(&m.as_str()));
    if let Some(maker) = maker.filter(|_| makes) {
        text.push_str(&format!(" To make one, use '{maker}'."));
    }
    text.push_str(&format!(
        " In '{family}' you can run: {}.",
        runnable.join(", ")
    ));
    text
}

/// Every classified method — for the test that holds this table to the router.
pub fn classified() -> impl Iterator<Item = &'static str> {
    METHODS.iter().map(|(m, _)| *m)
}

#[cfg(test)]
#[path = "tests/admin_policy.rs"]
mod tests;

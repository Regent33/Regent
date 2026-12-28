//! Tool selection rules used when a session starts.

impl super::SessionManager {
    /// Switches exactly these tools off, in open chats too (`tools.disabled`).
    pub fn switch_off(&self, tools: Vec<String>) {
        self.switches.set(tools);
    }
}

/// Usage window for adaptive tool tiering (SPL §3.5): a tool invoked at least
/// once inside it keeps its schema resident; unused tools defer until
/// `load_tools` (or a direct call) promotes them.
pub(super) const AUTO_TIER_WINDOW_DAYS: f64 = 30.0;

/// Which tools have not earned their schema's place in every request.
///
/// Residency is priced against turns rather than granted for any use at all.
/// The old rule was "did this tool appear in the window", which is not a
/// threshold: one call in a month kept a full schema resident on every turn for
/// the next thirty. Measured on a real store — 4,152 turns in 30 days —
/// `create_document` spent ~6.2M tokens that way to serve 21 calls, roughly
/// 296k tokens per use, against a `load_tools` hop costing tens.
///
/// Unused is always unearned; otherwise a tool must fall **below** the bar to
/// lose residency, not merely reach it. Landing exactly on the bar keeps a tool
/// — checking this against the real store, `open_url` sat on precisely that
/// boundary, and it is pinned in the default config for the express reason that
/// a `load_tools` round trip is one weak models do not make. A policy whose
/// edge case reintroduces a known regression has the edge case wrong.
///
/// At `min_share = 0.0` the bar is 0, so only genuinely unused tools defer —
/// exactly the old behaviour, which is what makes 0.0 a real escape hatch.
///
/// Pinned tools are removed by the caller, not here: this answers "did it earn
/// its place", and pinning is a separate decision about tools the model must
/// see whether they earned it or not.
///
/// Split out of `build` because it is the whole of the policy and the only part
/// worth testing on its own; the rest of that method needs a store, a provider
/// and a live catalog.
pub(super) fn unearned(
    names: impl IntoIterator<Item = String>,
    used: &std::collections::HashMap<String, u32>,
    turns: u32,
    min_share: f64,
) -> Vec<String> {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let bar = (f64::from(turns) * min_share.max(0.0)).floor() as u32;
    names
        .into_iter()
        .filter(|name| {
            let uses = used.get(name).copied().unwrap_or(0);
            uses == 0 || uses < bar
        })
        .collect()
}

pub(super) fn must_stay_resident(name: &str, voice_session: bool, outside: bool) -> bool {
    matches!(name, "kanban" | "computer_use")
        // A messaging app's prompt tells the model to call it for every file.
        || (outside && name == "send_file")
        // Butler Point: "where's Export?" is a direct call intent, and a
        // `load_tools` hop is one weak voice models skip; chat keeps it deferred.
        || (voice_session && matches!(name, "play" | "show_media" | "control_app" | "point_at" | "camera_capture" | "vision_analyze"))
}

/// ADR-038 P0(b): the `light` candidate profile's pinned tools — kept
/// resident every turn regardless of usage history; everything else defers
/// to the `load_tools` index. `code_task` stays pinned so the escalation
/// trigger (P2, not yet implemented) is always visible. `load_tools` itself
/// isn't listed here: `ToolCatalog::defer` auto-registers it whenever
/// anything is deferred (see `regent_tools::application::catalog::tiering`).
/// Since P1 this IS the plain-chat catalog (`tools.light_profile` gates it);
/// P2's escalation swaps an affected session back to the full profile.
pub(super) const LIGHT_PINNED: &[&str] = &[
    "memory_search",
    // The save half of memory. Deferred, "remember this" needed a load_tools
    // escalation weak models never make — in-session learning silently died
    // on light chats (owner repro 2026-07-17). The background review loop
    // covers persona updates; interactive saves need the tool resident.
    "memory",
    // Explicit durable identity/preferences must land in the structured
    // profile immediately. Deferring this tool made weak light-profile models
    // choose `memory` and then falsely claim the persona had been updated.
    "update_persona",
    "session_search",
    // Episodic recall's browse half: "what did we do today?" has no keywords
    // for session_search — without session_list resident, a light chat
    // answered it with "no past sessions" (owner repro 2026-07-17).
    "session_list",
    "current_time",
    // Media requests are direct actions. Deferring `play` made small models
    // mistake song titles for skill names or stall after `load_tools`.
    "play",
    // "pull up <site>" is the same kind of direct action; tiny schema.
    "open_url",
    // Browser/app automation is a direct intent, not an obscure capability.
    // The stable CAPABILITIES segment already says to use it and never deny
    // screen control when it is present. Hiding its schema under light made
    // the model do exactly that, then recover only after the user reminded it
    // and it called load_tools (owner repro 2026-08-17). It is registered only
    // when REGENT_COMPUTER_USE enables it, so this costs nothing when absent.
    "computer_use",
    // The skills index caps itself and points overflow at skills_list. With
    // that tool deferred, the prompt advertised a discovery path weak models
    // could not follow in light chat.
    "skills_list",
    "skill_view",
    "code_task",
    // Every task request now files a board card (see SYSTEM_PROMPT). A rule
    // that fires on EVERY task cannot sit behind a `load_tools` round trip
    // weak light-profile models routinely skip — it would silently never run.
    "kanban",
    // Same reasoning, measured: SYSTEM_PROMPT tells the model that several
    // INDEPENDENT asks in one message must run in parallel through ONE
    // delegate_task call. Deferred, that rule needed two hops a weak model does
    // not make (`load_tools`, then the call), so multi-task requests quietly ran
    // serially or not at all — 6 delegate sessions against 179 background ones
    // on the owner's store. The schema is 628 chars / ~170 tokens, an order of
    // magnitude under `create_document`'s ~1.5k, which is why THAT one must keep
    // deferring and this one need not. Identical trade to `open_url` above.
    "delegate_task",
    // What most pieces of work begin with. Left out, they saved a few hundred
    // tokens a question and cost a whole model call to fetch: 9,400 tokens and
    // two to three seconds, in 16 of 24 benchmark runs (2026-12-28). Those runs
    // fetched the first two 12 times each, these two 4 and 3 times, and any
    // other tool twice at most.
    "read_file",
    "glob",
    "search_files",
    "terminal",
];

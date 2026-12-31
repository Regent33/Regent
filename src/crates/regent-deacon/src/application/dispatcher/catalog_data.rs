//! Static dispatcher data: the curated model catalog and the RPC command
//! listing. Split from `dispatcher/mod.rs` (file-size rule).

use crate::domain::config::{ProviderKind, ProviderModels};
use serde_json::{Value, json};

/// Known Claude models offered by `model.list` (id, display name): the
/// Anthropic kind's curated catalog itself, so the two can't drift (this was a
/// hand-kept copy that stopped at Opus 5). `model.set` accepts any string, so
/// custom/self-hosted ids still work — this is the menu, not an allowlist.
pub(crate) fn model_catalog() -> Vec<(&'static str, String)> {
    ProviderKind::Anthropic
        .default_models()
        .iter()
        .map(|id| (*id, display_name(id)))
        .collect()
}

/// `claude-opus-5-5` → "Claude Opus 5.5": words capitalised, the version's
/// numbers joined by dots.
fn display_name(id: &str) -> String {
    let (words, numbers): (Vec<&str>, Vec<&str>) = id
        .split('-')
        .filter(|part| !part.is_empty())
        .partition(|part| !part.bytes().all(|b| b.is_ascii_digit()));
    let mut name: Vec<String> = words
        .iter()
        .map(|w| w[..1].to_ascii_uppercase() + &w[1..])
        .collect();
    if !numbers.is_empty() {
        name.push(numbers.join("."));
    }
    name.join(" ")
}

/// The in-chat `/` slash menu, mirrored from the CLI's slash surface
/// (`src/regent-cli/src/app/config/commands.ts::SLASH_COMMANDS`) so the desktop
/// advertises the same set the terminal does. Each row carries an additive
/// `executable` flag: `true` when the deacon has a JSON-RPC path that fulfils
/// the command (the desktop can run it), `false` for controls the UI handles
/// locally or terminal-only tools it can only explain — so the UI routes or
/// explains instead of firing an RPC that would fail. Extra fields are ignored
/// by older clients (they read only `name`/`description`).
pub(crate) fn commands_list() -> Value {
    json!([
        // Chat controls.
        {"name": "btw", "description": "Ask a side question while Regent works", "executable": true},
        {"name": "steer", "description": "Tell Regent something while it works", "executable": true},
        {"name": "goal", "description": "Keep working until a goal is met", "executable": true},
        {"name": "subgoal", "description": "Add something to the running goal", "executable": true},
        {"name": "plan", "description": "Read first and propose a plan", "executable": true},
        {"name": "review", "description": "Get an independent review of the work", "executable": true},
        {"name": "branch", "description": "Copy this chat to try something else", "executable": true},
        {"name": "rollback", "description": "Put back the files the last turn changed", "executable": true},
        {"name": "mcp", "description": "Manage MCP connectors in Settings or the CLI", "executable": false},
        {"name": "help",      "description": "List commands and usage",              "executable": false},
        {"name": "new",       "description": "Start a fresh conversation",           "executable": true},
        {"name": "clear",     "description": "Clear the conversation",               "executable": false},
        {"name": "stop",      "description": "Interrupt the running turn",           "executable": true},
        {"name": "approve",   "description": "Approve the pending action",           "executable": true},
        {"name": "deny",      "description": "Deny the pending action",              "executable": true},
        // Session / knowledge.
        {"name": "status",    "description": "Regent + provider status",             "executable": true},
        {"name": "sessions",  "description": "List or resume sessions",              "executable": true},
        {"name": "memory",    "description": "Browse and manage memory",             "executable": true},
        {"name": "learn",     "description": "Teach Regent a new skill",             "executable": true},
        {"name": "init",      "description": "Write AGENTS.md for this project",     "executable": true},
        {"name": "create",    "description": "Make a motion, mockup or prototype",   "executable": true},
        {"name": "with",      "description": "Use provider/model for one task",       "executable": true},
        {"name": "skills",    "description": "List available skills",                "executable": true},
        {"name": "insights",  "description": "Everything Regent used, and where it went", "executable": true},
        {"name": "usage",     "description": "Tokens and price: this chat, today, 7 days", "executable": true},
        {"name": "context",   "description": "How full this chat is, and with what", "executable": true},
        {"name": "compact",   "description": "Sum up the older part of this chat",   "executable": true},
        {"name": "gatekeeper", "description": "Is Jev on, and is it healthy",        "executable": true},
        {"name": "why",       "description": "Jev's latest decision, and why",      "executable": true},
        // Board.
        {"name": "kanban",    "description": "View and manage the board",            "executable": true},
        {"name": "agents",    "description": "Your agents for tasks on the board",   "executable": true},
        {"name": "swarm",     "description": "Several agents on one request (on, off, how many)", "executable": true},
        // Model / tools / providers.
        {"name": "model",     "description": "Show or set the model",                "executable": true},
        {"name": "providers", "description": "Manage model providers",               "executable": true},
        {"name": "tools",     "description": "List or toggle tools",                 "executable": true},
        {"name": "keys",      "description": "Manage provider API keys",             "executable": true},
        // Persona.
        {"name": "profile",   "description": "Your profile's character",             "executable": true},
        {"name": "soul",      "description": "Show or edit the soul",                "executable": true},
        {"name": "about",     "description": "Show or edit the about",               "executable": true},
        // Config / ops.
        {"name": "config",    "description": "Show configuration",                   "executable": true},
        {"name": "voice",     "description": "Voice (ASR/TTS): setup, enable, status", "executable": true},
        {"name": "cron",      "description": "Schedule recurring tasks",             "executable": true},
        {"name": "version",   "description": "Show the version",                     "executable": true},
        // No deacon RPC path — UI must route to a terminal or explain.
        {"name": "space",     "description": "A separate Regent with its own home",  "executable": false},
        {"name": "gateway",   "description": "Start/stop the messaging gateway",     "executable": false},
        {"name": "auth",      "description": "Manage gateway authorization",         "executable": false},
        {"name": "logs",      "description": "Tail deacon logs",                     "executable": false},
        {"name": "doctor",    "description": "Diagnose configuration",               "executable": false},
        {"name": "security",  "description": "Review security settings",             "executable": false},
    ])
}

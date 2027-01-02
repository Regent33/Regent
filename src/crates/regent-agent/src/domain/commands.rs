//! Model commands: a slash command the live session carries out with its own
//! tools. One pure rewrite turns the message into the instruction, so every
//! surface that submits prompts (CLI, Desktop, chat platforms, webhooks) gets
//! the command for free by calling [`rewrite_command`] before the turn.
//! `/learn` and `/init` write durable instructions (a skill, `AGENTS.md`), so
//! only a trusted surface (Desktop, CLI) gets them; `/create`, `/plan` and
//! `/review` work everywhere.

use super::create_command::create_prompt;
use super::work_commands::{plan_prompt, review_prompt};

/// The instruction for a model command, with whatever followed
/// the command; `None` when the text is not a model command. An untrusted
/// surface (chat platforms, webhooks, REST) gets `None` for `/learn` and
/// `/init`, so the text reaches the model as plain words.
#[must_use]
pub fn rewrite_command(text: &str, trusted: bool) -> Option<String> {
    let text = text.trim_start();
    let after = |command: &str| {
        text.strip_prefix(command)
            .filter(|rest| rest.is_empty() || rest.starts_with(char::is_whitespace))
            .map(str::trim)
    };
    let owner_only = |command: &str| after(command).filter(|_| trusted);
    owner_only("/learn")
        .map(learn_prompt)
        .or_else(|| owner_only("/init").map(init_prompt))
        .or_else(|| after("/create").map(create_prompt))
        .or_else(|| after("/plan").map(plan_prompt))
        .or_else(|| after("/review").map(review_prompt))
}

/// The `/init` prompt: read the project, then write (or update) its
/// `AGENTS.md`, which a new session in this folder reads first. The write
/// goes through `write_file`, so it asks for approval like any other.
fn init_prompt(focus: &str) -> String {
    let focus = if focus.is_empty() {
        String::new()
    } else {
        format!("\n\nThe user adds: {focus}")
    };
    format!(
        "Write this project's AGENTS.md: the notes a coding agent reads before \
         working here. It goes at the root of the folder you are working in.\n\n\
         1. READ first, change nothing: the top-level listing, the README, the \
         build and test config (package.json, Cargo.toml, pyproject.toml, \
         Makefile, go.mod, CI workflows), and any AGENTS.md, CLAUDE.md, \
         REGENT.md, .cursorrules or CONTRIBUTING already there.\n\
         2. WRITE AGENTS.md, under 80 lines, with only the sections you found \
         real facts for: what the project is (two lines); build, test, lint and \
         run, as exact commands copied from the config, never guessed; the \
         folders that matter, one line each; conventions the repo states or \
         enforces; gotchas its docs or config warn about.\n\
         3. Nothing you didn't read in a file. No secrets, tokens, usernames or \
         paths from this machine. If AGENTS.md exists, update it: keep what is \
         still true and fix what isn't.\n\
         4. What is meant for Regent alone and not for other agents goes into \
         REGENT.md, and only if the user asked for such a thing: it is read \
         after AGENTS.md and has the last word.\n\
         5. Reply with the path and one line on what each section covers.{focus}"
    )
}

/// The `/learn` prompt: one instruction block that turns whatever the user
/// described — a directory, a URL, this very conversation, pasted notes —
/// into a durable skill via `skill_manage`. The naming/description standards
/// are ENFORCED by the tool itself (`regent_skills::library` rejects
/// violations with actionable errors), so the prompt teaches the shape and
/// the boundary guarantees it — a sloppy model cannot ship a malformed skill.
fn learn_prompt(topic: &str) -> String {
    let source = if topic.is_empty() {
        "what we did together in THIS conversation (read it back — the workflow, \
         corrections, and fixes above are the source material)"
            .to_owned()
    } else {
        format!("the following, as the user described it: {topic}")
    };
    format!(
        "Learn a durable skill from {source}.\n\n\
         1. GATHER with the tools you have: read_file/search_files for paths, \
         web_fetch for URLs, session history for \"what we just did\", the text \
         itself for pasted notes. If skill tools aren't loaded, load_tools first.\n\
         2. Check skills_list FIRST — patch an existing skill (skill_manage \
         action 'patch') when one covers this ground; create is the last \
         resort and must be class-level (\"debug flaky CI\", never \
         \"fix Tuesday's pipeline\").\n\
         3. AUTHOR via skill_manage. Standards (the tool REJECTS violations — \
         on an error, fix exactly what it names and retry):\n\
         - name: lowercase-hyphenated, no spaces.\n\
         - description: ONE sentence, ≤60 chars, ends with a period; states \
         the capability, never the implementation; no marketing words \
         (powerful, comprehensive, seamless, robust).\n\
         - body, in order: when to use (concrete trigger phrases) → \
         prerequisites (exact env vars, credentials) → procedure (numbered, \
         copy-paste-exact commands framed through YOUR tools: say read_file \
         not cat, search_files not grep, terminal for scripts) → pitfalls \
         (limits, things that look broken but aren't) → one verification \
         check that proves the skill worked.\n\
         - never write host-derived identity (usernames, paths with the \
         user's name) into a skill — skills get shared.\n\
         4. Reply with the skill name and one line on what it now covers. If \
         there is genuinely nothing durable to learn, say so and save nothing."
    )
}

#[cfg(test)]
#[path = "tests/commands.rs"]
mod tests;

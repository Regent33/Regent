# ADR-057: A coding task is one session, and a chat keeps its tools

**Status:** accepted · **Date:** 2026-12-28 · Changes ADR-027 (the way from a
chat into the coding harness) and takes back P2 of ADR-038 (light to full).

## Context

Forty benchmark runs on `gpt-6.1-terra` showed where the tokens went: nine
coding tasks read more than half of everything, over 300,000 tokens each, and
only 68 to 75 of 100 came from the provider's cache. Another agent had 91. A
pretend model that records each request showed why, for a one-line change:

- A chat that hands a task over (`code_task`) started a read-only session for a
  plan, then a new session that read the project again. Nobody was shown the plan.
- Both were gone through for things to remember, though only the chat holds the
  user's own words. That made nine requests for one line.
- Each request of the coding session carried the board, the camera, the mouse,
  the music and the list of commands the user can type.
- After `load_tools`, `code_task` or `delegate_task` the chat was switched to the
  full profile. That brought five more tools, and the provider read the whole
  chat again at the full price.

## Decision

- **From a chat, one session does the whole task:** look, change, test, report.
  Snapshot, tests, up to two repairs and taking the change back stay as they were.
- **The chat's next coding task goes on in the same session** (since 29 December), as long as folder and skill are
  the same and nothing was taken back. A new one read the whole project again: 40,000 tokens for a second small change.
- **The user's message goes along as they wrote it.** The model used to type it out
  again. It adds only what the message doesn't say.
- **`regent code` and the App's code page keep both steps.** There the user reads
  the plan and says yes.
- **Only what the user said is reviewed for memory:** the chat, and the run that
  follows a plan the user approved.
- **A coding session starts with 13 tools for code** (and `todo_write`,
  `ask_user`, `load_tools`) and without the command list. `load_tools` still
  brings every other tool.
- **A chat keeps the profile it was born with.** Loaded tools stay loaded.

## Consequences

- A plan no longer appears before a task that a chat hands over. The steps show
  as they happen, and the report says what changed.
- Chats that were switched before this change stay on the full profile.
- What a coding session learns on the way, such as how a project is built, is
  kept only if it is in the report or the user said it.

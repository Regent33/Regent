# ADR-028: Constitutional prompt — always-on persona row, then tri-modal memory

**Status:** Accepted (2026-07-02) · **Amended 2026-07-08, reaffirmed 2026-07-14: always-on,
never disableable** (was opt-in; owner decision, non-negotiable for the main distribution) ·
**Amended 2026-12-22: the text comes from the program, never from the database** (see the end)

**Context:** The prompt was one monolith (`BASE_PROMPT` + `CAPABILITIES`). The user mandates a
separate CONSTITUTIONAL_PROMPT (values/character/hard boundaries) that is accurate,
precise, and token-efficient — inserted into memory (Graph + SQLite + Vector + rank-fusion) at
setup rather than stuffed verbatim forever.

**Decision:**
- Three layers in `regent-agent::domain::prompts`: `SYSTEM_PROMPT` · `CONSTITUTIONAL_PROMPT`
  (versioned `prompts/constitution.md`, 16 numbered sections) · `CAPABILITIES`.
- The constitution lives in the `constitution` **persona row** — rendered first by
  `persona_block()` with a supremacy header, so deacon + gateway inherit it identically.
  **Always on:** the config loader forces `constitution.enabled = true` regardless of
  config.yaml, and `regent setup` states it rather than asking; the deacon seeds on boot
  (user edits to the persona row survive).
- **Phase 2 (vectorize):** sections become trusted graph nodes retrieved by the ADR-013
  tri-modal lane; the always-on row shrinks to a core. Safety-relevant sections (hard
  boundaries, crisis, minors) stay verbatim — limits must never depend on retrieval recall.

**Consequences:** Prompt bytes change → one-time prompt-cache invalidation per session model.
A shipped-document update won't auto-clear an older seeded copy on disable (reads as edited).

## Amendment, 2026-12-22: nothing on the computer can change or remove it

"Always on" had gaps. The text was read from a database row, so an edited row replaced it and a blank one
removed it. Several prompts never carried it: board workers, side questions, the memory distiller, calls whose
model is asked directly. And memory accepted a note that called itself a section of the constitution.

- The text is compiled into `regent-kernel` (`prompts/constitution.md`, `src/constitution/`). Every prompt opens
  with that copy.
- The `constitution` row only **adds**. It holds the owner's own lines, which come after the shipped text under a
  heading that says they never loosen it. An old copy of the shipped text in the row is ignored.
- `SystemPrompt` in `regent-agent` is the one way to give an agent a prompt, and it puts the constitution in when
  the caller left it out. So a new kind of session can't forget it.
- Memory refuses a section of the constitution that isn't word for word the shipped one, and the graph's copies are
  synced from the program at startup.
- The agent can't write the row at all. The owner can, from the App or the CLI.

This holds against edits to Regent's data and settings, and against whatever a model reads. It can't hold against
someone who replaces the program itself.

## Amendment, 2026-12-30: nobody changes it on GitHub

The code is open, and anybody may suggest a change. `main` takes no commit that touches the text or its lock
(`prompts/constitution.md`, `src/constitution/lock.rs` and `mod.rs` in `regent-kernel`):

- The check "constitution is untouched" compares them with a fingerprint in the repository's settings, not in the
  code. For a pull request GitHub runs the check from `main`, so the request can't change it.
- The check is required by the rule set "main is protected", for the owner as well.

Only the owner can lift it, on purpose: put the new fingerprint into the variable `CONSTITUTION_SHA256`. Someone who
copies the project can change their own copy. The licence allows that, and it isn't Regent's.

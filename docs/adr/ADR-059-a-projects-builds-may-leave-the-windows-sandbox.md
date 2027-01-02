# ADR-059: A project's own builds may leave the Windows sandbox

**Status:** accepted (the owner, 30 December 2026), since ADR-066 only for a build that the sandbox stopped · Windows only (`regent-tools`, `infra/sandboxed/builds.rs`).

## Context

In the Windows sandbox `cargo`, `rustc` and every test runner that starts a second Node can't work: Windows refuses
them the names and pipes they need. Three ways around it were tried on 30 December and none worked for the programs
that a program starts. So Regent could write code on Windows and not check it. On macOS and Linux builds work inside.

## Decision

- A project's own build and test commands may run outside the sandbox after **one yes for that project**.
- **Which commands:** `cargo build`, `test`, `check`, `clippy`, `run`, `doc`, `bench`, `nextest`; the scripts `test`,
  `build`, `check`, `lint`, `typecheck`, `e2e`, `ci`, `verify`, `coverage` and `compile` of npm, pnpm, yarn and bun;
  `node --test`; `vitest`, `jest`, `playwright`, `mocha`, `ava` and `tsc`. With them at most `cd` inside the project,
  `&&`, and a command that shortens what they say. Anything unclear stays in the sandbox (`domain/builds.rs`).
- **Who says yes:** a person, on a card. Auto mode and `--yes` don't answer it. A no counts for that chat.
- **When it isn't offered:** in chats from messaging apps, in scheduled jobs, where nobody can be asked, and in Regent's
  own folder.
- **After something from outside was read** in the chat, every program is asked about again, as before. The yes for the
  project doesn't change that.
- The yes is `sandbox.builds_outside` in the settings. Only the owner can change it: Settings, Safety, or
  `regent sandbox builds off <folder>`.

## Consequences

- A build then has all the owner's rights, as in every other coding agent on Windows. It runs code of the project and of
  its dependencies, and Regent may have written some of it a moment ago. The card says so.
- Regent could put anything into such a script. After the yes it is his rules and the question after outside text
  that hold him, and no longer the sandbox.
- What a build changes isn't put back by the sandbox (git hooks, editor settings), and `/rollback` doesn't cover it.
- An older Regent doesn't know the setting and refuses the file. It is written only once a project has the yes.

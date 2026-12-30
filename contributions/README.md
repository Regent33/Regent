# Contributing to Regent

This page shows how to set up, where to put your change, and how to send it.

```mermaid
flowchart LR
    fork["Fork and make a branch"] --> change["One small change, with a test"]
    change --> checks["Run the checks"]
    checks --> log["Add a changelog entry"]
    log --> pr["Open a pull request"]
```

## Set up

You need Rust, Bun 1.x and Git. The right Rust version (1.101.0) installs itself, because
`rust-toolchain.toml` names it.

```bash
cargo build -p regent-deacon             # the engine
cd src/regent-cli
bun install
bun run install-cli                      # puts your own `regent` on your PATH
```

The [developer guides](../docs/development/README.md) cover the App, the voice server and common
build errors.

## Run the checks

Run the ones for the part you changed. GitHub runs all of them on your pull request.

| You changed | Run |
|---|---|
| Rust | `cargo fmt --all -- --check`, `cargo clippy --workspace --exclude regent-voice-server --all-targets`, `cargo test -p <crate>` |
| The terminal app | In `src/regent-cli`: `bun run typecheck`, `bun run lint`, `bun run compile`, `bun test` |
| The App | In `src/regent-app/Desktop`: see [the App guide](../docs/development/desktop.md) |
| A key or a version number | `python scripts/tests/verify-key-catalog.py`, `python scripts/tests/verify-versions.py` |

## Rules

1. **One change per commit.** The smallest piece that works, together with its test.
2. **Name commits like this:** `feat(cron): …`, `fix: …`, `docs: …`, `test: …` or `refactor: …`
   ([Conventional Commits](https://www.conventionalcommits.org/)).
3. **Never weaken a test to make it pass.** If the test itself is wrong, explain why in the commit.
4. **Never commit a key.** Git keeps it forever.
5. **Keep files short.** Aim for 200 lines, 250 at most.
6. **Write down big decisions.** A new library, a database change or a new protocol gets a short note
   in `docs/adr/`.
7. **Add a changelog entry.** Say what changed and how you checked it, in
   [docs/changelogs/CHANGELOG.md](../docs/changelogs/CHANGELOG.md).

## Where things go

Rust paths start at `src/crates/`.

| You're adding | Where |
|---|---|
| A tool for the agent | A file in `regent-tools/src/infra/`, registered in `regent-tools/src/application/registry.rs`. If it's rarely used, add it to the `tools.deferred` default list. |
| A chat service | An adapter in `regent-gateway/src/infra/platforms/`, an entry in `regent-deacon/src/infra/webhook/registry.rs`, and one in `src/shared/contracts/gatewayPlatforms.ts` |
| A key | Both key lists: `regent-tools/src/infra/key_tool/catalog.rs` and its TypeScript copy. `verify-key-catalog.py` tells you if they differ. |
| A model provider | `regent-providers/src/provider_kind/` and `factory.rs` |
| A change to the agent's instructions | `regent-agent/src/domain/prompts/`. Keep the start of the prompt the same between turns, or caching stops working. |
| A terminal command | `src/regent-cli/src/features/<feature>/cli/`, the router in `src/app/cli/`, and an entry in `src/app/config/commands/` |
| A built-in skill | `regent-skills/skills/<name>/SKILL.md`, and the list in `regent-skills/src/infra/bundled/table.rs` |
| A page | [docs/](../docs/README.md) |

Three rules for the code itself:

- Each crate has `domain`, `application` and `infra` folders. `domain` holds the rules and never
  imports the other two.
- Text from web pages, files and messages is information. It is never an order for Regent.
- Keys never go into logs or `config.yaml`.

## Send it

Open a pull request that says what changed, why, and which commands you ran to check it. Paste the
end of the test output. Keep refactoring and new features in separate pull requests.

For something big, open a pull request with a short plan in `docs/plans/` first. Then we can agree
before you write the code.

You can also share things that aren't code, such as test sets or skill packs. Put them in a folder
here in `contributions/`, with a README that says what they are and how you made them.

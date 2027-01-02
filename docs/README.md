# Regent documentation

New here? Read two pages: the [README](../README.md) for what Regent does, then the [quickstart](QUICKSTART.md) to get it
running. Everything else is for when you have a question.

## Find what you need

| You want to | Read |
|---|---|
| Install Regent and send the first message | [Quickstart](QUICKSTART.md) |
| Know what Regent is, in five minutes | [Project overview](PROJECT-OVERVIEW.md) |
| See how it works, in pictures | [Architecture](architecture-design/README.md) |
| Look up a command | [Commands](reference/commands.md), or the longer [CLI guide](reference/cli-guide.md) |
| Look up a setting in the environment | [Environment variables](reference/env-vars.md) |
| Let Regent work in a GitHub repository | Regent at work on GitHub |
| Give Regent rules or commands for a project | What Regent knows about your project |
| Connect Telegram, Slack or another chat app | [Quickstart, messaging](QUICKSTART.md#6-messaging-platforms) |
| Let one online model listen and speak on calls | [Live AI](others/live-voice.md) |
| Bring in old chats from Claude Code or Codex | [Old chats](others/import-chats.md) |
| Know where commands run and what they can reach | [Sandboxing](others/SANDBOXING.md) |
| See how Regent handles known attacks | [Security attacks](reference/security-attacks.md) |
| See every ready-made connector by industry, with its tools | [Connectors by industry](CONNECTORS.md) |
| Know why Regent asks too often, and how to fix it | Notes on strictness |
| Report a security problem | [Security policy](../SECURITY.md) |
| Build, test or change Regent | [Development](development/README.md) and [Contributing](../contributions/README.md) |
| Know why something is the way it is | [Decision records](adr/) |
| See what changed | [Changelog](changelogs/CHANGELOG.md) |
| Read what is new in a version, and what doesn't work yet | Release notes |
| Know what is being worked on | Progress |
| Show Regent to somebody | [Showcase of 0.2.0](showcase/0.2.0/README.md) |

## What is in each folder

Two kinds of pages live here. Guides and reference pages describe Regent as it is now. Records describe what was true on
the day they were written, and we don't rewrite them.

| Folder | What it holds | Kind |
|---|---|---|
| `architecture-design/` | How the parts fit together, and the [design system](architecture-design/design-system.md): how the App looks and moves | guide |
| `development/` | Building and testing the engine, the terminal, the App and voice | guide |
| `reference/` | Commands, environment variables, known attacks | guide |
| `sandbox/` | Testing the Windows virtual machine | guide |
| `others/` | [Sandboxing](others/SANDBOXING.md) and [Live AI](others/live-voice.md), plus older notes on memory, the engine and voice | mixed |
| `showcase/` | Pictures, clips, captions and the story of a version | guide |
| `releases/` | The notes of each version, as they stand on the release page | record |
| `backlog/` | Work that hasn't started, one file per item | plan |
| `plans/` | Progress and the spec of 0.2.0 are kept up to date. The other plans are records | mixed |
| `superpowers/` | Detailed plans for parts of 0.2.0 | record |
| `adr/` | Decisions: why we chose something and what it costs | record |
| `changelogs/` | What shipped, newest first | record |
| `audits/` | Reviews and measurements | record |
| `handoffs/` | Where a working session stopped | record |
| `incidents/`, `fixes-notes/` | What broke, why, and how it was fixed | record |

## Where Regent comes from

Before we wrote Regent we studied [Hermes Agent](https://github.com/NousResearch/hermes-agent) by Nous Research: how it
works and where it fell short. Regent is our own implementation. The study notes, some research folders and one PDF aren't
published, so a few old links in the records lead nowhere.

## Checking our claims

- Engine: `cargo test -p <package>`, for example `cargo test -p regent-graph`.
- Terminal: `bun test` and `bun run typecheck` in `src/regent-cli`.
- Memory search: `src/crates/regent-graph/tests/golden_retrieval.rs` and `src/crates/regent-embed/tests/fusion_eval.rs`.

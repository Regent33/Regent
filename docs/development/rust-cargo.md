# Rust engine

Everything written in Rust lives in `src/crates/`. A crate is Rust's word for a package. Together they
form one workspace, so you run every command below from the repository root.

The desktop App and Setup have Rust code too, in their own `src-tauri` folders. They are not part of this
workspace. See [Desktop App](desktop.md) and
[Building Regent Setup](../../src/regent-app/Installer/docs/BUILDING.md).

## The programs you can build

| Program | What it is |
|---|---|
| `regent-deacon` | The engine. `regent-deacon mcp` is the same program acting as an MCP server, and `regent mcp serve` starts it |
| `regent-gateway` | Answers in the messaging apps, with the same engine inside. Built with `-p regent-deacon`. Starts with `regent gateway start` |
| `regent-voice-server` | Speech on your own computer, and voice calls |
| `regent-sandbox-bridge` | A small helper for the Linux sandbox. Only shipped on Linux |
| `regent-guest` | Runs inside the sandbox's virtual machine. See the Windows VM guide |

A build puts them in `target/debug/`, or in `target/release/` with `--release`.

## Everyday commands

```bash
cargo build -p regent-deacon        # the engine only
cargo build --release -p regent-deacon -p regent-gateway
cargo build --workspace             # everything
cargo check --workspace --exclude regent-voice-server   # find type errors without building programs

cargo test -p regent-speech         # test one crate
cargo clippy -p regent-speech --all-targets   # look for mistakes
cargo fmt --all                     # format
```

Tests that need the network, a real browser or your own desktop are marked `#[ignore]`, so a normal run
skips them. This one downloads a model of about 90 MB:

```bash
cargo test -p regent-embed -- --ignored
```

If a test build runs out of memory, test the two biggest crates one at a time with fewer jobs:

```bash
cargo test -p regent-tools -j 4
cargo test -p regent-deacon -j 4
```

## The voice server's libraries

`regent-voice-server` uses a speech library called sherpa-onnx. It comes ready-made: the first build
downloads it, and ONNX Runtime from Microsoft with it, and checks both. The first build needs the internet,
later ones don't.

The finished program loads two libraries when it starts, `sherpa-onnx-c-api` and `onnxruntime`. Cargo puts
them beside it. If you copy the program somewhere else, copy them too, or it closes straight away. Windows
then reports 0xC0000135 and no other message.

Why sherpa-onnx stays at 1.13: from version 2 it can no longer work out how a word is pronounced, and Kokoro,
Regent's voice, would say nothing.

## Clean up

```bash
cargo clean                         # delete the whole target/ folder
cargo clean -p regent-deacon        # delete one crate's files
```

After a full clean, `regent` can't find the engine until you build it again.

## What CI checks

GitHub runs [`ci.yml`](../../.github/workflows/ci.yml) on every pull request and on every push to `main`.
It has nine jobs. Warnings count as errors.

| Job | Runs on | What it checks |
|---|---|---|
| `rust` | Linux | Format, clippy and all tests, without the voice server |
| `rust-windows` | Windows | Tests of `regent-gatekeeper` and `regent-tools` |
| `sandbox-linux` | Linux | The bubblewrap sandbox, live. Also builds the VM guest |
| `sandbox-macos` | macOS | The Seatbelt sandbox, live |
| `supply-chain` | Linux | Known security notices and licences, in Rust and JavaScript packages |
| `cli` | Linux, Windows | The terminal app: types, lint, build, tests |
| `desktop` | Linux | The App's web part: types, tests, build |
| `parity` | Linux, Windows | Values written in several places still match: versions, the call protocol, key names, question cards |
| `scripts` | Linux, Windows | The install and uninstall scripts |

To run the `rust` job yourself:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --exclude regent-voice-server --all-targets
cargo test --workspace --exclude regent-voice-server
```

And `parity`, which needs Python:

```bash
python scripts/tests/verify-versions.py
python scripts/tests/verify-key-catalog.py
python scripts/tests/verify-questionnaire-schema.py
python -m unittest discover -s scripts/tests -p "test_*.py"
```

CI never builds the voice server. The release does. A separate workflow,
[`macos.yml`](../../.github/workflows/macos.yml), builds and tests everything on two versions of macOS. You
start it by hand, or by pushing a branch named `mac-check/` plus anything.

## From source to a release

Pushing a tag that starts with `v` runs [`release.yml`](../../.github/workflows/release.yml) and
[`installer.yml`](../../.github/workflows/installer.yml). Both put their files on a draft that only the owner sees. Check
it, then publish it on GitHub: from then on the install line and `regent update` take it.

```mermaid
flowchart LR
    Rust["Engine, Telegram gateway, voice server"] --> Archive["Archive for each system"]
    CLI["Terminal app"] --> Archive
    Archive --> Start["Does the voice server start?"]
    Start --> Release["GitHub release"]
    Rust --> Setup["Regent Setup"]
    CLI --> Setup
    App["Desktop App"] --> Setup
    Setup --> Release
```

- Archives are made for Windows (x86_64), Linux (x86_64) and macOS (Apple silicon). There is none for Intel
  Macs, because the ONNX library Regent uses has no ready-made build for them.
- Regent Setup is made for Windows and Linux.
- Every file gets a SHA-256 checksum, which the install scripts check. The list of them is signed
  ([ADR-041](../adr/ADR-041-cross-component-update-system.md)).
- The release job starts the packaged voice server for six seconds. An earlier release shipped one that was
  missing its libraries, and only starting it would have shown that.

## Which crate does what

| Crate | What it holds |
|---|---|
| `regent-kernel` | Types the others share. It depends on none of them |
| `regent-deacon` | The engine: settings, sessions, chat app webhooks |
| `regent-agent` | One turn of a conversation: ask the model, run tools, repeat |
| `regent-tools` | The tools the model can use |
| `regent-providers` | Connections to model providers |
| `regent-code` | Coding tasks: plan, edit, check, undo |
| `regent-sandbox` | Where commands run, and what they may reach |
| `regent-gatekeeper` | Optional small decisions by a second model. Off by default |
| `regent-store`, `regent-graph`, `regent-embed` | The database, memory, and search by meaning |
| `regent-skills` | Skills: finding, loading and looking after them |
| `regent-cron`, `regent-jobs` | Scheduled jobs, and the record of every background job |
| `regent-media` | Video for Regent Create: drawing, editing, export |
| `regent-speech`, `regent-voice-server` | Speech providers, and the server for calls |
| `regent-gateway` | The connections to the messaging apps. The program of that name is in `regent-deacon` |
| `regent-realtime` | An early engine for real-time calls. Nothing uses it yet |
| `or-core`, `or-mcp`, `paddle-ocr-rs` | Copies of libraries that are developed elsewhere |

Most crates have the same three folders inside. `domain` holds the rules, `application` puts them to work,
and `infra` talks to the outside world. More in the [architecture](../architecture-design/README.md).

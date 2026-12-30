# Development guide

How to build Regent from source and run your own copy.

If you only want to use Regent, follow the [quickstart](../QUICKSTART.md) instead. You don't need any of this.

## The programs

Regent is a few programs that work together. The one that thinks is `regent-deacon`, called the engine
in these pages. The others are ways to reach it.

```mermaid
flowchart LR
    CLI["Terminal: regent"] --> E1["Engine: regent-deacon, one each"]
    App["Desktop App"] --> E1
    App --> Voice["Voice server"]
    Voice --> E2["Its own engine"]
    TG["Telegram gateway"]
    E1 --> Home[("~/.regent: chats, settings, skills")]
    E2 --> Home
    TG --> Home
```

- The terminal, the App and the voice server each start an engine of their own. They talk to it with
  JSON-RPC, which here means one JSON message per line over the program's input and output.
- The Telegram gateway starts no engine. It has the agent built in.
- They all share the same folder, `~/.regent`, so a chat you begin in one place shows up in the others.
- Slack, Discord, WhatsApp and the other chat apps reach an engine through a small web listener inside
  it. That listener is off by default.

## Guides

| Page | What it covers |
|---|---|
| [Rust engine](rust-cargo.md) | Build and test everything under `src/crates/`, and what CI checks |
| [Terminal app](typescript-cli.md) | Build and test `src/regent-cli/` |
| [Desktop App](desktop.md) | Build and run `src/regent-app/Desktop/` |
| [Voice and API calls](voice-and-api-calls.md) | How Regent reaches models, speech and pictures |

## What to install first

- Rust, through [rustup](https://rustup.rs). [`rust-toolchain.toml`](../../rust-toolchain.toml) pins the
  exact version, and rustup downloads it the first time you run `cargo`.
- [Bun](https://bun.sh), for the terminal app, the desktop App and Setup.
- ffmpeg is optional. Video and some camera features use it.

## Build and run

Run these from the repository root. Each line works in PowerShell and in bash.

```bash
cargo build -p regent-deacon
cd src/regent-cli
bun install
bun run dev setup
bun run dev doctor
bun run dev
```

`setup` asks for a provider, a model and a key. `doctor` checks that everything is in place. The last
line opens a chat.

This runs the terminal app straight from its source. To get a `regent` command you can use anywhere,
see [install your build](typescript-cli.md#install-your-build).

## The terminal app can't find the engine

```text
regent-deacon not found — reinstall Regent, or set REGENT_DEACON_PATH, or build it with
`cargo build --release -p regent-deacon`
```

The engine hasn't been built yet, or it is somewhere Regent doesn't look. It looks in this order:

1. the path in the environment variable `REGENT_DEACON_PATH`
2. the folder the `regent` program is in
3. `target/release` and `target/debug`, whichever build is newer. It starts in the program's folder and
   in the current folder, and works its way up through the parent folders.
4. the folders in your `PATH`

The code is in [`locate.ts`](../../src/regent-cli/src/shared/infrastructure/deacon/locate.ts). The App
looks in the same places.

## My change doesn't show up

You are probably running an older engine. Regent Setup and the desktop install script both save
`REGENT_DEACON_PATH`, which comes first in the list above. If you installed Regent on the same computer,
your own build is ignored until you point the variable at it for this terminal:

```powershell
$env:REGENT_DEACON_PATH = "C:\path\to\Regent\target\debug\regent-deacon.exe"
```

```bash
export REGENT_DEACON_PATH="$PWD/target/debug/regent-deacon"
```

Two copies of the desktop App also get in each other's way, for example over the Ctrl + Alt key. Close
the installed one before you run your own.

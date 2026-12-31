<p align="center">
  <img src="assets/Regent_Image_Banner.png" alt="REGENT" width="100%" />
</p>

# Regent ⚚
<p>
  <img alt="license" src="https://img.shields.io/badge/license-MIT-brightgreen" />
  <img alt="built by" src="https://img.shields.io/badge/built%20by-Regent33-6b21a8" />
  <img alt="platform" src="https://img.shields.io/badge/runs%20on-Windows%20%7C%20macOS%20%7C%20Linux-0b8782" />
  <img alt="local" src="https://img.shields.io/badge/works-offline%20with%20Ollama-19b3ac" />
  <a href="https://discord.gg/dM3ZjUbgHs"><img alt="discord" src="https://img.shields.io/badge/discord-join%20the%20community-5865F2?logo=discord&logoColor=white" /></a>
</p>

**Your own AI assistant, on your own computer.**
Type to it, call it, or write to it from a chat app. It can see your screen when you share it, work with your files, edit
code, make documents and videos, and remember what you tell it.

You choose the model: one from OpenRouter, Anthropic and about 30 other providers, or one that runs on your own computer
with [Ollama](https://ollama.com). Regent keeps your keys, chats and memory on your computer. With an online model, what
you ask goes to that provider so it can answer. With a local model it goes nowhere. There is no telemetry.

Regent is in beta: it works, and it still changes a lot from one version to the next.

<table>
  <tr>
    <td width="50%"><img src="docs/showcase/0.2.0/images/app-chat.png" alt="The Regent App with a chat: a plan for three quiet days, with a table of costs and a few lines of code" /><br />The App, with an example chat</td>
    <td width="50%"><img src="docs/showcase/0.2.0/images/create-in-app.png" alt="Regent Create playing a children's animation, with a box beside it to ask for changes" /><br />Create: an animation made from a written description</td>
  </tr>
  <tr>
    <td><img src="docs/showcase/0.2.0/images/graph-300.png" alt="A map of 300 example memories, coloured by kind and joined by lines" /><br />Memory as a map and knowledge graph, with example data</td>
    <td><img src="docs/showcase/0.2.0/images/document-deck.png" alt="Five slides of an example pitch deck with a chart, designed by Regent" /><br />A PowerPoint file Regent designed, with example data</td>
  </tr>
</table>

## What it does

| | |
|---|---|
| **Chat** | In the terminal or the desktop App. Interrupt it, add something while it works, or give it a goal with `/goal`. |
| **Calls** | Talk to Butler in the App. Speech runs on your computer by default (Parakeet or Whisper to listen, Kokoro to speak). Share your screen or camera and ask about what is there. |
| **Regent anywhere** | In the App, hold Ctrl + Alt over any program and ask. It can point at things, open apps and websites, and click and type for you with a mouse cursor of its own. Made for Windows first. |
| **Coding** | `regent code "<task>"` shows you a plan, edits after your yes and runs your project's own checks. If they still fail after two tries, it puts the files back (in a git project). |
| **Memory** | It remembers facts and learns skills from your chats. You can see all of it, as a map, and delete what you don't want. |
| **Library** | Give it files and links. It writes linked pages from them, and every line names its source. |
| **Create** | Videos, posters, mockups and prototypes, exported as MP4, HTML, PNG and more. |
| **Documents** | PowerPoint, Word, Excel and PDF files you can edit afterwards. |
| **Schedules** | "Every morning at 8, summarize my inbox." Results can go to a chat app you connected. |
| **Connections** | 125 ready-made connectors (Notion, GitHub, Google Drive and more, [by industry](docs/CONNECTORS.md)) and 18 chat services, among them Telegram, Slack, Discord, WhatsApp and Teams. |
| **Safety** | Commands run in a sandbox. Dangerous steps ask first unless you turn on Auto mode, and after Regent has read a web page or an email, the riskiest ones always ask. |

How it works inside, in pictures: [Architecture](docs/architecture-design/README.md). More pictures and the story behind
version 0.2.0: [showcase](docs/showcase/0.2.0/README.md).

## Install

### Linux and macOS

```bash
curl -fsSL https://raw.githubusercontent.com/Regent33/Regent/main/scripts/install.sh | sh
```

### Windows PowerShell

```powershell
irm https://raw.githubusercontent.com/Regent33/Regent/main/scripts/install.ps1 | iex
```

### Windows Command Prompt (`cmd.exe`)

```bat
powershell -NoProfile -ExecutionPolicy Bypass -Command "iex (irm 'https://raw.githubusercontent.com/Regent33/Regent/main/scripts/install.ps1')"
```

The script downloads the newest release and checks it against its published SHA-256 before unpacking. If there is no
release for your system, it offers to build from source. Then it opens `regent setup`, where you pick a provider. Pick
**ollama** to run on your own computer without a key.

| How you installed | Where it goes |
|---|---|
| One line, Windows | `%USERPROFILE%\.regent\bin` |
| One line, macOS and Linux | `~/.regent/bin` (`regent` link in `~/.local/bin`) |
| Regent Setup, Windows | `%LOCALAPPDATA%\Programs\Regent` |
| Regent Setup, Linux | `~/.local/share/Regent` |

The one-line install gives you the terminal version. For the desktop App, download Regent Setup for Windows or Linux from
[GitHub Releases](https://github.com/Regent33/Regent/releases/latest). There is no Setup for macOS yet.

**What your computer needs**

- Windows on a 64-bit Intel or AMD processor.
- Linux on a 64-bit Intel or AMD processor with glibc 2.39 or newer, such as Ubuntu 24.04 or Fedora 40.
- A Mac with Apple Silicon. Intel Macs aren't supported, because a library Regent needs has no version for them.

Windows may show a warning when you open Setup, because the file has no paid certificate. Updates are signed, and Regent
refuses one that isn't.

<details>
<summary><b>Build from source instead</b> (needs Rust 1.96 or newer, and Bun)</summary>

```bash
git clone https://github.com/Regent33/Regent && cd Regent
cargo build --release -p regent-deacon
cd src/regent-cli
bun install
bun run install-cli     # compiles + puts `regent` on your PATH
```

Choose another folder with `bun run link -- --dir <path>` (the default is `%USERPROFILE%\.bun\bin` on Windows and
`~/.local/bin` elsewhere). More about building is in the
[developer guide](docs/development/README.md).
</details>

**What else gets downloaded.** On Windows the script may add ffmpeg for camera capture, checked against a fixed hash. On
macOS and Linux it prints the command to install ffmpeg instead. The models for memory and speech download the first time
you use them. Regent also asks GitHub now and then whether there is a newer version; set `REGENT_NO_UPDATE_CHECK=1` to stop
that.

**Update.** `regent update` shows whether there is a newer version, `regent update --apply` installs it, and
`regent update --rollback` goes back. If you used Regent Setup, the App offers the new version instead.

### Uninstall

```bash
# macOS/Linux one-line install
curl -fsSL https://raw.githubusercontent.com/Regent33/Regent/main/scripts/uninstall.sh | sh
```

```powershell
# Windows PowerShell one-line install
irm https://raw.githubusercontent.com/Regent33/Regent/main/scripts/uninstall.ps1 | iex
```

```bat
:: Windows cmd.exe one-line install
powershell -NoProfile -ExecutionPolicy Bypass -Command "iex (irm 'https://raw.githubusercontent.com/Regent33/Regent/main/scripts/uninstall.ps1')"
```

Your settings, keys, chats and memory stay unless you ask the script to purge them. If you used Regent Setup, uninstall
from **Installed apps** on Windows, or run Setup again on Linux.

## First steps

```bash
regent                       # start a chat
regent model                 # see or change the AI model
regent code "<task>"         # plan, edit, test, and put it back if the tests fail
regent library add <file>    # add a file or link to your library
regent cron add --help       # run something on a schedule
regent gateway --help        # connect Telegram, Slack and other chat apps
regent doctor                # find out what is wrong
regent help                  # everything else
```

Most commands also work inside a chat with a slash in front, such as `/status`. To use another model for one message, write
`/with <provider>/<model> <task>`.

## Documentation

The [docs folder](docs/README.md) has an index. The pages people need most:

| Page | What it answers |
|---|---|
| [Quickstart](docs/QUICKSTART.md) | How do I install it, choose a model and connect my chat apps? |
| [Project overview](docs/PROJECT-OVERVIEW.md) | What is Regent, in five minutes? |
| [Architecture](docs/architecture-design/README.md) | How does it work inside? |
| [Commands](docs/reference/commands.md) | Which commands are there? |
| [Environment variables](docs/reference/env-vars.md) | Which settings can I change from outside? |
| [Security attacks](docs/reference/security-attacks.md) | What stops known attacks, and what doesn't? |
| [Changelog](docs/changelogs/CHANGELOG.md) | What changed, and how was it checked? |

## Security

An assistant that can run commands needs limits. Regent asks before dangerous steps, runs commands in a sandbox, and
treats web pages, emails and files from others as text, not as orders. `regent security` shows what is on and what isn't.

The [security policy](SECURITY.md) says how to report a problem privately, what protects you, and what Regent can't
promise yet.

## Coming from Hermes or OpenClaw

```bash
regent migrate hermes            # shows what would be imported; changes nothing
regent migrate hermes --apply    # imports it (or: regent migrate openclaw)
```

Skills are imported. Your old install isn't changed, and a skill you already have in Regent isn't overwritten.

## Community

[Discord](https://discord.gg/dM3ZjUbgHs) is the place for help, bug reports and showing what you built.

## Contributing

Contributions are welcome. The [contributing guide](contributions/README.md) covers the setup, the code style and how to
propose a decision. Small changes that come with a test are merged fastest.

## License

MIT.

Built by **Regent33 / Rainer Lacanlale**.

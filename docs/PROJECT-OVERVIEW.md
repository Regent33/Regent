# What Regent is, in five minutes

Regent is a personal AI assistant that runs on your computer. You can type to it in a terminal, use its desktop App,
talk to it on a call, or write to it from chat apps such as Telegram and Slack. It remembers what you tell it, works
with your files and your screen, edits code, makes documents and videos, and runs jobs on a schedule.

You choose the AI model. That can be an online one, such as a model from OpenRouter or Anthropic, or one that runs on
your own computer with Ollama. Regent stores your keys, chats and memory on your computer. With an online model, what
you ask goes to that provider so it can answer. With a local model it goes nowhere.

To install it, start at the [README](../README.md) and the [quickstart](QUICKSTART.md). This page is about how it works.

## The idea

One program does the thinking. We call it the engine (`regent-deacon`). The terminal, the App and the voice server are
front ends: they show things and pass on what you say. A fix in the engine reaches all of them.

```mermaid
flowchart LR
    YOU["You"] --> F["Terminal, App,<br/>calls or a chat app"]
    F --> E["Engine"]
    E --> M["The AI model<br/>you chose"]
    E --> T["Tools: files, web,<br/>screen, documents"]
    E --> D[("Your Regent folder:<br/>chats, memory, settings")]
```

The [architecture page](architecture-design/README.md) shows each part in its own picture: what happens when you ask
something, when Regent asks you first, how calls and memory work.

## What it can do

| You want to | How |
|---|---|
| Chat | `regent`, or open the App |
| Talk to it, and let it see your screen or camera | Butler in the App |
| Ask something over any other program | Hold Ctrl + Alt and speak (Regent anywhere, in the App) |
| Change code without breaking the project | `regent code "fix the flaky retry test"` |
| Keep going until a goal is met | `/goal all tests pass`, inside a chat |
| Make a video, a poster or a prototype | Create in the App, or ask in chat |
| Make a PowerPoint, Word, Excel or PDF file | Ask in chat |
| Build a library from your own files and links | `regent library add <file or link>` |
| Run something every morning | `regent cron add`, or ask in chat |
| Use Notion, GitHub, Google Drive and 52 other services | Settings, Connectors, or `regent mcp catalog` |
| Find out what is wrong | `regent doctor` |

Most commands also work inside a chat with a slash in front, such as `/status`.

## The choices behind it

Each of these has a [decision record](adr/) with the full reasoning.

**One engine, thin front ends (ADR-001, ADR-033).** If something is a decision, the engine makes it. The Telegram
gateway is the one exception: it runs the same agent code in a program of its own.

**One database file (ADR-003).** Chats, memory, jobs and the task board are in one SQLite file, `state.db`, in
`~/.regent`. There is no database server to run, and a backup is a copy of that folder.

**Memory you can check (ADR-006, ADR-013).** Regent finds memories by words, by meaning and by what they are linked to.
It keeps where each one came from. A test with fixed questions fails when a change makes the search worse.

**Code that gets put back (ADR-027).** `regent code` shows you a plan, edits after your yes, and runs the project's own
checks. If they fail, it tries to fix the problem twice. If they still fail in a git project, it puts the files back.

**Speech on your own computer (ADR-029, ADR-049).** Parakeet hears English, Whisper every other language, and Kokoro
speaks. Cloud voices are optional.

**Reading something doesn't make it an order (ADR-051).** A web page or an email can contain text written to trick an AI.
After Regent has read text from outside, risky steps need your yes, even in Auto mode.

**Guests stay guests (ADR-050).** People who write from a chat app can chat, search the web and make files in a folder
of their own. They can't see your memory, your keys or your connected services.

**Keys stay out of settings.** Settings are in `config.yaml`, keys in a separate file that only your user account can
read. `regent keys lock` locks that file with Windows, your Mac's Keychain or your Linux keyring. Logs hide keys.

## What to know before you rely on it

As of December 2026:

- Regent is built and used mostly on Windows. The engine and the terminal are also tested on Ubuntu 24.04, Ubuntu 26.04
  and Fedora 45. The App starts on Linux, but fewer things have been tried there. Nobody has run the current version on a
  Mac yet.
- Macs need Apple Silicon, because the library that compares meaning has no version for Intel Macs. Linux needs
  glibc 2.39 or newer (Ubuntu 24.04 or Fedora 40, for example).
- Releases aren't signed yet, so your system may warn you. Downloads are checked against a published SHA-256.
- A spoken answer usually takes longer than the 350 ms we aim for. How long depends mostly on the model.
- Highlighting on the screen, Regent's own cursor and hiding apps are made for Windows first.
- Some new features have only been tested with stand-ins: paid pictures and clips, some connectors, updating from a
  real release. The [changelog](changelogs/CHANGELOG.md) says so for each of them.

## Where to go next

- [Quickstart](QUICKSTART.md): install it and send the first message.
- [Architecture in pictures](architecture-design/README.md): how it works inside.
- [Changelog](changelogs/CHANGELOG.md): what changed and how it was checked.
- [Contributing](../contributions/README.md): how to change it.

# How Regent is built

This page shows how the parts of Regent fit together and what happens when you use it. It is mostly pictures.
You don't need to know Rust to follow it. For the short version, read the [project overview](../PROJECT-OVERVIEW.md).

Three words you will meet often:

- The **engine** is the program that does the thinking. Its file is called `regent-deacon`.
- A **model** is the AI that writes the answers, such as one from OpenRouter, Anthropic or Ollama.
- A **tool** is something the engine can do for the model: read a file, search the web, click a button.

Tags such as ADR-013 point to the [decision record](../adr/) that explains why something is the way it is.

## The whole picture

```mermaid
flowchart TD
    CLI["Terminal<br/>regent"] --> E
    APP["Desktop App"] --> E
    VOICE["Voice server<br/>calls"] --> E
    HOOKS["Slack, WhatsApp, Teams<br/>and 14 more"] --> E
    TG["Telegram"] --> G["Chat gateway"]
    E["Engine"] --> MODEL["AI model you chose"]
    E --> TOOLS["Tools"]
    E --> DATA[("Your Regent folder<br/>chats, memory, settings")]
    G --> MODEL
    G --> TOOLS
    G --> DATA
```

- The terminal, the App and the voice server each start an engine of their own and talk to it. They show things and
  pass on what you say. The engine decides.
- Sixteen chat services send their messages to the engine's small web address. It is closed until you turn it on.
- Telegram is the exception. It has its own program, the gateway, which runs the same agent code itself.
- All of them share one folder, `~/.regent`. A chat you start in the terminal is there when you open the App.

The parts talk over a simple text protocol called JSON-RPC (ADR-011, ADR-033): one line of text per request, sent
directly from program to program and not over the network.

## What happens when you ask something

```mermaid
sequenceDiagram
    participant You
    participant Engine
    participant Model
    participant Tools
    You->>Engine: "What's on my calendar today?"
    Engine->>Model: your question, the chat so far, the tools it may use
    Model-->>Engine: use the calendar tool
    Engine->>Tools: run it, after the safety checks
    Tools-->>Engine: the result
    Engine->>Model: here is what the tool found
    Model-->>You: the answer, word by word
    Engine->>Engine: save the chat, note anything worth remembering
```

The middle part repeats until the model has what it needs. The engine counts the steps and stops at a limit. You can
stop it at any moment, or add something while it works with `/steer`.

After a longer chat a second, smaller agent looks back and saves what is worth keeping: a fact about you, or a skill
it learned. It never changes the chat itself (ADR-007).

When a chat grows too long for the model, the engine writes a summary and goes on in a new session. The old one is kept
as it was (ADR-005).

## When Regent asks you first

Reading, searching the web and editing files in the folder you are working in just run. This is what happens with
steps that need care: deleting files, dangerous commands, clicking or typing on your screen, acting in a browser or a
connected service, and starting something later.

```mermaid
flowchart TD
    A["The model wants to do something"] --> B{"Does the step<br/>need care?"}
    B -- no --> RUN["Do it"]
    B -- yes --> C{"Does it cost money, or is it<br/>one of the four risky steps after<br/>reading text from outside?"}
    C -- yes --> ASK["Show you a card"]
    C -- no --> D{"Is Auto mode on?"}
    D -- yes --> RUN
    D -- no --> ASK
    ASK -- "you allow it" --> RUN
    ASK -- "you refuse,<br/>or nobody answers" --> STOP["Don't do it"]
```

- **Text from outside** is anything Regent read that you didn't write: a web page, an email, a document, your screen.
  Such text can contain orders meant to trick the model. Once a chat has read some, four risky steps need a person,
  even in Auto mode: deleting or running a dangerous command, scheduling something, changing a file that runs by itself,
  and mail to someone you never named (ADR-051).
- Spending money on a picture or a clip always asks, in every mode.
- With **Ask before what can't be undone** switched on, Regent also asks before it sends, deletes or pays on your
  screen.
- These checks are ordinary code around the model. A model that was tricked can't switch them off.

## Where commands run

When the model wants to run a command, such as a test or a script, it runs inside a sandbox: a closed-off place
where it can't change files outside the folder you are working in, and can't open your keys. The virtual machine also
keeps it off the internet, except for the websites on your list. The system's own sandbox does that on Linux and a Mac,
but not fully on Windows.

```mermaid
flowchart TD
    CMD["A command to run"] --> WHO{"Who is asking?"}
    WHO -- "you, on this computer" --> VM{"Is the virtual<br/>machine set up?"}
    VM -- yes --> INVM["Run it in the<br/>virtual machine"]
    VM -- no --> NAT{"Is the system's own<br/>sandbox available?"}
    NAT -- yes --> INNAT["Run it there"]
    NAT -- no --> NO["Refuse, and say why"]
    WHO -- "someone in a chat app" --> VM2{"Is the virtual<br/>machine set up?"}
    VM2 -- yes --> INVM
    VM2 -- no --> NO
```

The system's own sandbox is Bubblewrap on Linux, Seatbelt on a Mac, and a restricted process on Windows. The sandbox is
on by default. Only you can turn it off, and only for your own chats. More in [Sandboxing](../others/SANDBOXING.md).

## Who may do what in chat apps

```mermaid
flowchart LR
    M["A message arrives"] --> S{"Is the sender<br/>known?"}
    S -- no --> X["Ignored, or asked<br/>for a pairing code"]
    S -- "an operator" --> OP["Can approve steps<br/>and let others in"]
    S -- "a guest" --> GU["Can chat, search the web and<br/>make files in a folder of their own"]
```

An operator is you, or someone you named on this computer. A guest never sees your memory, your keys or your connected
services (ADR-050). Email, SMS, Jira and Azure DevOps can't prove who wrote a message, so everyone there is a guest.

## How a call works

```mermaid
flowchart LR
    MIC["You speak"] --> HEAR["Speech to text<br/>Parakeet or Whisper"]
    HEAR --> E["Engine and model"]
    SCREEN["Your screen or camera,<br/>if you share it"] --> E
    E --> SAY["Text to speech<br/>Kokoro"]
    SAY --> EAR["You hear it,<br/>sentence by sentence"]
    E --> SHOW["Drawings, pictures and<br/>pointers on your screen"]
```

- Hearing and speaking run on your computer by default. Parakeet hears English and Whisper every other language
  (ADR-049). The voice starts with the first sentence, while the model is still writing the rest.
- You can talk over Regent. It stops and listens.
- With **Live AI** on, one cloud model hears and speaks by itself. It may answer sooner, but it has no screen,
  camera or tools. See [Live AI](../others/live-voice.md).

Butler is the full-window call in the App. Regent anywhere is the small pill you open with Ctrl + Alt over any other
program. Both use the same voice server.

## How Regent remembers

```mermaid
flowchart LR
    Q["A question"] --> K["Same words<br/>keyword search"]
    Q --> S["Same meaning<br/>small local AI model"]
    K --> J["Best matches from both"]
    S --> J
    J --> N["Add what is linked<br/>to them"]
    N --> R["Ranked by trust and age,<br/>with where each came from"]
```

Everything is in one SQLite file, `state.db`, in your Regent folder (ADR-003, ADR-006, ADR-013). The model that compares
meaning also runs on your computer. An automatic test fails when a change makes the memory search worse.

Regent keeps three kinds of things there:

- short facts about you and your work, which every chat starts with;
- notes from outside text, which are only quoted with their source and forgotten after 90 days;
- the Library: linked pages about files and links you gave it. The pages themselves are plain Markdown files.

## How it edits code safely

`regent code "<task>"` follows this path (ADR-027):

```mermaid
flowchart LR
    P["Read the project<br/>and write a plan"] --> Y{"You agree?"}
    Y -- no --> END1["Nothing changed"]
    Y -- yes --> ED["Edit the files"]
    ED --> T{"Do the project's<br/>own checks pass?"}
    T -- yes --> DONE["Done"]
    T -- "no, up to 2 tries" --> FIX["Fix it"]
    FIX --> T
    T -- "still no" --> BACK["Put every file back"]
```

Putting files back needs a git project. In any other folder Regent tells you the checks failed and leaves its edits in
place. `regent auto` does the same as `regent code` without asking about the plan first.

## Which part is in which folder

The engine is split into 23 Rust packages under `src/crates`. These are the ones to know:

| You want to change | Look in |
|---|---|
| How a turn runs, limits, summaries, looking back | `regent-agent` |
| Which models it can use | `regent-providers` |
| What it can do: files, web, screen, documents | `regent-tools` |
| The coding steps | `regent-code` |
| Where commands run | `regent-sandbox` |
| Memory, the Library | `regent-graph`, `regent-embed` |
| The database | `regent-store` |
| Skills | `regent-skills` |
| Scheduled and background jobs | `regent-cron`, `regent-jobs` |
| Chat apps and who may write | `regent-gateway` |
| Old chats from Claude Code and Codex | `regent-import` |
| Calls | `regent-voice-server`, `regent-speech` |
| Video export in Create | `regent-media` |
| Jev, the optional helper that makes quick yes-or-no decisions | `regent-gatekeeper` |
| The engine program that joins them all | `regent-deacon` |
| Types every part shares | `regent-kernel` |

The front ends are in `src/regent-cli` (terminal, TypeScript with Ink), `src/regent-app/Desktop` (App, Tauri and React)
and `src/regent-app/Installer` (Setup).

Three packages come from elsewhere or stand apart. `or-core` and `or-mcp` are copied in from Orchustr so that Regent
builds without it (ADR-032). `paddle-ocr-rs` reads text in pictures. `regent-realtime` is an earlier engine for live
calls; no other part uses it today.

Inside a package the rules live in `domain/`, the steps in `application/`, and everything that touches files, the
network or a database in `infra/`. `domain/` never depends on the other two.

## Which way the parts depend on each other

```mermaid
flowchart TD
    D["regent-deacon<br/>the engine"] --> A["regent-agent, regent-code<br/>how it works"]
    A --> C["regent-tools, regent-providers,<br/>regent-skills<br/>what it can do"]
    C --> M["regent-graph, regent-store<br/>what it knows"]
    M --> K["regent-kernel<br/>shared types"]
```

Arrows only point down. That is why you can add a model provider or a tool without touching the parts above it.

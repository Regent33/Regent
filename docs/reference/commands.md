# Commands

Every `regent` command, for looking things up. `regent help` prints the same list for the
version you have, and `regent <command> --help` shows its options and examples.

- Most commands also work inside a chat with a slash in front, such as `/status` or
  `/kanban list`.
- `-p <name>` (or `--profile <name>`) in front of a command uses a separate home, with its own
  keys, settings and chats: `regent -p work chat`.
- In the tables, `<name>` is something you fill in, `[...]` can be left out, and `a \| b` means
  one or the other.

For how to use the terminal day to day, and in scripts, see the [CLI guide](cli-guide.md).

## Chat and ask

| Command | What it does |
|---|---|
| `regent`, `regent chat` | open the chat |
| `regent ask "<question>"` | one question, one answer, then exit. Text can also be piped in. Options: `-c` (continue the last conversation), `--session <id>`, `--yes`, `--timeout <seconds>`, `--json`, `--events` |
| `regent sessions list [--limit <n>]` | past conversations |
| `regent sessions search <words>` | find one |
| `regent sessions resume <id>` | go on with one |
| `regent open <path>` | open a file Regent made and show it in its folder. Programs are only shown |
| `regent status` | the engine's health, the model and the scheduled jobs |

## Memory and knowledge

| Command | What it does |
|---|---|
| `regent memory pending` | things that wait for your OK before Regent keeps them |
| `regent memory approve <id>`, `reject <id>` | answer one of them |
| `regent memory list`, `pin <id>`, `unpin <id>`, `forget <id>` | what Regent remembers |
| `regent library add <file or link> [--yes]` | turn a file or a web page into linked pages. Shows the size and asks first |
| `regent library list`, `show <page>` | read your library |
| `regent library check [--deep] [--yes]` | look for loose ends. `--deep` asks a model, and shows the cost first |
| `regent skills list`, `view <name>` | skills: written instructions Regent follows for a kind of task |
| `regent skills create <name> --description "<text>"` | add one. The text comes from `--file <path>` or `--body "<text>"` |
| `regent skills opt-out <name>` | leave out one skill that comes with Regent |
| `regent persona show`, `list`, `create <name>`, `switch <name>` | Regent's character, and the ones you saved |
| `regent soul show`, `set "<text>"`, `add "<text>"`, `edit`, `clear` | the text that describes Regent's character |
| `regent about show`, `set "<text>"`, `add "<text>"`, `edit`, `clear` | what Regent knows about you |
| `regent usage` | tokens and price: today and the last 7 days, by model, kind of work and day |
| `regent insights` | everything you used since the first chat, and where it went: kinds of work, models, biggest chats, tools |

## Code and teamwork

| Command | What it does |
|---|---|
| `regent code "<task>"` | shows a plan, waits for your yes, makes the change, runs the project's own checks, and takes the change back if they still fail after two repairs. Options: `--yes`, `--skill <name>`, `--review <name>` |
| `regent code settings [auto on\|off]` | see or change its settings |
| `regent jobs list [--all]`, `show <id>` | work that runs in the background |
| `regent jobs steer <id> "<message>"` | give a running job a new hint |
| `regent jobs pause <id>`, `resume <id>`, `cancel <id>` | control a job |
| `regent jobs diff <id>`, `undo <id>` | see what a job changed, or take it back |
| `regent kanban list [<status>]`, `create <title>`, `show <id>` | the shared task board (`regent board` is the same) |
| `regent kanban assign <id> <agent>` | give a task to a named agent. The board starts work by itself only with `board.enabled: true` |
| `regent kanban start <id>`, `review`, `block`, `unblock`, `complete` | move a task |
| `regent agents list`, `create <name>`, `show`, `edit`, `remove` | named agents. Options: `-d <description>`, `--prompt <text>`, `-m <model>`, `-t <tools>` |
| `regent mom create <name> --proposers a,b --aggregator c [--max <n>]` | a group of models: several suggest, one decides |
| `regent mom list`, `run <name> "<question>"`, `remove <name>` | use such a group |

## Models

| Command | What it does |
|---|---|
| `regent setup` | choose a provider, a model and a key. Options: `--provider`, `--model`, `--base-url`, `--key-stdin` |
| `regent model`, `model list`, `model set <id>` | the main model |
| `regent model effort <level>` | how hard it thinks: `default`, `low`, `medium`, `high`, `xhigh` or `max` |
| `regent model local [<kind>] [<address>]` | model programs on your own computer |
| `regent model fallback on\|off\|status` | try another provider when one fails. On by default |
| `regent vision show`, `set <provider> <model>`, `set auto` | the model that looks at pictures |
| `regent vision point <provider> <model>`, `point same` | the model that finds where to click |
| `regent providers list`, `test <name>`, `remove <name>` | your providers |
| `regent providers add <name>` | add one. Options: `-k <kind>`, `--base-url`, `--key-env <KEY_NAME>`, `-m <models>` |
| `regent generation` | who makes pictures, video clips and sound |
| `regent generation image\|video\|audio <provider> <model> [<address>]` | choose. `off` clears the choice |
| `regent generation local` | the free ones that run on this computer |

## Keys and settings

| Command | What it does |
|---|---|
| `regent keys list` | which keys are saved, without their values |
| `regent keys set <NAME> --stdin`, `rm <NAME>` | save a key from a pipe, or remove it |
| `regent keys move [<FROM> <TO>]` | move a key to another name |
| `regent keys lock`, `unlock` | lock the saved keys to your user on this computer, or undo that |
| `regent config show`, `list [--all] [--json]` | your settings. `list` shows only what you changed |
| `regent config set <key> <value>`, `unset <key>`, `validate` | change one. Mistakes are refused before anything is saved |
| `regent profile list`, `create <name>`, `delete <name> --force` | separate homes. Deleting one removes its keys and chats |
| `regent tools list`, `enable <tool>`, `disable <tool>` | which tools Regent may use |
| `regent update [--check]` | your version, and the newest one |
| `regent update --apply [--yes]`, `--archive <file>`, `--rollback` | install the newest one, install from a file, or go back |
| `regent migrate hermes\|openclaw [--home <folder>] [--apply]` | bring over another assistant's data. Only shows what it would do, until you add `--apply` |

## Safety and the screen

| Command | What it does |
|---|---|
| `regent auto [on\|off]` | Auto mode: Regent stops asking for most things |
| `regent auto careful [on\|off]` | ask before what can't be undone |
| `regent hide [<app>]`, `unhide <app>` | keep an app out of what Regent sees on the screen (Windows) |
| `regent practice [on\|off]` | show clicks and key presses without doing them |
| `regent pointer [slow\|normal\|fast]` | how fast Regent's cursor moves |
| `regent sandbox [status]` | where commands run, and the limits |
| `regent sandbox allow <domain>`, `deny <domain>` | websites that commands in the sandbox may reach |
| `regent sandbox builds`, `builds off <folder>` | the projects whose own builds and tests run outside the sandbox (Windows), and taking one back |
| `regent sandbox vm status`, `vm setup <folder>`, `vm remove` | the virtual machine for commands (Windows) |
| `regent sandbox unlabel` | take away the Windows sandbox's read protections until a sandbox starts again |
| `regent security [--json]` | what Regent may do right now, and what stands open |

## Connect other apps

| Command | What it does |
|---|---|
| `regent gateway setup <platform> [--key <NAME>] --token-stdin` | save a chat app's key. For Telegram it also starts the gateway. Options: `--allowed-users`, `--no-start` |
| `regent gateway check <platform>` | are all keys saved? Doesn't contact the platform |
| `regent gateway start`, `stop`, `status` | the Telegram gateway |
| `regent gateway enable`, `disable` | start it when you log in (Windows) |
| `regent auth status` | who may talk to Regent |
| `regent auth operator <platform>:<id>`, `revoke <id>` | give somebody your rights over chat, or remove a person |
| `regent mcp list`, `show <name>`, `catalog [<words>]` | connectors: tools from other services |
| `regent mcp add <name>` | add one with `--preset <id>`, `--url <address>`, or `--command <path>` and `--arg <value>` |
| `regent mcp connect <name>`, `disconnect`, `remove`, `rename <name> <new>`, `edit <name>` | manage one |
| `regent mcp set <name>` | `--chat on\|off`, `--allow-tool <tool>` or `--allow-all`, `--without-asking on\|off` |
| `regent mcp login <name> [--client-id <id>]`, `credential <name>` | sign in, or save a token from a pipe |
| `regent mcp serve` | offer Regent's tools to another program |

## Voice

| Command | What it does |
|---|---|
| `regent voice setup` | speech for voice notes. Options: `--provider`, `--asr-model`, `--tts-model`, `--base-url`, `--key-stdin`, `--no-enable` |
| `regent voice enable`, `disable`, `status` | turn it on or off, or see how it stands |
| `regent voice stt`, `stt set ...` | who listens on calls |
| `regent voice tts`, `tts set ...` | which voice answers on calls |
| `regent voice voices <provider>`, `models`, `keys <provider>` | what you can choose, and its keys |
| `regent voice live list`, `status`, `setup`, `off` | [Live AI](../others/live-voice.md): an online model that listens and speaks |
| `regent voice live set <model> --allow-cloud` | choose one. Options: `--slot <1-8>`, `--workspace <id>` |
| `regent voice live set local --address ws://...` | use LocalAI on this computer |
| `regent voice live test [--allow-cloud]` | try the connection |
| `regent voice anywhere [on\|off]` | hold Ctrl + Alt in any program and talk |
| `regent voice wake [on\|off]` | say "Hey Regent" to start |
| `regent voice serve`, `test` | start the voice server, or try it |

## Jobs, health and help

| Command | What it does |
|---|---|
| `regent cron list` | scheduled jobs |
| `regent cron add <name> --schedule <when> --prompt "<text>"` | add one. When: `30m`, `2h`, `1d`, `"daily 09:00"` or `"once 20:00"` |
| `regent cron run <id>`, `pause`, `resume`, `edit`, `remove` | manage one |
| `regent cron autostart [--status\|--remove]` | keep the engine running from login, so jobs run with no window open (Windows) |
| `regent doctor [--strict] [--json]` | check the installation |
| `regent logs [-f]` | the engine's log, with keys blanked out |
| `regent debug` | a bug report with keys blanked out |
| `regent gatekeeper` | [Faster tools (Jev)](../QUICKSTART.md#faster-tools-jev-optional-off-by-default): status and today's cost |
| `regent gatekeeper on`, `shadow`, `off`, `calls on\|off` | turn it on, only watch, or turn it off |
| `regent gatekeeper test`, `bench [--n 200]` | try it, or measure its speed. Option: `--backend openrouter\|typesafe` |
| `regent gatekeeper backend`, `model`, `base-url`, `budget --daily <dollars>` | its settings |
| `regent completions bash\|zsh\|fish\|powershell` | let your shell finish command names |
| `regent version`, `regent help` | the version, and every command |

## Only inside a chat

| Type | What it does |
|---|---|
| `/help`, `/doctor` | the list of commands, and which key each provider uses |
| `/new` or `/clear` | start a fresh conversation |
| `/stop` | stop the current turn |
| `/approve`, `/deny` | answer a card |
| `/steer <hint>` | add a hint while Regent is working |
| `/btw <question>` | ask something on the side |
| `/queue on\|off` | what a message does while Regent works: it waits until the answer is done (`on`, as from the start), or it stops the answer and is taken instead (`off`). The App uses the same setting |
| `/queue`, `/queue <message>` | see what waits, or let one message wait. After a stop or an error, what waited comes back into the box |
| `/queue clear` | take out everything that waits. ↑ in an empty box takes back the newest one |
| `/goal <what you want>`, `/subgoal <more>` | keep working until it is done, up to 10 turns |
| `/plan <task>`, `/review` | plan without changing anything, or review the work |
| `/undo [<n>]`, `/retry` | take back the last turns, or try the last one again |
| `/diff`, `/rollback [yes]` | what the last turn changed in your files, and put it back. A coding task's changes are part of that. Copies are kept for 14 days. Of what terminal commands change, only files they delete by name (up to 50 MB) come back |
| `/branch` | go on in a copy of this conversation |
| `/worktree <name>\|main` | work in a separate copy of a git project (terminal only) |
| `/with <provider>/<model> <message>` | ask another model once |
| `/image <path>`, `/paste` | send a picture from a file, or from the clipboard |
| `/prompt` | write your message in a text editor |
| `/create`, `/learn`, `/init` | make an animation, a mockup or a prototype; save what you just did as a skill; or write an `AGENTS.md` for a project |
| `/usage` | tokens and price of this chat, today and the last 7 days |
| `/context` | how full this chat is, and what fills it |
| `/insights` | everything you used, and where it went |
| `/copy`, `/focus`, `/timestamps` | copy the answer, and change the view (only in the terminal; the App has a button to copy) |
| `/why` | why Jev decided as it did (`regent gatekeeper why` in the shell) |
| `/quit` or `/exit` | leave |

You can also point at things inside a message: `@file:<path>`, `@folder:<path>`, `@url:<address>`,
`@diff`, `@staged` and `@git:5` (the last five commits).

The list lives in `src/regent-cli/src/app/config/commands/`. A test fails when it and the real
commands differ.

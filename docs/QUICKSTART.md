# Quickstart

Install Regent, connect an AI model, and send your first message. That takes a few
minutes. The rest of this page is for later: chat apps, voice calls, screen control and
the settings that decide when Regent asks you first.

```mermaid
flowchart LR
  T["Terminal: regent chat"] --> E["Regent's engine<br/>on your computer"]
  A["Regent App"] --> E
  C["Chat app, such as Telegram"] --> E
  E <--> M["The AI model<br/>you chose"]
  E <--> W["Tools: files, web,<br/>commands, screen"]
  E --> S["Your chats, memory and keys<br/>in ~/.regent"]
```

The engine does the work. The terminal and the App each start their own copy of it, and
both use the same `~/.regent` folder, so your chats and memory are shared. Your messages go
to the model provider you pick. If you pick a model on your own computer, they stay there.

## 1. Install

```bash
# macOS / Linux
curl -fsSL https://raw.githubusercontent.com/Regent33/Regent/main/scripts/install.sh | sh
```

```powershell
# Windows PowerShell
irm https://raw.githubusercontent.com/Regent33/Regent/main/scripts/install.ps1 | iex
```

```bat
:: Windows Command Prompt (cmd.exe)
powershell -NoProfile -ExecutionPolicy Bypass -Command "iex (irm 'https://raw.githubusercontent.com/Regent33/Regent/main/scripts/install.ps1')"
```

The installer checks the download against its published SHA-256 (a fingerprint of the file)
before it unpacks anything. Then it opens `regent setup`.

Prefer windows and buttons? Regent Setup for Windows and Linux is on
[GitHub Releases](https://github.com/Regent33/Regent/releases/latest). It installs the App as
well. macOS has only the one-line install for now.

| Installer | Where it puts Regent |
|---|---|
| Windows, one line | `%USERPROFILE%\.regent\bin` |
| macOS and Linux, one line | `~/.regent/bin`, with a link at `~/.local/bin/regent` |
| Regent Setup on Windows | `%LOCALAPPDATA%\Programs\Regent` |
| Regent Setup on Linux | `~/.local/share/Regent` |

### Update

```bash
regent update                    # your version, and the newest one
regent update --apply            # download it, check it, switch to it
regent update --rollback         # go back to the version before
regent update --archive <file>   # update without internet
```

`--apply` is for the one-line install. It checks the download, starts the new version once in
an empty folder, and only then switches. If a step fails, you keep the version you have. Your
settings, keys and chats stay where they are. Old versions stay in `~/.regent/versions`.

- The first update asks before it changes anything. `--yes` skips that question.
- Regent windows and a gateway that are already running stay on the old version until you
  restart them.
- If you used `regent gateway enable` before your first update, run it once more.
- For `--archive`, put `regent-manifest.json` from the same release next to the file.
- If you installed with Regent Setup, run the newer Setup. `--apply` tells you so and changes
  nothing.
- So far this is tested with made-up releases, and not yet with a real one from GitHub.

### Uninstall

```bash
# macOS / Linux
curl -fsSL https://raw.githubusercontent.com/Regent33/Regent/main/scripts/uninstall.sh | sh
```

```powershell
# Windows PowerShell
irm https://raw.githubusercontent.com/Regent33/Regent/main/scripts/uninstall.ps1 | iex
```

This stops Regent and removes its programs. Your data in `~/.regent` stays, unless you set
`REGENT_PURGE=1` first. If you used Regent Setup, open **Installed apps → Regent →
Uninstall** on Windows, or run Setup again on Linux.

### Build it yourself

You need Rust and [Bun](https://bun.sh).

```bash
cargo build --release -p regent-deacon
cd src/regent-cli
bun install
bun run install-cli
```

The last command puts `regent` on your PATH: `%USERPROFILE%\.bun\bin\regent.cmd` on Windows,
`~/.local/bin/regent` elsewhere. For another folder, run `bun run link -- --dir <folder>`. The
[development guide](development/README.md) has the rest.

## 2. First-time setup

The installer starts this for you. To run it again:

```bash
regent setup
```

It asks for a provider (the company or program that runs the model), a model, and a key if the
provider needs one. You can also answer up front:

```bash
printf %s "$ANTHROPIC_API_KEY" | regent setup --provider anthropic --model claude-sonnet-5-5 --key-stdin
regent setup --provider ollama --model llama3.2        # runs on your computer, no key
```

Have a ChatGPT plan (Go, Plus, Pro or Business)? You can use it instead of a key:
`regent providers login chatgpt`, or Settings, API keys in the App.

In PowerShell, copy the key first:

```powershell
Get-Clipboard | regent setup --provider anthropic --model claude-sonnet-5-5 --key-stdin
```

Setup writes two files in `~/.regent`:

- `config.yaml` holds your settings.
- `.env` holds your keys, each under its provider's own name, such as `ANTHROPIC_API_KEY`.

### Keys never go on the command line

Anything you type as an argument lands in your shell's history. So every command that takes a
key reads it from a pipe, and refuses it as an argument:

```powershell
Get-Clipboard | regent keys set OPENROUTER_API_KEY --stdin
Get-Clipboard | regent gateway setup telegram --token-stdin
Get-Clipboard | regent voice setup --provider elevenlabs --key-stdin
```

`regent keys list` shows which keys you have, never their values.

### Lock your keys

Keys are plain text in your home folder until you lock them:

```bash
regent keys lock      # undo it with: regent keys unlock
```

After that, only your own user on this computer can open them. This helps if somebody copies
the file, a backup or a synced folder. It doesn't stop a program that already runs as you.

Keep your keys somewhere else too. On a new computer, after a reinstall, or after somebody
resets your password, you may have to enter them again.

- On macOS the lock uses your Keychain. macOS may ask once for each Regent program, and again
  after an update. Choose **Always Allow**.
- On Linux it uses your desktop's keyring (GNOME Keyring or KWallet), so locked keys open only
  while you are logged in to the desktop. On a server without one, `lock` says so and changes
  nothing.
- We haven't tried the lock on a real Mac or Linux desktop yet.

## 3. Check it and chat

```bash
regent doctor           # is everything in place?
regent                  # start chatting
regent ask "what is in this folder?"    # one question, one answer
regent logs --follow    # watch the log; keys are blanked out
```

In a chat, `/help` lists the commands. A few to start with:

| Type | What it does |
|---|---|
| `/new` | start a fresh conversation |
| `/stop` | stop what Regent is doing |
| `/undo` | take back your last message and its answer |
| `/goal <what you want>` | keep working, up to 10 turns, until it is done |
| `/with openrouter/<model> <question>` | ask another model once |
| `/thinking` | read what Regent thought before its last answer |
| `@file:notes.md` inside a message | send that file along |

## 4. Choose your models

```bash
regent model                           # what is set now
regent model set <model>
regent model local                     # model programs on this computer
regent model fallback on               # try another provider when one fails
regent model jobs                      # which model writes summaries, runs agents and learns
regent vision set <provider> <model>   # the model that looks at pictures
regent model effort high               # how hard it thinks: default, low, medium, high, xhigh, max or ultra
regent model thinking off              # answer without thinking (on turns it back on)
```

**Ultra** is a way of working, not only more thinking. Regent plans first, gives parts of big work
to its background agents, and has the result checked before it answers. It is the slowest level
and costs the most. Simple questions are just answered. In a voice call it counts as Max.

Some models always think. With Thinking off, Regent asks those for the least and tells you so.

In the App, click the model's name in the chat box for both. What the model thinks shows as one
folded row above the answer. To hide it, turn off **Settings → Chat → Show thinking**, or type
`/thinking hide` in the terminal chat.

| Provider | Name in Regent |
|---|---|
| Anthropic | `anthropic` |
| OpenAI | `openai` |
| OpenRouter: hundreds of models with one key | `openrouter` |
| Others online | `ollama-cloud` `groq` `deepseek` `together` `mistral` `xai` `gemini` `moonshot` `zhipu` `dashscope` `fireworks` `cerebras` `perplexity` `minimax` `nvidia` `sambanova` `hyperbolic` `novita` `deepinfra` `siliconflow` `nebius` `chutes` `venice` `cohere` `github-models` |
| Plans with one price a month | `alibaba-plan` `mimo-plan` `stepfun-plan`, and `minimax` and `ollama-cloud` with the key of the plan |
| On your own computer, key optional | `ollama` `lmstudio` `llamacpp` `vllm` `litellm` |

Any other service that speaks OpenAI's format works too:
`regent providers add <name> --base-url <address> --key-env <KEY_NAME>`.

In the App, **Next request estimate** is how full the model's working space will be on the next
call. **Reported turn input** and **output** are what the provider counted for the whole turn.

### Pictures, clips and music

```bash
regent generation                                  # what is chosen now
regent generation image openai <model>
regent generation video higgsfield <model>
regent generation video off                        # back to asking you
regent generation local                            # which ones run on this computer
regent generation audio localai <model>
```

| | Online, paid | On your computer, free |
|---|---|---|
| Pictures | OpenRouter, OpenAI, Higgsfield | ComfyUI, Stable Diffusion WebUI, LocalAI |
| Video clips | OpenRouter, Higgsfield | ComfyUI, LocalAI |
| Music and sound effects | none | ComfyUI, LocalAI |

The App has the same choice under **Settings → Image, video, sound**. You can save keys for
other picture and video services, but nothing uses them yet.

Each online picture or clip costs money at that provider. Regent shows a card with the
provider, the model, the size and the expected price, and waits for your yes. That is so even
in Auto mode and with `--yes`. Chat apps and scheduled jobs can't spend at all.

Start the WebUI with `--api`. ComfyUI runs a workflow you save once: choose **Export (API)**
there, write `{{prompt}}` where your text goes (and `{{lyrics}}` for a song), and save it as
`~/.regent/workflows/<name>.json`. Then use `<name>` as the model. If a program isn't at its
usual address, add the address at the end of the command. We tested
pictures and clips with a real ComfyUI, and the other two programs only with stand-in servers.

What fits your graphics card, according to the models' own pages (December 2026):

| Memory | Pictures | Clips | Music |
| --- | --- | --- | --- |
| 4 to 6 GB | Stable Diffusion 1.5 (start the WebUI with `--medvram` if it runs out) | too little for most | ACE-Step 1.5, 2B turbo, without its language model |
| 8 GB | the same, with room to spare | Wan 2.1 T2V-1.3B, if ComfyUI moves parts to normal memory. Our test took under 3 minutes for 2 seconds at 832×480 | ACE-Step 1.5, 2B turbo with the 0.6B language model |
| 12 GB or more | larger models | Wan 2.1 T2V-1.3B | ACE-Step 1.5 XL from 12 GB, better from 20 GB |

If ComfyUI stops while it loads the clip model, start it with `--disable-pinned-memory`. That is what
made our test work, on a laptop with an 8 GB card and 40 GB of normal memory.

A clip takes minutes even on a fast card. Wan's own page says about 4 minutes for 5 seconds at
480p on an RTX 4090.

## 5. Connect tools over MCP

MCP is a standard way to give an AI app new tools, such as your calendar or a search service.

In the App, open **Settings → Connectors** and search for a service. Choose **Add**
if the service runs online, or **Set up** if it needs a small program on your computer. That
program runs with your own rights, so check what it is first. A new connector starts switched
off.

Or ask for it, in the App or in a terminal chat: "connect Evernote for me". Regent shows what he
would connect and waits for your yes. You can paste a key into the message: Regent takes it out
before the AI model reads it. [Which connectors there are, and what each can do](CONNECTORS.md).

The terminal has the same actions. In a chat, write `/mcp` where these say `regent mcp`:

```bash
regent mcp catalog google            # search the list
regent mcp add learn --preset learn  # add one from the list
regent mcp connect learn             # switch it on and read its tools
regent mcp list
regent mcp disconnect learn
regent mcp remove learn
```

Start a new conversation after connecting, so Regent loads the tools.

- For your own server, use `add` with `--url <https address>`, or `--command <full path>` with
  one `--arg` for each argument (`--arg=--flag` for a flag).
- To sign in, use **Sign in** or `regent mcp login <name>`. For a token, use the password field,
  or pipe it into `regent mcp credential <name>`. Never put a token in an address or a message.
- `regent mcp set <name> --allow-tool <tool>` limits a connector to the tools you name.
  `--allow-all` lifts the limit. `--chat on` lets your chat apps use it.
- Editing or renaming a connector disconnects it, forgets its sign-in and turns chat apps off.
- Disconnecting deletes the sign-in on this computer. Also remove Regent's access on the
  service's own website.

For Chrome DevTools and PlayCanvas, install the program first: `npm install -g chrome-devtools-mcp`
or `npm install -g @playcanvas/editor-mcp-server`. On Windows Regent finds it then. Elsewhere, give
the path of Node and of the program yourself.

The connector checks say what each service needs.

It also works the other way round. `regent mcp serve` offers Regent's tools to another program.
That program works only in the folder it was started in. It can't run commands, use the screen
or camera, or write to your memory without you.

## 6. Messaging platforms

You can talk to Regent from 18 chat and work apps. Telegram is the easiest one.

The program that answers there is called the gateway. It keeps running when you close the App.

- **In the App**, open **Messaging**, save an app's keys, and turn on **Answer in my messaging apps**.
  The page says whether it runs and, if it doesn't, why.
- **In a terminal**: `regent gateway start`, `stop` and `status`. Both show the same state, so you can
  start it in one and stop it in the other.
- `regent gateway enable` starts it whenever you sign in to your computer, on Windows, macOS and Linux.
  `disable` ends that. In the App it is **Start when I sign in**.

Regent answers with the same model, keys and settings as in the App. Change the model there, and the
next chat message gets the new one. To give messaging a model of its own, choose it on the Messaging
page or run:

```bash
regent gateway model groq/llama-3.3-70b   # <provider>/<model>
regent gateway model same                 # back to the App's
```

### Telegram

In the App, open **Messaging** and choose Telegram: the steps stand there. In a terminal:

1. In Telegram, ask [@BotFather](https://t.me/BotFather) for a new bot and copy its token.
2. Pipe the token in. This also starts the gateway:

   ```powershell
   Get-Clipboard | regent gateway setup telegram --token-stdin
   ```

3. Write to your bot. It answers with your id.
4. Let yourself in: `regent auth operator telegram:<your id>`.

When Regent wants to do something risky, he asks there first, with a Yes and a No button.
In a group he answers only when somebody names him, answers him or uses a command.

### Discord

1. Create an application with a bot in the [developer portal](https://discord.com/developers/applications).
   On its **Bot** page, turn on **Message Content Intent** and copy the token.
2. `Get-Clipboard | regent gateway setup discord --token-stdin`
3. Invite the bot to your server, or write to it directly. It answers with your id.
4. Let yourself in: `regent auth operator discord:<your id>`.

On a server he answers only when he is named or answered. Approve something risky with
`/approve` or `/deny`. The public key is only needed for Discord's own slash commands, which come
to `/discord/interactions` at your web address (see below).

### The other apps

These send messages to a web address on your computer, so they need more setup.

1. Save the app's keys, in the App under **Messaging → Set up platform**, or one by one:

   ```powershell
   Get-Clipboard | regent gateway setup slack --key SLACK_SIGNING_SECRET --token-stdin
   Get-Clipboard | regent gateway setup slack --key SLACK_BOT_TOKEN --token-stdin
   regent gateway check slack        # is anything missing? (a local check)
   ```

2. Start the gateway, or restart it if it runs: `regent gateway start`.
3. The gateway listens only on your own computer (`127.0.0.1:7878`; `http.bind` in
   `~/.regent/config.yaml` changes it). Use a tunnel or a proxy with HTTPS to give it a public
   address. Have it pass on `X-Forwarded-Proto` and `X-Forwarded-Host`, because Twilio signs the
   full address.
4. In the app's settings, enter `https://<your address>/webhook/<id>`, for example
   `/webhook/slack`. Slack, WhatsApp, Messenger, Feishu, WeChat, WeCom and Trello test the address
   while you save it, so the gateway has to be running then.

Regent checks that every message really comes from the platform before it reads it. Each one works
only once, also after a restart, and an old one is refused where the platform signs the time. If every
message is refused, check this computer's clock.

| Platform | Id | Keys it needs |
|---|---|---|
| Telegram | `telegram` | `REGENT_TELEGRAM_TOKEN` |
| Discord | `discord` | `REGENT_DISCORD_TOKEN`; optional `DISCORD_PUBLIC_KEY` |
| Slack | `slack` | `SLACK_BOT_TOKEN` `SLACK_SIGNING_SECRET` |
| WhatsApp | `whatsapp` | `WHATSAPP_ACCESS_TOKEN` `WHATSAPP_APP_SECRET` `WHATSAPP_PHONE_NUMBER_ID` |
| Messenger | `messenger` | `MESSENGER_PAGE_TOKEN` `MESSENGER_APP_SECRET` |
| LINE | `line` | `LINE_CHANNEL_ACCESS_TOKEN` `LINE_CHANNEL_SECRET` |
| Mattermost | `mattermost` | `MATTERMOST_BOT_TOKEN` `MATTERMOST_URL` `MATTERMOST_VERIFY_TOKEN` |
| SMS (Twilio) | `twilio_sms` | `TWILIO_AUTH_TOKEN` `TWILIO_ACCOUNT_SID` `TWILIO_FROM_NUMBER` |
| Phone calls (Twilio) | `twilio_voice` | `TWILIO_AUTH_TOKEN` `TWILIO_VOICE_GREETING` |
| Microsoft Teams (outgoing webhook) | `teams` | `TEAMS_OUTGOING_SECRET` |
| Google Chat | `google_chat` | `GCHAT_AUDIENCE` |
| Feishu / Lark | `feishu` | `FEISHU_VERIFICATION_TOKEN`; optional `FEISHU_ENCRYPT_KEY` `FEISHU_TENANT_TOKEN` |
| WeCom | `wecom` | `WECOM_TOKEN` `WECOM_ENCODING_AES_KEY` `WECOM_AGENT_ID`; optional `WECOM_ACCESS_TOKEN` |
| WeChat | `wechat` | `WECHAT_TOKEN` `WECHAT_ENCODING_AES_KEY` (without it everyone is a guest); optional `WECHAT_ACCESS_TOKEN` |
| Email (Mailgun) | `email` | `MAILGUN_API_KEY` `MAILGUN_SIGNING_KEY` `MAILGUN_DOMAIN` `MAILGUN_FROM` |
| Jira Cloud | `jira` | `JIRA_API_TOKEN` `JIRA_EMAIL` `JIRA_BASE_URL` `JIRA_WEBHOOK_SECRET` |
| Azure DevOps | `azure_devops` | `AZURE_DEVOPS_PAT` `AZURE_DEVOPS_ORG_URL` `AZURE_DEVOPS_BASIC_USER` `AZURE_DEVOPS_BASIC_PASS` |
| Trello | `trello` | `TRELLO_TOKEN` `TRELLO_API_KEY` `TRELLO_API_SECRET` |

Each platform is tested against a stand-in that speaks its format: a message in, the answer out,
files, a refused key, a rate limit and a lost connection. That doesn't prove that it works with a
real account, so try yours before you rely on it. The
coverage review lists what each app can do. iMessage isn't supported,
because Apple offers no public way for a program to send or receive its messages.

### Who can talk to it

Nobody, until you let them in. There are two kinds of people:

- An operator can do what you can over chat, and can let others in. Approving actions and
  switching Auto mode work in the chat itself: Telegram has buttons, elsewhere you write `approve`
  or `deny`. Teams, Google Chat and phone calls take one answer only, so nothing risky is done there.
- A guest can chat, search the web and make files in a folder of their own. A guest can't see
  your memory, files, accounts or screen, and can't approve anything.

To invite someone, send Regent `/pair` as an operator. It answers with a code that works once,
for ten minutes, and makes that person a guest. `/pair operator` makes an operator. It only works in
a private chat with Regent, because in a group anybody could use the code first. Teams, Mattermost and
Trello have no private chat with him: there, let the person write to Regent, who says who they are to
him, and run `regent auth operator <that>` on his computer.
`regent auth status` lists everyone, and `regent auth revoke <id>` removes a person at once.

Over email, SMS, Jira and Azure DevOps everyone is a guest, you included, because the sender's
name can be faked there. In WeChat that is so until you save its message key: turn on encrypted
messages in WeChat's settings and save the `EncodingAESKey` as `WECHAT_ENCODING_AES_KEY`.

A stranger who writes is told how to get in. Because a text message costs you money, all strangers in
one app get only ten such answers an hour together. A code works all the same.

In a group, operators and guests have separate conversations with Regent. What Regent posts in the
group is still visible to everyone in it.

## 7. Decide when Regent asks

Regent asks before an action that could do harm, such as running a dangerous command, clicking
on your screen or changing something through a connector. You get a card to approve or deny it.
If nobody answers, it isn't done.

```mermaid
flowchart TD
  A["Regent wants to do something<br/>that could do harm"] --> B{"Does it cost money?"}
  B -- yes --> ASK["You get a card"]
  B -- no --> C{"Is Auto mode on?"}
  C -- no --> ASK
  C -- yes --> D{"Can't be undone, and you<br/>turned on that question?"}
  D -- yes --> ASK
  D -- no --> E{"Risky, and Regent just read<br/>a web page or a mail?"}
  E -- yes --> ASK
  E -- no --> GO["It does it"]
```

Auto mode answers yes for you. Turn it on with `regent auto on`, or in the App under
**Settings → Safety**. Some things get a card even then:

- Spending money always does.
- After Regent has read text from outside, such as a web page or a mail, it asks before it
  deletes files, runs a dangerous command, schedules something for later or writes to a
  stranger. The page could be trying to give it orders.

### Ask only before what can't be undone

Turn on **Settings → Safety → Ask before what can't be undone**, or run
`regent auto careful on`. Regent then clicks, types and scrolls on your screen without a card,
and shows one before it:

- sends, posts or publishes something
- deletes something, or drops it on the Recycle Bin
- pays, buys or transfers money
- types into a password field (the card never shows the password)
- closes a window with unsaved work
- types a harmful command into a terminal

It works with Auto mode on or off. With Auto mode on, harmful commands and deleted files outside
the screen get a card too. Requests from chat apps still ask about every screen action unless
Auto mode is on.

Regent goes by the name of the button, the app and the field. It knows English names for now,
and it can't tell what a button without a name, or one that only says "OK", will do.

### Apps Regent never sees

Pick them in **Settings → Safety → Hidden apps**, or use the terminal:

```bash
regent hide               # what is hidden, and what is open now
regent hide Signal
regent unhide Signal
```

A hidden app is blacked out in every picture Regent takes of your screen. Regent can't read it,
point at it, click in it or type in it. A browser window that shows a page with the app's name
is hidden too.

Notifications, taskbar previews, Alt + Tab, and commands you let Regent run are not covered.
Blacking out works on Windows. On macOS and Linux, Regent takes no picture of the screen while
an app is hidden.

### Practice first

With `regent practice on` (**Settings → Safety → Practice on the screen**), Regent shows what
it would do on your screen and does none of it. Its cursor goes to each button, but nothing gets
the click. It can't show steps that need an earlier one to have worked. Files, commands and the
web are not covered: those still happen.

`regent pointer slow|normal|fast` sets how fast that cursor moves.

### When you use the mouse while Regent is working

Click, scroll or press a key, and Regent lets go at once. A small card asks **Go on** or
**Stop**. You can also answer with something else, such as "use the other form instead". If you
don't answer within two minutes it stops, and "go on" still works later. Only moving the mouse
changes nothing. **Ctrl + Alt + Shift + Esc** stops everything.

### Commands that happen at once

Butler is the App's voice call. Regent anywhere listens in any program while you hold
**Ctrl + Alt**. With Auto mode on, short commands in either one run without asking a model:

| Say or type | Where |
| --- | --- |
| "open Notepad", or any other installed app | Anywhere |
| "go to YouTube", or one of 26 other well-known websites | Anywhere |
| scroll down, up, left or right, with "a little" or "a lot" | Any window |
| page down, page up, go to the top, go to the bottom, undo, redo | Any window except a terminal |
| next tab, previous tab, new tab, go back, go forward, reload, zoom in, zoom out, reset zoom | A browser |

Longer requests, such as "scroll down to the comments", go to the model as usual. English only
for now.

An app can open before you finish the sentence. Say "Open Notepad and write a shopping list",
and Notepad opens while you are still talking. This needs Auto mode, and speech recognised on
this computer. If you change your mind right away ("open Notepad, no wait"), nothing opens.
Office and Adobe apps wait for the end of the sentence.

## Sandboxing tool execution

A sandbox is a closed-off place where a command can run without reaching the rest of your
computer. Commands from the terminal and the App run in one by default. If no sandbox is
available, Regent refuses the command.

```bash
regent sandbox status                # what is used on this computer, and its limits
regent sandbox allow example.org     # let commands reach this website
regent sandbox deny example.org
```

On Windows the normal sandbox can't fully block the network. Commands from chat apps need
something stronger, such as a small virtual machine, and are refused without it.
[Sandboxing](others/SANDBOXING.md) explains both.

## Voice calls

In the App, open **Butler** and talk. To ask something over any other program, hold Ctrl + Alt and speak.

The terminal has no calls. `regent call`, which opened one in your browser, was retired on 29 December 2026.

Speech is turned into text and back on your own computer. The first call downloads about 900 MB
of models. The first time you speak English, a faster listener (about 500 MB) downloads in the
background and takes over when it is ready.

After 10 minutes without a call or a question the speech models leave memory. They load again when
you hold the keys or open a call. Set `REGENT_VOICE_REST_MINUTES` to change that (`0`: they stay).

Regent can look at your screen ("do you see this?") and through your camera ("what am I
holding?"). If you don't allow the camera, the call is sound only. Looking never needs a card.
Clicking, typing, changing files and running commands do: tap **Allow** or say yes. Auto mode
covers calls too, and you can still be
[asked before what can't be undone](#ask-only-before-what-cant-be-undone). To get every card on
calls, set `REGENT_VOICE_AUTO_APPROVE=0`.

Ask for something big, such as "research X and write it up", and it runs in the background. You
can keep talking, ask how it is going, and hear the result when it is done. `regent jobs` lists
background work in the terminal.

An online model can also listen and speak directly. That is called [Live AI](others/live-voice.md). It
is off by default, because it sends your voice to that provider.

## More you can ask for

| You want | Do this |
|---|---|
| A slide deck, report, spreadsheet or PDF | Ask for it. Regent makes a real PPTX, DOCX, XLSX or PDF file |
| A change in your code | `regent code "<task>"`. You see a plan first. A big task goes on for hours if it has to. If it broke tests that passed before, and two repairs didn't help, the change is taken back and kept in git |
| A job that goes on after a restart | Turn on **Jobs go on by themselves** under Settings, Safety, or `regent jobs auto on`. It also waits when your plan's limit is reached. It uses your plan while you are away, so it is off at first |
| Your notes and links as linked pages | `regent library add <file or link>`. It shows the size and asks first |
| Something every morning | `regent cron add news --schedule "daily 09:00" --prompt "<text>"` |
| Someone else to talk to | A profile: it has its own character, picture and notes about you. Make one on the App's **Profiles** page, or with `regent profile create coach`. Chats, memories and keys are shared by all profiles |
| Someone to do your tasks | An agent: it does tasks from your board by its own instructions. Make one on the same page, or with `regent agents create`. Agents start by themselves only after you turn on **Work on tasks by themselves** there |
| Work and home apart | `regent --space work chat` is a separate Regent, with its own keys, settings and chats in `~/.regent-profiles/work` |

## Faster tools: Jev (optional, off by default)

This lets Regent ask Jev, a small and fast decision model from TypeSafe, quick questions such as
"which tools will this need?". With a good early answer, Regent loads those tools at once, so
"what's the weather in Cebu" can start sooner. Questions that need no extra tool don't get
faster. Regent never waits for Jev, and a late or unsure answer changes nothing.

```bash
# 1. A key: TypeSafe's, or the OpenRouter key you already have
<paste> | regent keys set TYPESAFE_API_KEY --stdin
# 2. Try it. This sends one made-up sentence, none of your data
regent gatekeeper test
# 3. Turn it on. It shows what leaves your computer and asks first
regent gatekeeper on
regent gatekeeper calls on   # on calls too
regent gatekeeper shadow     # or only watch: Jev is asked, nothing changes
regent gatekeeper            # today's spending and speed
regent gatekeeper off
```

Would you rather keep it all at home? Let a small model on your own computer answer instead, through
Ollama, LM Studio or llama.cpp. Nothing leaves the computer, there is no key and it costs nothing:

```bash
ollama pull qwen3:1.7b
regent gatekeeper backend local
regent gatekeeper model local qwen3:1.7b
regent gatekeeper test
regent gatekeeper on
```

LM Studio listens somewhere else: `regent gatekeeper base-url local http://localhost:1234/v1`.

The App has the same switches in **Settings → Faster tools (Jev)**. The daily limit is $0.50;
change it with `regent gatekeeper budget --daily 1`.

Going back to an older Regent? Run `regent config unset gatekeeper` first, because older versions
refuse settings they don't know.

## Going deeper

- `regent help` lists every command, and `regent <command> --help` explains one
- [Every command on one page](reference/commands.md)
- [Every environment variable](reference/env-vars.md)
- Rules, commands and notes for your project
- Regent at work on GitHub
- [Working from the terminal and in scripts](reference/cli-guide.md)
- [How Regent stands up to known attacks](reference/security-attacks.md)

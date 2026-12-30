# Everything new and fixed since 0.1.6

From 19 September to 30 December 2026, grouped by subject. Problems that only existed between two unpublished versions
aren't listed. Dates and details are in the [changelog](../../changelogs/CHANGELOG.md).

## Voice calls (Butler)

New:

- Regent can act during a call, after your yes. With Auto mode on, he asks only before the risky things.
- Share your screen or camera, and choose which camera and microphone he uses.
- Show him a picture or a file: drop it on the call, paste it, or press the paper clip.
- Pictures, GIFs, YouTube videos, maps and 3D models open on the stage. Move, resize or close them, or fill the screen.
- Diagrams drawn live in dots, growing while he speaks: maths, physics, 49 kinds for biology, computer science, mind maps,
  flow charts, and 3D bodies you can turn.
- English is heard on this computer with Parakeet. Other languages use Whisper, or an online service.
- Voices from ElevenLabs, Cartesia and NVIDIA, with several keys each and a stand-in that sounds alike.
- Live AI: online models that listen and speak by themselves, or LocalAI on your own computer. They can use your apps,
  files and memory, and you can talk over them.
- Butler has a face in dots, a man's or a woman's, to go with the voice. Or choose the voice animation alone.
- Ruth, Regent's female counterpart: her face, her voice, and "Hey Ruth".
- He lets you finish a thought, and stops when you speak. A television or another person in the room doesn't stop him.
- "Should I remember this?" is asked aloud, and a card shows the sentence.
- Butler and Regent anywhere can be open at the same time, and tell you when a background job ends.
- The speech models leave memory when nobody talks: about 0.04 GB instead of 1.2 GB.

Fixed:

- Butler said nothing when the model forgot to close its drawing.
- Sharing the screen while the call was still connecting shared nothing.
- Your words were dropped while Regent was thinking, and long questions were cut off at 12 seconds.
- Your first and last words are heard. The microphone opens as soon as you press the keys.
- Regent took your question for his own echo when it repeated words of the answer.
- An unplugged headset, a silent microphone or a busy camera broke the call, or blamed your permissions.
- An old voice engine answered new calls with "missing or wrong call token".
- A question card on a call shows the whole command, not its first 140 letters.

Gone: `regent call`, which opened a call page in the browser. Calls are in the App now.

## Regent anywhere (hold Ctrl + Alt)

New:

- A pop-up over any program that answers, stays for follow-ups and types its answer as it speaks. You can type to it too.
- It draws arrows, underlines and numbered notes on your screen, on any monitor.
- Step-by-step guidance that waits for your click.
- A mouse cursor of his own for clicking, typing, scrolling and dragging, with three speeds.
- Practice mode: he shows what he would click, without clicking.
- Several steps from one request. He stops at the first surprise and checks what came of it.
- Commands without a model, such as "click Save", "scroll down", "close this tab" and "switch to Word".
- Forms, dropdowns, dates, sliders and tick boxes are filled in one step each and read back.
- Bold words, lists and links arrive formatted in a mail or a document. A name is signed in handwriting.
- Keys held down, every kind of click, windows moved and resized, exact volume and brightness.
- Settings pages, apps and 27 websites open directly, some while you are still talking.
- Take the mouse and he makes room. Ctrl + Alt + Shift + Esc stops him wherever he works.
- Hide apps from Regent. They are black in every picture he takes.
- "Hey Regent" opens it. Off by default.
- Your main model can look at the screen itself, which saves one or more model calls.

Fixed:

- He refused more than half of his own clicks on a scaled screen.
- A click took 516 to 1,122 ms and now takes about 1 ms.
- He pointed at the wrong place, answered twice, and spoke before the mark was there.
- Esc didn't stop a question that was still being asked.
- He called things done that weren't. Now he looks, and does the rest first.

## Chat, in the App and the terminal

New:

- Your message can interrupt Regent or wait its turn, in a list you can edit.
- Copy, edit and try again under every message. A half-written message stays, with its files.
- "Search everything" (Ctrl K) finds chats by what was said and settings by what is on them. Find in a chat, and switch
  with Ctrl + Tab.
- `/goal`, `/subgoal`, `/steer`, `/plan`, `/review`, `/rollback`, `/branch`, `/worktree`, `/focus`, `/timestamps`, `/btw`,
  `/undo`, `/retry`, `/init`, `/prompt`, `/image`, `/paste` and `/queue`.
- `/usage` shows what your chats used and cost, `/context` what fills a chat, `/insights` where it all went.
- Pull a file, a change or a web page into a message with `@`. Regent reads a project's `AGENTS.md`.
- Paste pictures, files, folders and PDFs. Every file Regent makes stands under his answer, ready to open.
- An effort slider from Low to Ultra, Fast mode, and a switch for thinking. You can read what the model thinks.
- Swarm: up to a number of agents you choose share one request.
- A Run button on commands Regent gives you.
- Bring your old chats from Claude Code and Codex.
- Long permission questions fold up, and show code with real lines.
- A new look for `regent` in the terminal: named chats, tables that fit, code blocks, plain words for every step.
- `regent --continue`, `/resume`, `--json` on every list, and `git diff | regent ask "review this"`.

Fixed:

- Answers took 10 to 30 seconds, because the cheapest host was the slowest.
- Regent could repeat the same lookups for minutes without answering.
- Leaving a chat and coming back lost the running answer, a waiting question, or the steps.
- A stopped answer lost its words. Letters such as é or 你 could turn into "�".
- An emoji and one Backspace froze the terminal chat for good.
- `/new` and `/clear` in the terminal only cleared the screen, and the old conversation went along.
- Errors come in plain words, with what helps beside them.
- Deleting a chat also deletes what Regent had kept of it for himself.

## Coding

New:

- The chat and the terminal show the code while Regent writes it, in the colours of a diff, with every step.
- An editor beside the chat that opens at once. Its file list says what is new, changed, renamed or deleted.
- Changes file by file, and commits with a message Regent can write.
- A change to several files happens whole or not at all, and an edit that doesn't fit says why.
- New rules for coding: read before changing, change every place that uses it, test first, look for the cause.
- The next coding task in a chat goes on where the last one ended. Two projects can have one at the same time.
- `/rollback` brings back what a coding task changed, and files Regent deleted.
- On Windows, Regent asks once for each project whether its builds and tests may run outside the sandbox.
- `regent code` shows every step, asks its questions in the terminal, and names the files it changed.
- 17 new skills, for example for debugging, code review, writing and video.

Fixed:

- Edits failed on files with Windows line endings.
- One stopped coding task blocked every later one, and some stopped before they began.
- A test run that the sandbox stopped counted as a failed test.
- A long file could lose its end unnoticed, and files over 1 MB were skipped in a search.
- A yes inside a coding task arrived nowhere, so it waited two minutes and gave up.

## Models, plans and cost

New:

- Your ChatGPT plan as a provider: sign in with OpenAI, no key needed. It can make pictures too.
- Plans with a key: OpenCode Go, Alibaba, Xiaomi, StepFun, MiniMax and Ollama.
- Current model lists for more than 30 providers, with plain names, and prices for OpenRouter.
- A list of stand-ins that take over when a model can't answer, and hand back when it can.
- Another model for summaries, helpers, learning, calls or the final answer, if you like.
- Models on your own computer (Ollama, LM Studio, llama.cpp, vLLM), also for pictures and with effort levels.
- Far less is sent with each request, and providers can reuse most of it. Long chats cost much less.
- Faster tools (Jev), an optional helper that picks the tools for a question sooner. Off unless you turn it on.

Fixed:

- "Out of credit" with money left. An empty account, a key's own limit and a balance tied up for a moment are three different messages now.
- After one refusal a stand-in answered for the rest of the conversation.
- The first key you add works at once, whichever provider it is for.
- "What model are you?" gets a true answer.

## Agents, board and schedule

New:

- A Board with every task for you and your agents. Drag cards, correct them, pick many at once.
- Regent's own work stands on it. A card is done when the work is done, and says when it is stuck, and why.
- Agents with instructions, tools, a model and notes of their own. Accept their work, or send it back with a few words.
- Tell an agent something while it works. Several work side by side.
- Background jobs you can see, steer, pause, compare and undo.
- Scheduled jobs can do what a chat can, for up to 45 minutes. A form sets them up: days, weekdays, once, or a cron line.
- Profiles: different characters to talk to, each with its own picture and notes about you.

Fixed:

- Daily reminders could ring hours off. "In two hours" was set up as every two hours.
- A task nobody finished stood in "working on it" for ever.
- A background job's question ran out unseen and was written down as your "no".

## Making things

New:

- Create: films, posters, mockups and prototypes with a live preview and earlier versions. He plans a film first and looks at the result.
- Prototypes behave like the real thing, and Regent tries every button before he shows you one.
- Exports to MP4, MOV, WebM, GIF, HTML, PDF and PNG, up to 4K at 60 frames a second.
- Your own clips, background removal, 175 free sounds, fades and an even loudness.
- Documents Regent designs himself: PDF, PowerPoint, Word, and Excel with formulas and charts.
- Pictures and AI video through OpenRouter, OpenAI and Higgsfield, with the price shown first.
- Pictures, clips, music and sounds from free programs on your own computer.
- Files: everything Regent made in one place, with previews that load nothing from the internet.

Fixed:

- Every document looked like the same template. Photos on slides were stretched.
- One picture Chrome couldn't take ended a whole film.

## Memory, Library and learning

New:

- The Library: linked pages from your files and links, each line with its source, readable in Obsidian.
- A check for broken links, missing sources and contradictions.
- A redesigned knowledge graph with search, colours and a timeline, and with you in the middle of what you told him.
- Plain facts are saved at once. What could steer Regent later waits for your yes, right in the chat.

Fixed:

- Approving a memory did nothing when Regent's short memory was full.

## Connections and messaging

New:

- 74 ready-made connectors with logos, groups and search, and sign-in in the browser. Among them Blender, Notion, GitHub, Google Drive, ElevenLabs, Runway and Kling.
- You tick which of a connector's tools Regent may use, and whether he has to ask.
- 18 chat services. Regent answers there while the App is closed, with your own model and settings.
- He asks before risky steps in the chat app too: with buttons in Telegram, elsewhere with "approve" or "deny".
- The page says how to set each one up, and what is wrong when one stops.

Fixed:

- One odd tool kept a whole connector from connecting.
- Slack, WhatsApp and Messenger couldn't finish their address check, and WeChat lost about half of its messages.
- Jira, Azure DevOps and Trello answered their own comments.

## Safety

New:

- Commands run in a sandbox, on by default, on Windows, macOS and Linux. Windows has a small virtual machine as well.
- Auto mode asks before things that can't be undone, cost money or reach other people, and hardly otherwise.
- What Regent reads can't act for you: no lasting memory, later job, deletion or message without your yes.
- Web pages, pictures and films can't use Regent to carry your words out.
- Regent asks before he publishes something, throws work away or deletes files by a pattern.
- In chat apps only you are in charge. Guests can chat and nothing more.
- Your keys, sign-ins and the settings that guard you can't be changed by the model, and programs can't read them.
- `regent keys lock` for Windows, macOS and Linux.
- A log of who allowed and changed what, with names and never with values.

Fixed:

- A file in your project could take over the programs Regent starts, or choose the engine that gets your keys. **Every version up to 0.1.6 has this. Please update.**
- A document could place a file outside its folder.
- A recorded message from a chat app could be sent again and still count.
- A key could follow a server's redirect to another address, or show up in a log.
- `regent debug` left private settings in its report.
- Packages with known security holes are updated.

## Install, update and look

New:

- One new look for the App, the pop-ups and Setup: dotted paper, light or dark, with the menu at the left.
- Nine languages: English, Filipino, Spanish, simplified and traditional Chinese, Japanese, German, French and Russian.
- `regent update --apply` and `--rollback`, and updating from inside the App. Updates are signed.
- The App on Linux, also on Fedora 45 and Ubuntu 26.04.
- Setup in the terminal starts with the providers a new person can use, and says what a key is and where to get one.
- `regent doctor` tries your model, and says what is wrong.

Fixed:

- Settings that said "saved" and changed nothing until the next start.
- Every command took 2.3 seconds on a new computer. Now 0.3.
- Regent didn't start on Windows accounts with letters such as Ü or ñ.
- Removing Regent could take a folder of yours along, or leave his start-up entries behind.

Gone: the old web page and the Python voice server. The App and Regent's own voice engine replaced them.

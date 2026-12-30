# Every change from 0.1.6 to 0.2.0

Grouped by subject. Dates and details for each line are in the
[changelog](../../changelogs/CHANGELOG.md). In numbers: 716 commits between 19 September and
23 December 2026.

## Voice calls (Butler)

New:

- Regent can act during a call, after your yes. With Auto mode on, it doesn't ask.
- Share your screen or camera, and choose which camera and microphone it uses.
- Pictures, GIFs, YouTube videos, maps and 3D models open on the stage. You can move, resize and close
  them, or make them fill the screen.
- Maths figures, flowcharts, state machines, class diagrams and more school subjects, drawn live.
- English is heard on this computer with Parakeet. Other languages use Whisper, or an online service.
- Voices from ElevenLabs, Cartesia and NVIDIA, with several keys each and a stand-in that sounds alike.
- Live AI: 12 online models that listen and speak by themselves, plus LocalAI on your own computer.
- Butler and Regent anywhere can be open at the same time.

Fixed:

- Butler said nothing when the model forgot to close its drawing.
- Sharing the screen while the call was still connecting shared nothing.
- Your words were dropped while Regent was thinking, and long questions were cut off at 12 seconds.
- Regent took your question for its own echo when it repeated words of the answer.
- An unplugged headset, a silent microphone or a busy camera broke the call, or blamed your permissions.
- An old voice engine answered new calls with "missing or wrong call token".
- The local voice starts its first words about a quarter sooner.

## Regent anywhere (Ctrl + Alt)

New:

- A pop-up over any program that answers, stays for follow-ups and types its answer as it speaks.
- It draws arrows, underlines and numbered notes on your screen, on any monitor.
- Step-by-step guidance that waits for your click.
- Its own mouse cursor for clicking, typing, scrolling and dragging, with three speeds.
- Practice mode: it shows what it would click without clicking.
- Several steps from one request. It stops at the first surprise.
- "Scroll down", "next tab", "undo" and similar commands without a model.
- Apps and 27 websites open while you are still talking.
- Take the mouse and it pauses. "Go on" continues.
- Hide apps from Regent. They are black in every picture it takes.
- "Hey Regent" opens it, off by default.
- You can type to it, talk over it, or stop it with Esc.
- Your main model can see the screen itself, which saves one or more model calls.

Fixed:

- It refused more than half of its own clicks on a scaled screen.
- A click took 516 to 1,122 ms and now takes about 1 ms.
- It pointed at the wrong place, answered twice, and spoke before the mark was there.
- Esc didn't stop a question that was still being asked.
- Screen reads timed out with a slow picture model. A second model now helps after two seconds.

## Making things

- Regent Create: motion, mockups and prototypes, with a live preview and earlier versions.
- Exports to MP4, MOV, WebM, GIF, HTML, PDF and PNG, up to 4K at 60 frames a second.
- Your own clips, background removal, 175 free sounds, fades and an even loudness.
- Projects can be archived, renamed and deleted.
- Documents that Regent designs itself: PDF, PowerPoint, Word, and Excel with formulas and charts.
- Pictures and AI video clips through OpenRouter, OpenAI and Higgsfield, with the price shown first.
- Pictures, clips, music and sound effects from free programs on your own computer.

## Memory, Library and learning

- The Library: linked pages from your files and links, each line with its source, readable in Obsidian.
- A check for broken links, missing sources and contradictions.
- A redesigned Knowledge Graph with search, colours and a timeline.
- Plain facts are saved at once. What could steer Regent later waits for you.

## Chat in the App and the terminal

- `/goal`, `/subgoal`, `/steer`, `/plan`, `/review`, `/rollback`, `/branch`, `/worktree`, `/context`,
  `/focus` and `/timestamps`.
- `/btw`, `/undo`, `/retry`, `/init`, `/prompt`, `/image` and `/paste`.
- Pull a file, a change or a web page into a message with `@`.
- Regent reads a project's `AGENTS.md`.
- Paste pictures, files, folders and PDFs. Preview code files and open files beside the chat.
- Find in a chat, switch with Ctrl+Tab, and save a report for a bug.
- An effort slider from Low to Ultra, in the App and the terminal.
- Background workers you can see, steer, pause, compare and undo.
- Agents with characters, your own drawings, and a map of who does what.
- 17 new skills, for example for debugging, code review, writing and video.

Fixed:

- Answers took 10 to 30 seconds, because the cheapest host was the slowest.
- Regent could repeat the same lookups for minutes without answering.
- Edits failed on files with Windows line endings.
- One stopped coding task blocked every later one.
- Every document looked like the same template.

## Connections

- 55 ready-made connectors with logos, groups and search, and sign-in in the browser.
- 18 chat apps, each checked with made-up accounts.
- Current model lists for 33 providers, and an automatic switch to a backup model.
- Local model servers such as Ollama and LM Studio, also for pictures.
- Jev, an optional helper that prepares each turn. Off unless you turn it on.

## Security

- Commands run in a sandbox, on by default, on Windows, macOS and Linux. Windows has a virtual machine
  as a second kind.
- In chat apps only you are in charge. Guests can chat and nothing more.
- What Regent reads can't act for you: no lasting memory, later job, deletion or message to a stranger
  without your yes.
- Web pages can't use Regent to carry your words out in a link.
- The settings that guard you, your keys and Regent's core values can't be changed by the model.
- Each key goes only to the service it belongs to, and never to programs that Regent starts.
- `regent keys lock` for Windows, macOS and Linux.
- Throwing away work, such as `git reset --hard`, asks first.
- "Ask only before what can't be undone", as a setting of its own.
- `regent debug` leaves out more private settings.

## Install, update and look

- A new Setup, a new icon and one design for the App, the pop-ups and Setup: dotted paper, light or dark.
- Butler has a face on calls, a man's or a woman's to go with the voice, or only the voice animation.
- `regent update --apply` and `--rollback`, and updating from inside the App.
- Regent starts on Windows accounts with letters such as Ü or ñ.
- The App builds and runs on Linux.
- The old web page and the Python voice server are gone. The App and Regent's own voice engine
  replaced them.

## What isn't proven yet

- Paid pictures and clips, online Live AI models, most connectors and chat apps with real accounts.
- An update from a real release. Releases aren't signed.
- The App and the key lock on a real Mac.
- The Library with a real model.
- A voice answer that starts within 350 milliseconds.

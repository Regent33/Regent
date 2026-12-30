# What is new in Regent 0.2.0

Everything here was added after version 0.1.6. "Not yet" says what hasn't been tried or finished.

## A new look

| | |
|---|---|
| ![The page for a new chat in the light theme](images/new-chat.png) | ![The same page in the dark theme](images/new-chat-dark.png) |

- **One sheet of paper,** white or nearly black, with small dots that make room for whatever you read.
- **Chats and tabs side by side.** Drag a panel to the width you like, or fold it away.
- **Settings, Appearance** has the theme, the dots and what you see on a call.

The names, chats and answers in most pictures on this page are made up. [IMAGES.md](IMAGES.md) says which ones.

## Talk to it

| | |
|---|---|
| ![Butler on a call, a man with glasses drawn in dots](images/call-him.png) | ![Butler on a call with a woman's voice, a woman drawn in dots](images/call-her.png) |

- **Calls** in the App with Butler. You can interrupt it at any time, and it draws while it talks: diagrams, maths figures, maps, pictures, videos and 3D models.
- **Somebody to talk to.** Butler looks at you from the paper and moves his mouth when he speaks. A woman's
  voice comes with a woman's face. You can also keep one face, or see only the voice.
- **It hears English on your own computer** with NVIDIA's Parakeet model. On 400 recordings it got 1.7%
  of the words wrong, where Whisper small got 4.3%, and it needs about a quarter of a second per
  sentence. Whisper still hears the other languages.
- **Share your screen or your camera** and ask about what is there. You choose which camera and
  microphone.
- **More voices:** ElevenLabs, Cartesia, NVIDIA and others, with more than one key each. Without a key,
  a voice on your own computer answers.
- **Live AI:** one online model that listens and speaks by itself, if you want that.

![A curve and its tangent, drawn on the stage of a call](images/call-derivative.png)

Not yet: Live AI with a real account, and answers within 350 milliseconds.

## Regent anywhere

![The small pop-up of Regent anywhere next to a letter in a text program](images/everywhere-pill.png)

Hold **Ctrl + Alt** over any program and speak. A small pop-up answers, stays for your next question, and
goes away with Esc. "Hey Regent" can open it too, if you turn that on.

- **It points.** Ask where something is, and it draws an arrow, a line under the words or numbered
  notes on your screen. It can also lead you through an app and wait for each of your clicks.
- **It acts.** It opens apps and 27 well-known websites while you are still talking. "Scroll down" and
  similar short commands happen at once, without asking a model.
- **It has a cursor of its own** for clicking, typing, scrolling and dragging, so you can see what it
  does. Take the mouse and it stops. Say "go on" and it continues.
- **It asks first.** You can also let it work and ask only before something that can't be undone.
- **It doesn't see everything.** Hide an app, and Regent gets a black rectangle in its place.

Not yet: acting on the screen is made for Windows first.

## Make things

![Four scenes from an animation made with Regent Create](images/create-story.jpg)

- **Regent Create** makes animations, posters, app mockups and prototypes from a description. Change them
  by asking, then export as video up to 4K at 60 frames a second, or as HTML, PNG or PDF. It can take
  the background out of your own clips, and mix in music and 175 free sound effects.
- **Documents it designs itself:** PowerPoint, Word, Excel with working formulas, and PDF. You can edit
  them afterwards in the usual programs.
- **Pictures, clips and music from AI.** Online services show the price and wait for your yes. Free
  programs on your own computer work too: ComfyUI, Stable Diffusion WebUI and LocalAI.

| | |
|---|---|
| ![Five slides of an example pitch deck](images/document-deck.png) | ![An example budget in Excel](images/document-budget.png) |
| ![An example school report in Word](images/document-report.png) | ![A picture made on this computer without the internet](images/offline-picture.jpg) |

The offline picture and a [two-second clip](videos/offline-clip.mp4) were made on a laptop with an 8 GB
graphics card. Not yet: a paid picture or clip, and an offline song, which ran out of memory.

## Remember and look up

![The Knowledge Graph with 300 example memories](images/graph-300.png)

- **The Knowledge Graph** shows what Regent remembers as a map. Click a memory to see what it belongs
  to. The timeline shows what it learned, day by day.
- **The Library** is a second brain. Give it files and links, and it writes linked pages about them.
  Every line names its source. You see the cost before anything is sent, and it can check itself for
  dead links and contradictions.
- **It learns by itself, with limits.** Plain facts are saved at once. Anything that could change how it
  behaves later waits for you.

Not yet: how good the Library's pages are with a real model.

## Work with it in chat

![Eleven new commands in the terminal](images/terminal-commands.png)

- **`/goal`** keeps Regent working until a separate check says the goal is met. `/steer` tells it
  something while it works, `/plan` proposes before it changes anything, and `/rollback` puts files back.
- `/btw` asks a side question, `/branch` copies the chat, `/undo` and `/retry` do what they say.
- **Agents with characters:** a map shows who is working on what. You can steer, pause and undo
  background workers.
- **How hard it thinks** is a slider, from Low to Ultra. Ultra plans first, shares big work between agents and
  checks the result. It is the slowest and costs the most.
- Find words in a chat with Ctrl+F, switch chats with Ctrl+Tab, and edit files beside the chat.
- It reads a project's `AGENTS.md`, and 17 new skills come with it.

![A chat with the code editor open beside it](images/chat-editor.png)

![The six positions of the effort slider, from Low to Ultra](images/effort-slider.png)

## Connect it

![The page with ready-made connectors](images/connectors.png)

- **55 connectors,** with sign-in in your browser where the service allows it: Notion, GitHub, Google Drive,
  Figma, Stripe, Whop and more.
- **18 chat apps.** You are in charge there, and everybody else is a guest.
- **33 model providers,** and a switch that moves to a backup when one is down.

Not yet: most connectors with a real account. Four that need no account are proven.

## Safer by default

- Commands run in a sandbox, on Windows, macOS and Linux. Windows can use a small virtual machine.
- What a web page, an email or a file says can't act for you. After reading one, the riskiest steps ask
  you even in Auto mode. We went through 28 known attacks one by one.
- `regent keys lock` locks your saved keys with Windows, the Mac's Keychain or the Linux keyring.
- The programs Regent starts don't get your keys.
- Its core values can't be edited or left out.

## Install and update

![The new Setup](images/setup-welcome.png)

- A new Setup in the look of the App, and a new icon.
- `regent update --apply` installs a new version and `--rollback` goes back. The App can do it too.
- The App runs on Linux.

Not yet: an update from a real release. Releases aren't signed, and there is no Setup for macOS.

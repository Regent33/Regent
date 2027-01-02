# Changelog

## 2027-01-02 — What you build runs with your rights, also while Regent works there

- **On Windows, programs in a project ran with few rights while Regent worked in it,** and for a minute after, also when you or your editor
  started them: an app you had just built couldn't save its settings. Windows starts a program at the level of its file, and the sandbox had marked them all. They
  keep their rights now (ADR-071). Only in the seconds in which one of his commands runs do they wear the mark.
- **No more waiting after each pause in a big project.** It was let go after a minute because of that, and taken again with the next
  command: 40 seconds for 40,000 files under a virus scanner. Now it is half an hour.
- **"Yes, run it outside the sandbox" works for programs that were built inside it.** They were still held back.

## 2027-01-02 — Regent knows your project

- **Rules from the top down** (ADR-069). `AGENTS.md` or `CLAUDE.md` of the whole repository and of each part, and `REGENT.md` or
  `.regent/REGENT.md` for Regent alone. Before, he read only what lay in the folder he was started in.
- **Your project's own commands.** `.regent/commands/deploy.md` is `/deploy` in the App and the terminal, and a skill in
  `.regent/skills` is one too. Those in `.claude` and `.agents` work as well. How.
- **A map of the code** (ADR-070). `code_map` shows what a project declares, who uses it, how two parts hang together and how far a
  change goes, always as the files are at that moment. All of Regent, 4,565 files, fits into about 1,100 tokens.
- **Notes for each project.** What the next session has to know, 2,000 letters at most, only in that project. `/memory` shows them.
- **He finds the tests by himself** in 15 kinds of projects, also where one repository holds several.
- **A day can have a price limit:** Settings, Advanced, or `regent config set limits.dollars_a_day 5`. It covers everything,
  agents and jobs too. It counts what the provider says a call costs; OpenRouter says it, some others don't.
- **Regent works on GitHub:** `uses: Regent33/Regent@main` in a workflow. Write `@regent` under an issue, get a pull request.
  How, and how to stay safe.
- **A build that the Windows sandbox stops is recognized with `2>&1` too.** Regent then asks you whether it may run outside; before, it
  counted as a failed test. The engine's tests run on Windows at GitHub from now on, and that is how it came out.
- **What he builds for people got its own rules:** what the program works out is shown where you look for it, messages say what to do,
  the cursor is where the next step is. They come from the blind comparison, where Claude Code was better at that.

## 2027-01-02 — The App's first start no longer says "Not responding"

- **The window answers from the first moment.** At start the page asks for the voice, and that call ran on the window's own
  thread. Windows programs start one at a time within a program, and the engine was starting just then, held by the virus
  scanner that looks at every new program once. So the window stood still for 13 to 14 seconds after each install or update
  (measured 4 times out of 4 with McAfee). Now: 0, three times out of three. The same went for the start of every call.
- **Setup lets the scanner look ahead of time.** When it is done it runs the engine, the App and the terminal program once, in
  the background, with `--version`. Without that the first `regent` in a terminal took 27 seconds here, and the second 0.03.

## 2027-01-02 — Setup on Windows works for everybody

- **McAfee stopped Setup, and now there is nothing to stop.** It took the script that put the files in place for an attack. Setup
  puts them in place itself (ADR-068).
- **Removing Regent ends only what lies in his folder.** It ended every program that was called like one of his.
- **People who aren't administrators get their own Regent.** With somebody else's password he went into that person's account.
- **Another folder means that he moves:** ffmpeg and your own files come along, what starts him at sign-in follows, and the old
  folder goes. Before, it stayed for ever.
- **A Setup that was closed or cut off half way** is put right by the next one, which refused the folder before. Its window stays
  open while files move.
- **A full disk is said before anything is touched,** a failed Setup leaves no empty folder, and the 40 MB that Setup's own window kept
  are gone when it closes. A second double-click brings the first window to the front.

## 2027-01-02 — Big coding work gets a second look

Two judges who didn't know whose program was whose gave Regent's 61 and 41 points, Claude Code's 86 and 85, and Codex' 54 and 39 (ADR-067).

- **Someone who didn't write it tries big work before you get it:** a fresh session with the order in hand, which reads, runs
  and uses it and can't change a file. What it finds goes back to the writer once. If the repair breaks the tests, the files
  are as they were before it.
- **Regent has a screen of his own for web pages** (`try_page`). He starts the project's server, clicks, types and presses keys in
  a browser you don't see, looks at the pictures, also in a phone's size, in the dark and with two people at once, and is told
  how long each step took. It reaches that one server and nothing else on your computer.
- **A new program is begun differently:** one hand, the data and the interfaces first, then the thinnest path from end to end.
  Helpers who wrote parts at the same time made parts that didn't fit.

## 2027-01-02 — The sandbox, after three harsh testers

One for each system. The one for Windows worked in it for an hour. What the other two found was tried out on a real Linux and on
GitHub's Macs: 22 of 44 tests failed on Linux before, and none of 54 does now.

- **All systems: Regent's own clean-up could be made to start a program.** A prepared repository inside a project had his `git`
  fetch something through the program it named, outside the sandbox. It fetches nothing any more.
- **Regent's keys are out of sight.** Another program of yours could ask the system what Regent was started with, and on a Mac so
  could a command in the sandbox. He now takes his keys out of there before anything else. What your other programs were
  started with can still be asked on a Mac: no sandbox there can forbid it, and `SECURITY.md` says so.
- **Linux: a link in a project could open your keys,** a new key saved while a command ran lay open, and a repository could be
  swapped for another that starts a program. All three are closed, and so are the keys that Linux keeps for your login. A disk
  that you plug in meanwhile can be read and not written.
- **macOS: a command could take the guard off a folder by moving it,** read what you type in another terminal window, and go on after
  it was stopped. Now it can't.
- **`git init` in an empty project stays,** and so do a remote and a name you ask for. Everything was put back before, so a new
  project could never get a repository. What could start a program is taken out of it.
- **A rebase, a cherry-pick or a bisect goes on with the next command.** Its state was put back each time. And your own git at work
  in the same folder keeps its lock.
- **`python -m venv`, `pip install ./folder`, `next build`, Go and uv work on Windows.** Servers, `tsx`, Python's process pools and
  Postgres work on macOS and Linux.
- **Endless output no longer fills your memory.** The first and last 8 MB are kept.
- **On macOS and Linux a program asks its own server directly,** and a command has no way to the terminal window that Regent was
  started in. On a Mac you are asked once before a command may reach the servers on your computer.
- **A stopped command says more often why, and what works instead.**

## 2027-01-02 — Two projects at once stay apart on Windows

- **A command in one chat could change some files of a project that another chat was working on at the same time.** Only files with
  rights of their own, which Windows asks before the rights of the folder. Your own computer had none of them, and
  GitHub's had nothing else. They are kept apart now too, and get their old rights back afterwards.

## 2027-01-02 — Linux and macOS: servers that end, and pages that open

- **A stopped command takes along what it had started,** as it did on Windows already. Without the sandbox, only the command itself
  ended, and a server or a build that it had started went on.
- **`try_page` opens a project's own server on Linux.** The sandbox there has a network of its own, so the page couldn't be
  reached and only files could be opened. Now that one port has a door, for as long as the page is used. Nothing gets out
  through it.

## 2027-01-02 — The hidden browser starts on more computers

- **An old Edge no longer stops films, posters and PDFs.** A fresh Windows brings one that is too old and ends at once, and Regent
  took it although a newer browser was there. Now he tries the next one, and knows Brave.

## 2027-01-02 — Films cut clean, fit a phone and sound right

Measured on two films made through Regent's own tools, once with the old code and once with the new.

- **A cut is a cut.** Between two scenes the picture sank into the background for 17 frames, at every one of seven cuts. Now no
  frame does. `Regent.show` takes a fourth number where a fade is meant. A film made before keeps its fades until it is
  edited: an edit brings the new kit.
- **Regent sees the film before he exports it.** Nine moments of it come back as one small picture, each with its second, and an
  empty frame is named. That found an empty last scene in the first test film.
- **Words on a vertical film are measured.** What lies under a phone app's buttons (the top 14%, the bottom 35%, 6% at the sides)
  or is smaller than 55 px is named with its pixels. The class `for-phone` has the right margins and sizes.
- **Pictures a 3D program rendered become a film:** give `edit_video` the folder and how many make a second. Missing or broken
  pictures are named, where ffmpeg would have made a shorter film without a word.
- **The sound keeps its balance.** One gain for the whole film, tried out on the encoded sound, brings it to -14 LUFS with its
  peaks under -1 dB. Before, soft music sank by 26 dB once something loud had passed; now by less than 1. `loudnorm` does the
  same.
- **The export says what it heard:** loudness, peak, silences, and for each cut how far its sound is from it.
- **Music with a tempo, free.** The `create` skill has a bed made in the page, with the scenes cut on its beats.
- **The preview shows the whole film,** in at most 150 frames, and not its first 5 seconds.

## 2027-01-02 — The 3D review finds what is wrong

Measured with 16 small scenes with one fault each, five clean ones, and twelve models by artists (ADR-061).

- **Sixteen of sixteen faults are found; before, not one was named for what it is.** A part that hovers a millimetre, sank into the desk, goes right
  through another or can't be seen; faces that flicker or look inwards; a scale that isn't applied; a jump; a plane that
  flies through a desk; a black or burnt-out picture. The worst stands first. The five clean scenes get no complaint.
- **A plane may fly.** Regent is told what has air around it and how far it is from the rest. He fixes what should be attached,
  and names what flies on purpose.
- **Several reference pictures in one look.** For each, the review finds the side it was taken from and shows the model from
  there, with how much of the outline is the same and head and feet up close.
- **Motion in numbers:** speed, jumps, which side goes first, how low it flies, how big it is in the picture, and its path.
- **The last look is the real one:** the scene's own camera, in its own shape, 1280 points wide.
- **Regent renders stills and films from the saved file** in a Blender of its own, frame by frame. After a stop or a crash he
  goes on with the first frame that is missing.
- A scene that was set up to save a film could not be reviewed at all. Now it can.
- The 3D skill says how metal gets something to reflect, and what to do when Blender is gone in the middle of the work.

## 2027-01-01 — Tests and builds run in the Windows sandbox

- **`npm test`, `node --test`, Vitest, Vite, `cargo` and `pytest` work in there** (ADR-066). One program couldn't start
  another and read what it says. So Regent wrote code on Windows that he couldn't test when nobody was there to let the
  build out. The question "may this project build outside the sandbox?" now comes only when one is stopped all the same.
- **And it got tighter.** Every desktop of yours now says no to sandboxes, and so do the folder of another chat at work and
  `LocalLow`, where games keep their saves. Each is tested by an attack that has to fail.
- **Python's temp folders work in there,** so tests with `tmp_path` or `tempfile` do.
- **Packages come when a project needs them.** `npm install` and `pip install` stood still until you allowed each address by
  hand. Now Regent asks as he needs npm, PyPI, crates.io or another public package store, and Auto mode may say yes. After
  he read something from outside only you can. Every other address stays closed.

## 2027-01-01 — Projects on a second drive, and a lighter App

Found in the first long coding test (Regent wrote it blind: 114 of 117 checks, without running one command).

- **Commands run in projects on other drives.** On Windows a second drive lets you change things, but not mark a folder, and
  the sandbox marks the folder it works in. So on `D:` no command ran at all: no test, no build. In a folder of your own
  Regent now gives your account the missing right. Where the folder belongs to another Windows account, often the one from
  before Windows was installed again, he says so, with the one command that puts it right.
- **Trying your own server is no download.** A test script that asked `http://127.0.0.1` counted as text from the internet,
  and from then on every command waited for your yes, in Auto mode too. `curl` to your own computer was free already.
- **The App has less to do.** Measured on a 165 Hz screen, in milliseconds of work for each second:
  - A new chat that nobody touches: 463 before, 53 now. The glint on the glasses made the whole page draw itself again and
    again, also behind Settings and the startup screen.
  - Another page in Settings: 804 before, 338 now.
  - The startup screen: 901 before, 698 now. The graphics card draws its dots.
  - Opening a long chat holds the App up for 63 ms, and not for 263. Its code gets its colours block by block.
  - The message box measures itself when its words change, and no longer with every word of an answer.
- The Windows sandbox is tested as an ordinary person too. GitHub's own account has every right, so it never saw this.

## 2027-01-01 — English is heard by Parakeet again

- **New installs get the faster listener for English.** Its publisher replaced the file on 25 December, and Regent takes only
  the file that was measured. So everyone who installed since then was heard by Whisper instead. The new file is measured
  now: the same words of 176 are wrong with it as with the old one.
- **A replaced file isn't downloaded any more.** Regent fetched its 500 MB again after every start, as soon as somebody
  spoke English, only to throw them away. Now he sees by its size that it is another one.

## 2027-01-01 — The sandbox leaves your browser alone

On Windows. In 0.2.1 since its files were replaced this evening.

- **Brave starts again.** So that no command reads your cookies and saved logins, the sandbox closed Brave's whole folder. A
  Brave that is installed only for you has its program in there too, and its own protected processes could not read it: it
  crashed at the start. Now only the profile (`User Data`) is closed. The same goes for Chrome, Chromium, Edge and Vivaldi.
- **Netflix and dictation work again in Edge and others.** Browsers keep such parts of their program (Widevine, speech
  recognition) in the folder of the profiles. They stay usable now, and everything of yours beside them stays closed.
- **Telegram's program isn't closed any more,** only its data.
- **The folder Regent works in is let go a minute after the last command,** and not after half an hour. While it is held,
  programs in that folder start with low rights, also when you start them, and can't save their settings.
- **The old mark goes away by itself** the first time a command runs in the sandbox. The profile gets a mark of its own
  first, so it is never open in between.
- More kinds of Brave are covered, Brave Origin too.
- The Windows sandbox is now tested on GitHub with every change, like those for Linux and macOS. One test starts a real
  Chrome after a command has run in the sandbox.

## 2027-01-01 — Jobs go on by themselves, if you want

Off until you switch it on (ADR-065): in the App under **Settings, Safety**, in the terminal with
`regent jobs auto on`.

- **After Regent was closed,** a job goes on where it was, with the same tools, folder and permissions. Before, you had to
  start it again from the beginning.
- **At your plan's limit,** or without a connection, a job waits and asks again. Before, it ended there, whatever it had
  done until then. Its card says that it waits.
- Regent can't switch this on himself, because it uses your plan while you are away.
- The worker is told to keep the whole task, and not to make it smaller to be done sooner.

Found on the way:

- **A film is watched before it counts as done.** In a job, a 3D model or a program had to be looked at after its last
  change. A film didn't: its first picture was enough. Now a job that renders, cuts or exports a film watches it.
- **Archived and Select stay on the right of the Board.** With the switch off, its longer line pushed them onto a second row,
  and with it on they stopped in the middle. Now only the line breaks when there is little room.
- **Slides with pictures come out every time.** On some computers a slide with a picture failed with "the browser gave no
  layout back", because the page didn't wait for the picture.

## 2027-01-01 — Coding jobs know their task, and keep their work

Found in the first real job with the new check.

- **The first try counts.** In a background job the coder got only what the model added, such as "check each option",
  because the tool said that the user's message goes along, and a job has none. It answered that it needs the specific
  change. Now the job's own task goes along, with whatever you send it while it works.
- **One card for one job.** Such a job put a second card on the Board for the same work.
- **A new project without tests keeps its work.** `npm test` and `pytest` end with an error when there is nothing to test.
  Regent took that for red tests, tried two repairs, and then took back everything it had made. Now no tests is no
  failure, and a project that has no tests is checked by its types or its build.
- **Only work that broke the tests is taken back** (ADR-064). When they are still red after two repairs, Regent looks whether
  they passed before. If they did, the files go back to how they were. If they were red already, or there were none, the
  work stays, and the report says that they are red. Before, all of it was deleted either way.
- **What is taken back is kept.** Git keeps all of it first, and the report says how to get it back with one command. It
  isn't a branch, so a push never takes it along. If it can't be kept, nothing is taken back.
- **Long work goes on by itself.** A turn ends after 90 steps, and a job or coding task stopped there, half done. Now the
  next turn starts by itself, until the work is done, or three turns in a row changed nothing. A job may take 24 hours
  instead of 45 minutes, and is sent back to finish ten times instead of twice. Your token limit still counts.
- **`regent code` waits as long as the work takes.** It gave up after 10 minutes.
- **A repair sees what went wrong.** It got one line of the output, often only "to rerun pass `--lib`". Now it gets the end
  of all that the tests printed.

## 2027-01-01 — Regent Setup opens at once, and takes the folder you choose

For Windows. The owner chose a folder of their own, and nothing was installed.

- **The download opens Regent Setup itself.** A plain wizard stood in front of it and asked for a folder that was only for
  Setup. With a folder such as `D:\Program Files`, it left a dead shortcut and no Regent.
  ([ADR-063](../adr/ADR-063-the-setup-file-opens-setup.md))
- **Any folder works.** One that needs administrator rights works once you choose Yes when Windows asks. The message says so.
- **A newer Setup suggests the folder Regent is in,** also when it isn't the usual one.
- **Dead entries of the old wizard go** the next time Setup opens.
- **The last page of the uninstaller is tidy.** Its words ran across Regent's hair, and the button sat on his forehead.
- **The uninstaller says what it is, and where your data stays** in a way that Windows understands: `%USERPROFILE%\.regent`.
- **A library of the Linux App is newer.** `zbus` had a fault that could make a service stop answering (RUSTSEC-2026-0752).

## 2026-12-31 — A job checks its work before it says "done"

For 0.2.2. Of the owner's 48 background jobs, 16 ended right after a change that nobody looked at, and nine drawings that
never began ended with the same word as finished work.

- **A job looks at its result after its last change.** If it doesn't, Regent sends it back once to look. This needs no
  model: the engine sees it in the job's steps. An agent that works on a card of the Board does the same.
- **Then its work is compared with what you asked.** A short check reads what the tools really returned. If something is
  missing, the job goes on with exactly that, twice at most.
- **"Finished" and "stuck" mean what they say.** A job that couldn't do its task is reported as stuck, its report ends
  with what is still open, and its card stands under "Stuck". Before, it counted as finished.
  ([ADR-062](../adr/ADR-062-a-job-is-compared-with-its-task.md))
- **`/btw` and `/goal` see the newest part of a long chat again.** After a chat had been shortened they read only the old
  half, so a goal could look unmet for ever.

## 2026-12-31 — Songs open, "remember this" works, and learning asks nothing

In 0.2.1. From the owner's next call: Regent was stopped once, as built the day before, and still said no.

- **The Board has an archive.** Put a card away from its window, several with "Select", or all of "Done" at once. It keeps
  its words and its result, no agent picks it up, and "Put back" returns it to the column it came from. One an agent works
  on stays. In the terminal: `regent kanban archive`, `unarchive` and `list archived`, and you can ask Regent for it.
- **Outlined buttons are solid.** "Archived", "Back to the board" and every other button of that kind had no fill, so the
  dots of the paper showed through. Under the pointer they get a shade stronger.
- **A new terminal chat doesn't wait for git.** The branch is read from the project's folder.
- **New scroll bars in the whole App.** A round pill a little away from the edge, which ends before a round corner. The old
  one ran into the corners and looked cut off there. It gets stronger under the pointer, and teal while you drag it.
- **Three helpers for one question count as three.** The step said "1 agent" when the same question went to several models.
- **The terminal looks calmer and says more.** The king and the frame around the welcome stayed. New in it: your last three
  chats, to go on with one by its number, also when a job of theirs stopped halfway; and Skills, Tools and Commands in plain
  words with the useful ones first. In a chat your words have a bar in front and Regent's answers no box. A step tells how
  it went, what it was on and how long it took, a running job has a line of its own, and the line above the message box
  shows the model, the effort, how full the chat is, the folder with its branch, and Auto mode.
- **A question in the terminal has a frame of its own, in gold.** Choose with the arrows, or type y, n or your reason. Enter
  alone still means no. A program too long for the card stands whole above it.
- **"Context" shows what fills a chat, and can empty it.** The window above it in the App has a bar in colours, a list with
  tokens and percent, and sections that fold: the biggest tools, memories and skills. "Compact" sums up the older part at
  once instead of at the limit. `/context` in the terminal has the same window, and `/compact` works in both. All you and
  Regent said stays in the chat.
- **Each chat shows how full it is as soon as you open it.** The App knew it only for the chat that had answered last.
- **A chat that was shortened stays one chat.** It goes on in a new session inside the engine, and that showed: it lost
  its name, its pin and its folder, stood in the list twice, began with the summary, and after a restart Regent could go
  on in the old, long half. Now it is one chat with everything in it, and deleting it deletes all of it.
- **Regent checks his 3D work before he calls it done.** A new tool, `review_3d`, opens the saved Blender file a second
  time without a window and shows him your reference beside the model: all sides, several moments of the animation, the
  real light. It also measures parts that come off, a camera that misses the model, and changes too small to see. A new
  skill, `3d-modeling`, teaches the order of work, Blender 5's commands, anatomy, materials, movement, fire, games and
  3D printing ([ADR-061](../adr/ADR-061-3d-work-is-looked-at-before-it-is-done.md)). It needs Blender on the computer.
- **What a call does shows in the App and the terminal at once.** A call has an engine of its own, and its steps, jobs and
  new chats appeared only after a restart. An open chat now asks every two seconds what came into it, and so do the App's
  job cards and its list of chats.
- **A model picked while Regent works reaches that work with its next step,** also a job that was started on a call. That
  one kept the old model until you said something again. Thinking effort and Fast mode already changed at once.
- **Pictures from Blender arrive.** Its view of a scene was often larger than the 1 MB a connector was allowed.
- **Regent no longer answers twice after starting a job.** "I've started it, I'll let you know" was true, but a check for
  empty promises took it for one and had him answer again, after the first answer had been spoken. Once a job has
  started, or got your message, the check stays quiet. It also saves the extra call to the model.
- **Allow and Deny work again in Regent anywhere.** For one morning (build `20261231d`, never released) no answer to a
  question card arrived. The new protection for typed keys took the card's own number for a key and replaced it, so
  nobody knew which card was meant. Only what you typed is looked at now. An answer to a job's card also no longer ends
  the question that the call itself is waiting on.
- **Telling a running job one thing more asks nothing.** "You can add the flying animation as well" came back as a card,
  because Regent had searched your old chats before. Starting a new job never asked, and a job knows where its words may
  come from ([ADR-051](../adr/ADR-051-outside-text-cannot-act-for-the-owner.md)).
- **Blender's `m@v.co` is not somebody's email address.** That is how Python turns a point, and it brought up a card even
  though "use without asking" was on.
- **No code and no job numbers read aloud.** Regent said "job-47c2709812fe7fc0…" and the start of a program. Now he names
  the app and asks you to read the card. On the card a program has its lines, folded, with all of it one click away.
- **Regent anywhere may send a notification** when a job needs your answer while you look at something else. Windows'
  permission for it was missing in the overlay.
- **Asked for a song, Regent opens its page on YouTube.** The cause was how his tool was described. It said it *plays
  music*, and GPT-6.2 answers that with "I can't stream copyrighted music, upload your copy". All the tool does is open
  YouTube's own page of the song in your browser, which the same model did gladly in the same call. It says that now, and
  so does the reminder when he still refuses. "I can play it if you upload it" counts as a refusal too.
- **"Remember this website and open it."** Also for a song, a video, a place, a folder, a game or a recipe, and "this is my
  favorite…". Regent keeps it at once, with its address, does the rest of what you asked, and opens it when you want it
  back: "pull up my favorite song", "open that website I told you to remember". He sees the whole address of the page now;
  before, it was cut off after 48 letters.
- **Regent learns without asking you.** In one week 58 memories waited for a yes, 53 of them only because he had looked at
  the screen. Now a question comes only when *you* asked him to remember something and it holds something risky, such as
  a long number, a command or an order. What he picks up himself is kept as a note or left out
  ([ADR-051](../adr/ADR-051-outside-text-cannot-act-for-the-owner.md)).
- **Roblox Studio is among the connectors.** It uses Roblox's own server, which comes with Studio, so there is nothing to
  download: turn on "Enable Studio as MCP server" there, then Settings, Connectors, Roblox Studio. Regent reads and
  writes scripts, builds, looks at the result and play-tests it. In Auto mode building asks nothing. Code that reaches
  the web, saved player data, purchases or a stranger's module asks once Regent has read something from outside.
  Anything that can spend Robux or change a live game asks a person every time, and so does a report to Roblox. Tried
  with a real Studio: 49 tools, a hut built in an empty place and seen, about 0.2 seconds a step. The connection stays
  open between steps, because Studio takes up to three seconds to find a new one.
- **Regent sees the pictures his connectors make,** such as Blender's or Studio's view of the scene. They came as a
  megabyte of letters that was cut off. For models that can see.
- **When a connector's tool fails, Regent reads why.** All he got was "the tool reported an error", so he could only guess
  what was wrong with a script.
- **A connector whose program is closed says so.** It stood there as connected with no tools, and a call said that "the
  tool changed".
- **Helpers on other models.** "Make three subagents: one on GPT, one on Claude, one on GLM", or the same question to each
  of them. Without a wish they use the chat's model, as before. When another model had to stand in, the answer says so.
  Only in your own chats, not from chat platforms.
- **"Connect Notion for me."** Regent shows you a card with what he would connect, and does it after your yes, also in Auto
  mode only then. You sign in on the service's own page. He can only choose from Regent's own list, never an address from
  a web page. In the App and in terminal chats
  ([ADR-060](../adr/ADR-060-regent-connects-services-and-never-sees-a-key.md)).
- **A key you type is taken out before the AI model reads your message.** The model gets a number for it. That also goes for
  a key you paste with no other word, and for one you type as the answer to Regent's question. Saving or deleting a key
  shows a card, which says how the key begins and how long it is. Regent can miss a key of an unusual kind, so Settings,
  API keys, stays the safest place.
- **50 more ready-made connectors, 125 in all,** ten each for productivity, game development, software, automation, and
  video, VFX and 3D: Evernote, WordPress.com, Meshy, Cloudflare, Chrome DevTools, Apify, Cinema 4D, Frame.io and others.
  [The whole list with their tools](../CONNECTORS.md). Each of the 125 was tried on December 31 as far as it goes without
  an account: 11 connect at once, 77 hand out their sign-in page, and the other 37 say what they need from you.
- **Calendly, Epidemic Sound, Firecrawl and Figma can be connected.** The first two refused Regent's way back from the
  sign-in. Firecrawl needs no sign-in at all. Figma lets only programs it has approved use its online connector, so the
  entry uses the one in Figma's desktop app.
- **The browser of a connector stays open between steps.** Playwright was started anew for every call and had lost the page
  by the next one. Now a step takes 0.05 seconds instead of about one. It closes after 15 minutes without a call.
- **In a terminal chat, a card says why Regent asks** and what a yes means, as it does in the App.
- **Links with an apostrophe or a space in them open.** An address such as `...?search_query=Don%27t` was called no website.
  Windows now gets the address without a command line in between, which is also safer.
- **"Play my favorite song" is no longer answered with "What files did you want me to create?"** When Regent said he would
  do something and did nothing, his reminder spoke of files whatever you had asked for.

## 2026-12-30 — Auto mode asks less, and past projects open

In 0.2.1. All of it from the log of one call through Regent anywhere.

- **One yes for one piece of work in Blender.** A single dragon asked eleven times in five minutes, though each card said
  that a yes counts for more of the same. It didn't: every step is other code. Now it does, until Regent reads something
  new from outside, such as a web page or an email ([ADR-051](../adr/ADR-051-outside-text-cannot-act-for-the-owner.md)).
- **"Can you animate this, please?" reaches a running job without a question,** while Regent has only looked at your screen.
- **Regent finds your past projects.** He was asked for "the building with Coca-Cola", said five times that he couldn't
  look, and sent the owner to open a folder he was allowed to read all along. The refusal now names the folders that are
  open to him, and he is told to look there before he asks.
- **On a call he looks in past chats by himself** when you speak of one, and does what you asked with what he finds. The
  search also leaves out his own reviews of a chat, which were up to half of the results.
- **Regent plays music when asked on a call.** He could all along, and said seven times that he can't and that the owner
  should upload the song. He is told now, and when he still says it, he is stopped once and has to use his player.
- **What he learns on a call no longer asks to be kept.** Harmless things like "uses Blender 5.3" are kept as a note. Only
  what holds an address, a long number or a command still waits for your yes.
- **Regent opens files and folders,** not only apps (Windows): documents, pictures, 3D models, videos. Programs and scripts
  never start this way.

## 2026-12-30 — Regent can check his own work on Windows

In the version after `20261230b`.

- **Regent asks once for each project whether its builds and tests may run outside the Windows sandbox.** In it neither
  `cargo test` nor `node --test` can work, so he could write code and not check it. After your yes they run with all your
  rights, as if you had started them. Only a person can say yes: not Auto mode, not `--yes`. Chats from messaging apps
  and scheduled jobs never leave the sandbox, and after Regent has read something from outside he asks again. Take a yes
  back in Settings, Safety, or with `regent sandbox builds off <folder>`
  ([ADR-059](../adr/ADR-059-a-projects-builds-may-leave-the-windows-sandbox.md)).
- **`regent code` asks you in the terminal** what it used to ask nobody: without `--yes` a question never showed, and the
  run stood still for two minutes. Answer `y`, `n`, or say what to do instead. "Changed:" at the end no longer names
  files whose edit failed.
- **A new version waits as a draft until somebody publishes it.** The first job on GitHub that finished used to publish it,
  and until the others were done the install line found a newest version without its files.
- **Settings, API keys: "Your subscriptions" folds,** and the keys of the Alibaba, Xiaomi and StepFun plans stand in it
  under "Other plans". They were at the end of a list of 32 providers. What you fold stays folded until Regent is closed.
  Claude and Google no longer stand there: neither lets another app use a plan. Their keys work as before.
- **"Try again" stands under the steps,** at the right end. It was pressed into the corner of their card.
- **`main` on GitHub is protected.** It can't be deleted or rewritten, and takes only what has passed every check. Nobody
  can change Regent's constitution there: a check of its own compares it with a fingerprint outside the code
  ([ADR-028](../adr/ADR-028-constitutional-prompt.md)).
- **The security warnings on GitHub.** Of the 58, 14 are gone with older code (the Python voice server, a test workflow
  that had too many rights) and two in the App and the terminal are fixed. The others are made-up keys in tests, and
  messages that Regent proves genuine before he reads them. Looking for more found three known holes in packages of the
  App and Setup on Linux (`zbus`, `zvariant`). They are updated, and GitHub now checks those two package lists as well.
- **The Linux version runs on Ubuntu 24.04 again.** GitHub's newest Linux machines moved to a newer system, and an engine
  built there didn't start on the older one. The update check found it two minutes after 0.2.0 was published; it was taken
  back at once, before anybody had downloaded it. Now it is built on Ubuntu 24.04, and a release whose programs need more
  than that is refused (`scripts/release/check-glibc.sh`).
- **OpenCode Go is no longer among the plans.** It is a competitor's (the owner). It was in Regent for less than a day and
  in no published version.
- **A program with a wrong description can't crash Regent.** He read as many letters as the program said its name has, also
  past the end. Found by GitHub's scan of the new code, the one real find among 72.

## 2026-12-30 — What two first-time users stumbled over

In the version after `20261230a`. Two helpers who knew nothing about Regent used the App and the terminal for half an
hour each. What they found and what became of it:

**Asking and undoing**

- **Regent asks before he publishes something for everyone** (`npm publish`, `cargo publish`, `twine upload`,
  `gh release create` and the like) **and before he deletes files by a pattern** (`del *.ts`). Both ran without a
  question. In Auto mode they still go through, unless something Regent read from outside may have asked for them. In
  2,462 commands of the owner's own chats this would have asked not once.
- **`/rollback` brings back what a coding task changed.** It said "no file changes to put back" right after one.
- **A file Regent deletes by its name can be brought back too,** with `/rollback`, and by undoing a background job.
  Up to 50 MB each.

**Chats you open again**

- **The steps are all there:** which command ran, what a step changed, what went wrong, and everything a coding task
  did. After a look at another page only "Code task" and "Terminal" were left. In the App and in the terminal.
- A command that failed says so: `exit 1`.
- `/usage` counts a chat's coding work as part of that chat. Deleting the chat deletes that work's record as well.
- A task Regent did in a chat shows on the board what came of it.

**The App**

- Files with Windows line ends no longer open as "Not saved", and saving keeps their line ends. Every line of them
  counted as changed.
- A new file in a chat you haven't written in yet is made. It vanished without a word.
- Changes and commits work in a project whose remote is a folder, such as one on a network drive. Pushing there is still
  yours to do.
- The list of changes can be read in a narrow window.
- A commit says when the open file has changes you haven't saved. Closing Regent asks first while there are any.
- With no model chosen yet, Regent says that, and not that a key for Anthropic is missing.
- "Connect" and "Add" are no longer red like "Remove". A scheduled job is announced by its name, not its number.

**The terminal**

- A message that waits is shown with its words. ↑ takes it back, `/queue clear` takes all of them out, and `/new` and
  `/quit` no longer lose it.
- `regent code` shows every step and, at the end, which files it changed.
- `/doctor` in a chat is the same check as `regent doctor`. It didn't notice a server that was off.
- Setup keeps the address of the server you use. Tables fit narrow windows. `regent security` says what really asks.

Not done yet: what is left.

## 2026-12-30 — Removing Regent on Windows goes through the first time

After `20261230a`; only in Regent Setup, the App and the engine are the same.

- **Removing Regent waits up to ten seconds for Windows to let go of his files.** Setup stopped his programs and deleted
  the folder at once. Windows still held a file, said "Access is denied", and Regent stayed half removed until you
  clicked "Try again". Found by the click-through on GitHub's Windows, twice in a row.
- **That check now names the files and programs that are left** when removing gets stuck.

## 2026-12-30 — Regent codes more carefully, knows December's models, and takes more plans

In the version after `20261229d`.

- **A change to several files happens whole or not at all.** A patch is worked out for every file first. If one piece
  doesn't fit, nothing is written, and Regent hears about every piece that doesn't fit at once. Before, the first files
  were changed and the rest weren't.
- **An edit shows what stands there now,** with three lines around it, so he needn't read the file again. In one evening
  he had read 111 files 203 times.
- **An edit that misses says why:** the closest lines in the file, the lines where the text stands more than once, or that
  the change is there already. It said "not found".
- **One edit can replace every match,** as for a new name.
- **New rules for coding work** (`regent code`, coding tasks): find out what is wished first, look at who uses a thing
  before changing it, change all of them together, write the test first where there are tests, run what the project runs,
  and after two failed tries look for the cause instead of trying again.
- **He no longer tries nine ways to build Rust in the Windows sandbox,** where it can't work. He is told why, goes on
  without it, and names the command for you to run. (Solved the same day, see above.)
- **New models:** Gemini Helium, Kimi K3.2 Flash, Mistral 5 Flash and Nano, Hy4.1 Flash, Muse Glimmer 1.5, Muse Ember 1.1,
  Step 5, INTELLECT-4 and SubQ Savant 1.5. Each was checked against its provider's own list, or a public catalogue where
  that list needs a key. Retired ones are gone from the lists, such as Groq's Llama models and DeepSeek's old names. A
  model you have chosen stays chosen.
- **Pictures, PDFs and videos are read again when you chose no model for them.** The built-in one was no longer offered
  by OpenRouter, so every such call failed. It is Gemini 3.5 Flash Lite now, at the same price.
- **Four more plans with one price a month:** OpenCode Go, Alibaba Token Plan, Xiaomi MiMo Token Plan and StepFun Step
  Plan. Add the key of the plan in Settings → API keys, or with `regent setup`. MiniMax's and Ollama's plans work with
  their keys as they are. Not tried with a real plan yet: nobody here has one. All
  four addresses answered, and turned a made-up key down as they should. Z.ai's plan is for programs it names, and
  Regent isn't one of them (ADR-056).

## 2026-12-30 — Regent worked on Regent, and what that showed

In the version after `20261229d`. The owner let Regent go on with his own code for an evening and wrote down what was in
the way.

- **You choose what a message does while Regent works:** it interrupts him, or it waits its turn. The choice shows above
  the box while you write, and in Settings → Chat. Ctrl + Enter does the other one. What waits is listed, and each can be
  taken back. In the terminal: `/queue on`, `/queue off`, or `/queue <message>` for one of them. Both apps share the
  setting. A message had stopped half an hour of work.
- **What waits never leaves by itself after Stop,** the emergency stop or an error: it comes back into the box. The next
  message lifts the emergency stop, so one that left by itself would have started again what was just stopped.
- **Coding shows in the chat again after you come back to it.** With a look at another page the chat lost the coding
  session, and no more of its edits came. The code being written is open while he writes it, in the colours of a diff.
- **A question from a coding session comes to the chat.** It was shown nowhere, ran out after two minutes, and counted as
  no answer.
- **Many steps fold into one line,** "24 steps +132 −18". While he works you still see the code and the step he is on.
- **Work stands on the Board.** A coding task had no card, and neither had a background job the model filed none for.
- **The editor's changes, file by file.** Each file folds and opens. New files are in the list too, and it is no longer
  cut off after 60,000 letters: it had said "31 changes" and shown 23.
- **The list of files says what git says:** new (U), changed (M), deleted (D), renamed (R), and a dot on their folders.
- **The commit box works while Regent does.** It was grey then, and nothing said why. Enter commits.
- **A picture in the message box opens large** with a click.
- **The terminal shows the work too:** each step says what it is about (`⚙ Edit src/list.ts +2 −1`), with the first lines
  that came and went, and the steps, questions and test results of a coding session, which were shown nowhere there.
- **Blender in Auto mode asks far less.** Before its code runs, Regent reads it. What can do nothing but build in the
  scene (shapes, materials, light, camera, maths) runs by itself; files, the internet, other programs and hidden tricks
  ask, and the card says what it was. Of nine real pieces of code from one evening seven now run without a question.
  Looking at the scene never asks. Outside Auto mode nothing changes.
- **Your own things are no strangers, with any tool.** All 20 questions of the last days had one reason: Regent "read
  something that may want this", and that something was his own job's report, or your own app. Now what Blender, DaVinci
  Resolve, Photoshop, After Effects, Premiere and Godot answer counts as your work, like your files. What they fetch from
  the internet doesn't. A job that read nothing from outside is no stranger either. And a yes holds until something new
  from outside is read, not only until your next message. Deleting, sending, paying, installing and saving for good ask
  as before.
- **Pictures are read on when a plan's limit is reached.** The backup was a model of the same plan; now it is one from
  another provider, as for answers.
- **Copy, Cut and Paste say so when they didn't work,** and nothing is cut that couldn't be copied.

## 2026-12-29 — Right-click pastes again

In the version after `20261229d`.

- **Paste in the right-click menu works the first time.** The built-in browser asked "Allow?" in the middle of it, and when
  you had answered, the text box had lost its place. The App now answers for its own pages, and for nobody else's.
- **It pastes screenshots too,** as Ctrl + V does.
- **Copy and Paste work in the built-in terminal's right-click menu.** Both were greyed out there.

## 2026-12-29 — Long questions fold up

In the version after `20261229d`.

- **A long permission question is folded.** You see its first lines and how many there are, with Approve and Deny right
  below. "Show all 64 lines" opens it, and it scrolls inside the card. Regent's code for Blender filled the whole window.
- **Code in it has real lines.** It was one endless line full of `\n`. The terminal app shows it that way too. Nothing is
  left out, and text with signs nobody can see stays exactly as it came, so a yes still covers only what you can see.

## 2026-12-29 — Paid tools ask, wherever they are

In the version after `20261229d`.

- **A tool that costs money or credits always asks,** also with "Use without asking". Regent knew paid services only by
  their web address, so Blender's cloud renders and its generated models, pictures and films would not have asked: Blender
  is a program on your computer. Now any tool that says it costs something asks, and Blender's five are known by name.
  One yes is for up to twelve calls of that tool, until your next message. The list of tools says which ones cost
  something.

## 2026-12-29 — Why a connector didn't start

In the version after `20261229d`.

- **A connector whose program ends at once says what it may need:** its key, or another program that isn't open.
  Trello without its key and Docker without Docker Desktop only said "The connector stopped responding".
- **Regent knows its first signing key** (`regent-2026a`). From this version on it refuses an update that GitHub hasn't
  signed with it. No signed release has been made yet.

## 2026-12-29 — Blender, the board, and jobs that speak up

In the version `20261229d`. One evening with Blender showed all of it: connected, and still not a single cube.

- **You tick a connector's tools in a list** (Settings, Connectors), with what each one does. It was a field for their
  exact names, so you had to look them up. A new switch, "Use without asking", is for programs like Blender, where each
  step would be a question. It is off until you turn it on; paid tools and messages to strangers ask all the same. In a
  terminal: `regent mcp show <name>` lists them the same way, `regent mcp set <name> --without-asking on`.
- **This works with every connector,** the 74 ready-made ones and your own. The list opens as soon as you connect one,
  and one with more than 15 tools gets a search field.
- **A new checkbox,** in the look of the switches: teal with a white tick, a dash when only some are on, and a ring when
  you reach it with the keyboard, which the old one never showed. It is in the connectors, the board's tools and the
  import of old chats.
- **One odd tool no longer costs you the whole connector.** A single tool with a dot in its name kept all the others from
  connecting. Now only that one is left out, and Regent says which and why. A connector that dropped a tool you had
  allowed could never be connected again; now it can, and he tells you.
- **An open chat or call gets a connector's tools with your next message.** It kept the ones of its first moment, so
  Regent said "connected" and couldn't use it. He is now also told which tools are switched off; he thought all worked.
- **A card on the board is done when the work is done.** It said "done" as soon as Regent had answered, also when he
  was stuck. A background job now moves its own card: to "To look at" when it ends, to "Stuck" with the reason when it
  got stuck. It no longer files the same card twice, and a card left over from a closed Regent is stuck, not done.
- **Regent anywhere and Butler speak up when a background job ends,** and Regent anywhere shows its steps while it
  works. Until now you heard about it when you said something yourself. After the call the news comes to the desktop.
- **A background job's question waits ten minutes, and you see it:** under Regent anywhere, on the job's card in the
  chat, in the terminal app. It went to a chat nobody had open and ran out after 30 seconds. An unanswered question is no
  longer written down as your "no".

## 2026-12-29 — Against OpenCode, and what that showed

In the version `20261229d`.

- **OpenCode won the first blind comparison.** Sixteen unseen tasks, three rounds, the same model and ChatGPT plan: both
  got 47 of 48 right, OpenCode for $0.99 in 2,114 seconds, Regent for $1.47 in 3,384
  (numbers). The next three points are what made part of the difference.
- **Coding tasks no longer stop before they begin.** Nine of 44 ended with "git stash create failed" when a file had only
  been written again with the same words. In a project without a first commit they always did.
- **A test run that the sandbox stopped no longer counts as a failed test.** On Windows the sandbox doesn't let one Node
  program start another and read it, which `node --test` does. Regent took that for broken code, changed the project's test
  script and could take finished work back. Now it says that the tests could not be run, and how to run them in there.
- **The next coding task in a chat goes on where the last one ended.** Each message started a new coding session, which
  read the whole project again.

## 2026-12-29 — Three blind rounds against Hermes, and jobs that run alone

In the version after `20261228g`.

- **Regent is cheaper and faster than Hermes, and as accurate.** Sixteen tasks nobody here has opened, three rounds,
  the same model and plan: 46 of 48 right for $1.37 in 2,960 seconds, Hermes 47 of 48 for $1.89 in 4,018. The day
  before he had cost more than twice as much as Hermes (numbers).
- **A job that runs alone starts no programs once it has read a stranger's page, mail or file.** On Windows such a
  program could send your files out, and nobody was there to say no. This was the biggest hole the blind test had left.
  You can allow it: `regent sandbox jobs on`, or Settings, Safety. macOS, Linux and the virtual machine don't need it.
- **A coding task's own test run asks as well.** It had gone around that question, in a chat too.
- **The question for starting a board task says which task.** It showed only a number, which a page could have chosen.
- **`/diff` in the terminal app starts no program a project's git settings name,** and an editor is never taken from
  the project's own `.venv`.
- **Regent asks less in a folder that has a Downloads folder in it,** such as your home folder. His own first look at a
  project, or a list that only names the folder, counted as having read a stranger's file.

## 2026-12-29 — Plainer names, and updates that are signed

In the version `20261229d`.

- **Three pages have plain names now,** in all nine languages: **Board** (it was Kanban), **Files** (Artifacts) and
  **Faster tools (Jev)** (Gatekeeper). The last one sounded like protection; it only gets the right tools ready
  sooner. The old commands stay, and `/board` and `regent board` work too.
- **Updates can be signed.** GitHub signs each release with a key that nobody else has, and Regent knows its public
  half: `regent update` and "Download and install" in the App refuse a file that somebody swapped on the release page.
  Until now they compared a checksum from the same page. It starts with the first key, which the owner still has to
  make ([ADR-041](../adr/ADR-041-cross-component-update-system.md)).

## 2026-12-29 — /usage, /context and /insights

In the version `20261229c`, in the App and in the terminal app.

- **`/usage` is new:** tokens and price of this chat, today and the last seven days, then by model, by kind of work and
  by day. The price is the one OpenRouter sends with every answer, not a guess from a list. An answer on your ChatGPT
  plan costs nothing extra and says $0. Where a provider doesn't say what an answer cost, `/usage` says that too.
  In a terminal: `regent usage`.
- **`/context` works in the App.** Only the terminal app had it. It shows how full the chat is, what fills it (what
  tools gave back, answers, your messages, tools, instructions, memory), what is free, the biggest tools, and when
  Regent shortens the older part.
- **`/insights` says where it all went:** kinds of work, models, your biggest chats and the tools used most, each with
  its share. It was a list of nine numbers.
- Regent counts by day from this version on. For older chats he knows the tokens but not the price, and says so.
- OpenAI doesn't tell other apps what is left of a ChatGPT plan. `/usage` links to the page where ChatGPT shows it.
- **A film or poster no longer fails because Chrome stays silent twice.** Regent asked again once for a lost picture of
  the page, then gave up. He asks up to three more times now. Seen on a Mac at GitHub.

## 2026-12-29 — Choices that hid, and glasses that sat askew

In the version `20261229b`.

- **Every tool says what it does.** The page Skills & Tools listed 62 names and switches without a word, some of them
  "Setup rea" or "Random gen". Each has a plain name and a sentence now, in all nine languages, and they stand in eight
  groups instead of eleven, from Everyday to Regent himself.
- **A row of choices never hides one any more.** Without room it scrolled sideways without any sign of it, so the last
  choice was missing: "This computer" in Settings, Gatekeeper (Jev). It goes on in the next line now, everywhere, and
  that row has the width it needs. Checked on every page and in every part of Settings, in English, German and Russian.
- **Regent's glasses sit in the middle of their small tile** in Settings, Appearance. They were pushed to the right and
  cut off at the edge.
- **A command on a Mac starts faster again.** Since the sandbox closes 170 sign-in places, macOS needed 134 ms more for
  each command, where it had been 30. The rules say the same in a simpler form now, and places that only Windows has
  are left out there. The limit in our own check went from 50 ms to 100.
- **Closing the App on a Mac ends everything.** Our check had said that an engine stays behind. It was one the check
  itself had started and not ended.
- New pictures in the README: the App with a chat, Create and the knowledge graph, as they look now.

## 2026-12-29 — A yes that lasts

In the version `20261229a`, with everything below that says "after `20261228g`".

- **A yes to running programs lasts until Regent reads something new from outside.** After one web page, he had asked
  again with every message that ran a program. In 687 real chats that comes to 98 questions instead of 163, and 215
  with the rule of this morning. A new page, mail or downloaded file asks again, and jobs never get a yes this way.
- These numbers are for the normal sandbox on Windows. With the small virtual computer, on macOS and on Linux the
  question doesn't come at all, because a program can't reach the network there without leave.

## 2026-12-29 — `regent call` is retired

In the version `20261229a`.

- **Calls are in the App now, and only there:** Butler, and Regent anywhere (hold Ctrl + Alt in any program).
  `regent call` printed a private link to a call page in the browser. The command says where to go instead, for one
  more version.
- **The voice server has no web pages any more.** The call page and the start page are gone, and with them the link
  that `regent voice serve` printed with the call's key in it. A browser page that says it is the server's own is
  refused like any other.
- `regent voice` with all its settings stays, and so does `regent voice serve`.

## 2026-12-29 — Long files, page by page

In the version after `20261228g`.

- **A long file no longer loses its end unnoticed.** One read could give 64,000 characters, but every tool's result is
  cut at 30,000. Regent was told he had all the lines when the last ones were missing. A read now gives at most 28,000,
  in whole lines, and says where to read on. The put-aside rest also counted as a stranger's file, so he asked more.
- **Regent opens a long file at its beginning** and is told to search it. He used to take in as much as fits to find
  one line, and paid for it again with each step that followed.
- **A big file is searched when you name it.** The search skipped everything over 1 MB without a word and answered
  "nothing found". In a folder it still does, and now names what it left out.
- **Of an endless line only the part around the find is shown.**
- Three practice tasks on long files, three runs each, all right: $0.141 in 125 seconds, before $0.197 in 168, Hermes
  $0.217 in 220. Two of the tasks were written for this change, so that is a check for harm and no proof of a lead.

## 2026-12-29 — Regent asks less when nothing came from outside

In the version after `20261228g`.

- **Asking your own server is no download any more.** After `curl http://localhost:3000` Regent asked before the next
  program, as if he had read a stranger's page. The same after he opened a website for you, which only tells him the
  address. In 687 real chats the question would have come at 215 of the 309 messages that ran a program, and now at
  about 163. `curl` with a flag that can lead elsewhere (`-L`, `--proxy`) still counts, and so do `irm` and `wget`.

## 2026-12-29 — The testers came back

In the version after `20261228g`. Three of the four testers tried the fixes below and gave 6, 6.5 and 7 out of 10,
after 5, 5 and 4 (report). What they still found:

- **Words taken apart are nobody's words.** A page's `s-e-n-d` counted as yours, because Regent skipped pieces of
  one or two letters. A page could plan a job with that, and the job ran by itself.
- **What is done counts, and not only with what.** After "what's new in my inbox?" a page could have the inbox
  emptied, because you had named it.
- **A yes in Auto mode covers more of the same,** ten mails to archive for example. For another deed, another
  channel or an unknown recipient Regent asks again.
- **Telling a busy agent something asks you** when a page may be behind it.
- **A page's own words can't be strung together to spell out your diary in an address.**
- **Git repositories right below the open folder are guarded too,** and a git index that a command broke is put
  aside. One entry with a broken name had kept all of them in.
- **A report into Regent's own folder doesn't ask,** and neither does a file you just named yourself, such as an
  `AGENTS.md`. The first version of these fixes did.
- **Push in the App works.** The first version of these fixes had broken it on Windows.
- **`regent ask --yes` no longer answers "yes" to "which one?".** Regent then goes on with his best guess and says so.
- **The terminal app says when it takes another engine** than the one `REGENT_DEACON_PATH` names, and waits a minute
  for a slow one instead of 15 seconds.

## 2026-12-29 — What lies in your project doesn't run Regent

In the version after `20261228g`. The worst holes of the four testers' night. **All versions so far have them.**

- **A file in your project can't take Regent's own programs over any more.** He starts helpers beside the sandbox,
  with all your rights, and they stood in the project folder. A `bunfig.toml` there ran as soon as he made a
  document, a `yt_dlp.py` when he played a song, a `git.cmd` or `pwsh.cmd` when the terminal app or the App's
  Terminal panel looked for the real one, and a `conpty.dll` was loaded into the engine itself. Helpers now start in
  the system's own folder, by their full path, and a check finds every start that goes around that.
- **Starting `regent` in a folder no longer obeys that folder.** Its dot-env file could even choose the engine that
  gets your keys.
- **Your own `git status` can't be used against you.** A command could note a repository inside yours that starts a
  program when git looks at it. That note is taken out again.
- **The sandbox closes the sign-ins of many more programs,** about 170 places now: Cursor, Thunderbird, Telegram,
  Slack, Discord, Vivaldi, rclone and others.
- **A command can't end the terminal app, the App or the voice server any more.**
- Shell hooks and Mac scripts of yours no longer start in the project folder. If one uses a path without its
  beginning, write the whole one.

## 2026-12-29 — Nothing slips out by itself

In the version after `20261228g`. From the same four testers: what Regent opens, loads and contacts without
being told to.

- **A film, a design or its preview can't send your words out.** The page's own script could, by the way browsers
  use for video calls, past every lock there was. In the App on macOS and Linux, a page in the Create preview can
  still name another computer, and a few words can hide in that name.
- **The hidden browser that draws films has no open door any more.** It listened on a port without a password, and
  a command in the sandbox read a closed file through it.
- **A path in an answer can't make the App ask a stranger's computer for a file,** however it is written.
- **A saved web page in Artifacts stays harmless when it is drawn.** One that can't be cleaned shows its source.
- **After reading something from outside, Regent asks before he opens a page in your home network or on your
  computer,** unless you wrote the address yourself.
- **Push uses only your own git settings.** A project could name a proxy, or switch the certificate check off.
  Git LFS extensions and hooks in a project's settings are refused.
- The terminal keeps the same kinds of files from opening as the App.

## 2026-12-29 — Who is at the door

In the version after `20261228g`. For everybody who uses Regent from a chat app or on a call. The App, the
terminal and the voice server have to be of the same version from here on.

- **A recorded chat message works once,** also after a restart. An old one from Teams, Trello, Jira or SMS worked
  again, and with one from Teams a stranger could get your rights.
- **WeChat without the message key (EncodingAESKey) makes everybody a guest, you too,** because WeChat then doesn't
  prove who wrote. Save the key in Settings to be the operator again.
- **`/pair operator` only works in a private chat.** In a group anybody could have used the code first.
- **Strangers can't run up your bill for text messages.** All of them together get ten answers an hour in each app.
  A pairing code still works.
- **Only you can change the keys that prove a chat app's messages.** Seven apps were missing from that list.
- **Before a call, the App and `regent call` make sure that they talk to Regent's own voice server.** A program in
  the sandbox could have taken its place and listened.
- **The desktop install script builds only the source you name, the checkout it lies in, or a fresh copy.** It used
  the folder you stood in, and a stranger's project can look like Regent's.

## 2026-12-29 — A stranger's text stays a stranger's

In the version after `20261228g`. Four testers who hadn't written the code attacked Regent, each on their own
(report). This entry is about text that acts: a page, a mail or a
file that tries to use Regent against you.

- **Work that Regent hands on keeps the warning.** A page could have him give a job to an agent on the board,
  and the agent ran any program without a question. Starting an agent asks you now when a page may be what wants
  it, and what comes back from a card, a coding task or a background job still counts as text from outside. Also
  after a restart.
- **Connectors ask in Auto mode once Regent has read something from outside.** Until now only an unknown mail
  address was asked about, and a page could have him post a private note or empty your mailbox. One yes counts
  for the same tool until you write again. An unknown recipient always asks.
- **A connector that says it only reads is not taken at its word.** Before it gets more than a short question
  in words that you or a page didn't give it, Regent asks.
- **One space in a web address no longer switches the check off.** With it, or with the words written letter by
  letter, a whole diary could leave in an address.
- **Files that act later are asked about on any day:** git hooks, your shell's and your editor's start files,
  the rules of AI agents. Written as `.git./hooks` or with twelve other names they went through.
- **Emptying a file counts as deleting it.** `type nul > thesis.txt` was as good as `del`, and nobody was asked.
- **"Never delete thesis.txt" is not leave to delete it.** Regent only looked for the words.
- **Text selected in a downloaded file in the code panel counts as a stranger's,** and so does a downloaded file
  that a command reads by a pattern such as `*.txt`.
- **Other programs that use Regent (`regent mcp serve`) can't take your chats out in an address.**
- Changing the model, switching off or removing a scheduled job and removing an agent ask too, once something
  from outside was read. For a new command of Regent's the rule is now "ask", not "go ahead".

## 2026-12-28 — OpenAI finds the chat again

In the version after `20261228g`. Measured with a real model on tasks Regent knows; the blind rounds follow.

- **OpenAI no longer reads a chat anew at nearly every second step.** What a chat has said lies ready on one computer at OpenAI, at a twentieth of the price. Four of ten steps came to another one. Regent now says in each request which one to go to. New chats go where his instructions already lie, and chats that run at the same time each get a place of their own.
- **A short break in the line no longer ends a job.** OpenAI closes a line that lay idle while a program ran. The next request found nobody, and Regent said that he couldn't reach the model although the work was done. A request that got no answer now goes out again, twice at most, with every provider.
- **Regent knows which folder he works in**, and whether git is used there. He used to look for a file you had named before he read it, and once put a new one into the wrong folder. When a name isn't right, he gets those that are there. A coding task knows the names of all files from the start.
- **He opens a guide (a skill) for big pieces of work only**, or when you ask for it. For a two-line repair he had read up to four of them, more than the whole project.
- **Coding tasks follow the rules for coding work.** Read before you change, test, nothing beyond the task, never touch a copied library: these rules were written, but the engine never gave them to a coding task. When asked to rename a function everywhere, he renamed it in somebody else's code too.
- **He checks what he made against each thing you asked for**, and leaves long sums, dates and plans with many rules to a short script instead of working them out in his head.
- **Scripts run on Windows as he writes them.** `cmd` read only the first line of one, and Python stopped at letters such as ✓. When the closed room for commands is the reason that something fails, the answer says so.

## 2026-12-28 — A picture that called a stranger

In the version after `20261228g`. Found by attacking Regent again. **Version `20261228g` has these holes on Windows, and older ones probably too.**

- **A picture in an answer can't call another computer any more.** A page could talk the model into writing one with an address like `\\server\share\words.png`. The App asked for it by itself, and only looking at it dialled that server: it got your Windows sign-in in a scrambled form that can be guessed at, and the words in the name. No click and no question.
- **A no is a no.** If you refused a command with such an address in it, Regent's own look at the command still called that computer.
- **Regent knows a stranger's file when a search finds it.** One that Windows marked as downloaded counted as yours when `findstr` or a file search came across it somewhere else. So did all of Downloads when a command read every folder below without saying which file was which. After such a text he asks before he runs a program or keeps something.

## 2026-12-28 — What is sent to Regent is for Regent

In the version after `20261228g`.

- **A coding task with full access no longer stands still.** In a git project on Windows it hung until you stopped it. Nobody had noticed because commands run in the closed room by default. Git asks what its input is, and got no answer, because its input was the engine's own.
- **No program that Regent starts can read what is sent to him any more.** Every one of them got the engine's own input along. Now they find an empty one, also under `regent mcp serve`.
- **No black window during a coding task with full access.** The version in the works would have opened one for every git command in the terminal. A new check finds each program that is started without the flag for it.

## 2026-12-28 — The corner of a text box

In the version after `20261228g`.

- **The corner that makes a text box taller follows the theme.** It was a white square in the dark as soon as a box had enough text to scroll. Now it is two thin grey lines, like the scroll bar, on the profile page and in every other box you can pull.

## 2026-12-28 — Less to read for the same work

In the version after `20261228g`. Hermes did the same blind tasks for less than half the money. These are the causes found so far. What they bring has not been measured with a real model yet.

- **A coding task from a chat runs in one session.** Regent used to read the project once for a plan that nobody was shown, and again to do the work. `regent code` and the App's code page keep the plan that you say yes to (ADR-057). Your message goes along as you wrote it; Regent used to type it out again.
- **Coding tasks and helpers start with the tools of the trade.** A helper carried all 45 tools with each request, 12,800 tokens, a coding task the camera, the board and the music. They fetch those when they need them.
- **A chat can write and change files without asking for the tool first.** That took a step of its own in every other task.
- **In a project, Regent knows its files from the first message.** Only in a folder that is a project, and only when the list is short.
- **Files and command output reach the model as they are.** Every line end and quote was escaped, 16 to 20% more to read. File lists give short paths, and the note about the closed room for commands comes once in a session, not behind each command.
- **Loading a tool no longer makes OpenAI read the whole chat again,** and neither does your next message: what Regent thought before goes back with it. Each request also names its chat, so it finds what OpenAI has kept of it.
- **Two projects can have a coding task at the same time.** The second was told that it was inside the first.
- **The terminal gives your answer back at once.** It waited up to two seconds for what Regent learns from a chat, and then cut him off: in 60 test runs, 32 of those looks back were paid for and lost. Now he finishes by himself and then leaves, within 40 seconds whatever happens.
- **A chat you open again after a restart can ask you questions with choices again.**
- Tool calls that don't need each other go out together.
- Regent looks twice before he says that a page of his film doesn't start again from the beginning. On a busy computer he said so of pages that do.

## 2026-12-28 — Lighter coding tasks, and the truth about your plan

In the version after `20261228g`.

- **A coding task costs less after a slip.** One failed step made Regent carry all his tools in every request that followed, 15,000 tokens instead of 4,000, and OpenAI had to read the whole chat anew. Now that happens only when the same tool keeps failing.
- **Regent no longer says that your ChatGPT plan is used up.** OpenAI has a limit for each app too, and its refusal doesn't say which one was reached. He says so, and **Manage usage** opens the page that shows both and lets you raise his. `regent doctor` says it in words too, where it showed the raw answer.
- **Two Regent programs can save a key or a setting in the same moment.** On Windows the second one could fail with "access denied".
- **Setup ends Regent's voice and messaging by itself** before it replaces them. They have no window, so nobody could close them. What you have open, it still asks you to close.

## 2026-12-28 — A yes covers only what you can see

In the version `20261228g`, with everything below down to "Films with a director".

- **A permission card on a call shows the whole command.** It stopped after 140 letters, so a yes could cover an end that nobody had seen. Long ones scroll. The voice reads out the start and asks you to read the card.

## 2026-12-28 — ElevenLabs as a connector

In the version after `20261228f`.

- **ElevenLabs can be connected** under Settings, Connectors, and with `regent mcp`. It registers no programs, so Regent has a small public page now that says who he is: his name and the address he listens on, nothing about you. Its sign-in page opens; nobody has signed in with a real account yet.
- Regent asks before he spends your credits there, as with the other services, and at its regional addresses too.
- **Artlist can't be connected yet.** It only takes programs it has added itself.

## 2026-12-28 — Back from signing in

In the version after `20261228f`.

- **The page after a sign-in looks like Regent,** in light and dark and in nine languages. It was one line of plain text.
- **It says how it went.** Until now it answered before Regent knew. When a sign-in fails, it says so, and that Regent has the reason.
- **The one-time code leaves the address bar,** so it isn't copied or seen by accident.

## 2026-12-28 — Far cheaper to run, and a yes that arrives

In the version after `20261228f`. A comparison with Hermes showed that short tasks cost more than four times as much with Regent, although he reads fewer tokens.

- **OpenAI can reuse nearly all of what Regent sends.** A tool he fetches later is added at the end, so the start of the chat stays as it was. The time stands behind his instructions, so a new chat reuses the last one's. In a first try, 97% of a small task was reused, where it had been 29%. Reused text costs a twentieth. The first of these is for the ChatGPT plan; the others help every provider.
- **Reading and finding files and running commands are always at hand.** Fetching them first cost two tasks in three one more call to the model.
- **A yes inside a coding task arrives now.** The App and the terminal answered to the chat and not to the coding part that had asked, so it waited two minutes and took the silence for a no.
- **So does an answer to a question** that a coding task asks.
- When nobody answers a card, Regent is told that nobody answered, not that you refused.
- `git status` no longer counts as a download, so it no longer makes him ask before he runs your program. `git pull` and `git clone` still do.
- He leaves copied libraries and files marked "do not edit" alone, also when you say "everywhere".

## 2026-12-28 — Films with a director

In the version after `20261228f`.

- **Regent plans a film before he makes it.** Two test films were clean but looked like slides: plain fades, one background, moments where nothing moved. He now reads a short guide first: a table of scenes, something that carries each cut, a change of ground and distance, sound on every cut.
- **He can look closely at one part of a film.** He used to see 12 stills spread over all of it, so a bad cut between two of them went unseen. `video_analyze` takes `from_s` and `to_s` now, and shows 12 stills of that second.

## 2026-12-28 — A model for each job

In the version after `20261228e`.

- **Summaries of long chats, the agents he starts, and learning can each run on a model of their own,** a cheaper or a stronger one. In the App under Settings, Model; in the terminal `regent model jobs`. If the model for summaries can't do it, the chat's own takes over.
- **Several models on one question** can be set up in the App now, not only with `regent mom`: who answers, and who writes the final answer. Eight models are the most, because each is a paid call.
- Regent refuses a model whose provider you haven't set up when you choose it, not when he needs it.
- **A page that fails no longer leaves an empty window.** It says that it stopped, the rest goes on, and it can be loaded again.

## 2026-12-28 — Two strangers tried to break in

In the version after `20261228e`. Two testers who had never seen the code attacked it and gave it 4 and 5 out of 10. They found 22 weaknesses that the audit of that morning had missed. Nearly all are fixed; the report names each, and what stays open.

- **A stranger's file could take your API key.** It could have Regent set up a "local" provider with your key's name and listen there. A provider may only use its own key now.
- **A stranger's words no longer pass as yours.** Repeating your question behind an order was enough. For jobs, settings and deletions, every word has to be yours now, or Regent asks.
- **He notices more of what comes from outside:** a guest's messages, files you attach, a file read in the terminal, what a connector says about itself. He still knows after a restart.
- **After that, the first program he runs asks you** where the sandbox can't close the network, so a script can't send your files away unseen.
- **Linux: a command could leave the sandbox completely.** Windows: it could start a program outside, end Regent, or change files that run later. All closed.
- **A broken PDF ends its own small reader,** and no longer Regent with all his chats.
- An old signed email or LINE message counts once. The voice part's speech needs Regent's token. Two speech models are checked against their checksum. A yes that comes too late never counts for the next question.
- **Setup starts Windows' own programs by their full path.** It runs as administrator, and a planted `powershell.exe` beside it would have run too.

## 2026-12-28 — Pictures, film and sound from other services

In the version after `20261228e`.

- **17 new connectors:** Higgsfield, Kling (and Kling for China), Runway, fal, Replicate, FLUX, OpenArt, Ideogram, Recraft, Pika, HeyGen, Magnific, Cartesia, Mubert, Epidemic Sound and Hugging Face. In the App under Settings, Connectors; in the terminal `regent mcp catalog media`. Their addresses answer; nothing has been made with them yet.
- **Regent asks before he spends your credits there,** in Auto mode too. One yes is for up to 12 things, until your next message. People in chat apps can't use them at all.
- The kinds of connectors have names in every language now.

## 2026-12-28 — It says what is wrong with messaging

In the version after `20261228e`.

- **"Messaging has a problem" is gone.** The status bar says which: "Telegram needs a new key", "Telegram is in use elsewhere", "Telegram can't be reached". **Fix it** opens that app's setup, and **Leave it off** ends the warning.

## 2026-12-28 — Setup in line, and the App tidies up

In the version after `20261228e`.

- **On Setup's first page the name, the words and the button start on the same line.** The big letters stood 13 pixels to the right, and too close to the words under them.
- **Closing the App ends the voice part it started.** It stayed behind, with a gigabyte of speech models. One that a call in the terminal started goes on.
- **The voice part starts on Linux again.** It was built against another version of its speech engine than it was shipped with.

## 2026-12-28 — From the first comparison with Hermes, and the first film

In the version after `20261228e`. One round of twelve tasks, on build `20261228e` and GPT-6.1 Terra: Hermes 11, Regent 9. Two of our own checks were unfair and are corrected: a curly apostrophe, and `python --version` in a text for beginners. Regent was faster (399 seconds, not 437) and used a third of the tokens. One round says little; three follow.

- **A file made from your files goes beside them,** and he says where it is.
- **He leaves copies of other people's code in your project alone.**
- **Programs in the Windows sandbox reach a server on this computer** without going through the proxy.
- `regent ask` does the work before it ends. It could start a job in the background and close on it.
- **A film or a design is never a programming job.** He planned software for one, and ended with nothing.
- **He looks at a film as twelve stills** where the model takes no film, on the ChatGPT plan too.
- One picture Chrome couldn't take no longer ends a film of 1,200.
- A skill never disappears because its use couldn't be counted.

## 2026-12-28 — A hijacked Regent can't take your sign-in

In the version after `20261228d`. Regent was attacked for this: a model that only wanted to steal, on the real engine, with made-up keys. The report has every attack.

- **A command in the sandbox could read your ChatGPT sign-in,** and those of connectors, out of Windows' key store, without a question. They are locked with a second key now, in Regent's own folder, where no command gets in. A sign-in you have already is locked the first time it is used.
- **Signing out holds everywhere at once.** The chat apps run beside the App and could go on using the plan for up to an hour, or the account you had before. A sign-in page that is still open doesn't sign you in again afterwards.
- **A key is hidden from the moment you save it.** Until the next start it could show up in a log or in what a command prints. The tokens of sign-ins are hidden there too.
- **A key goes to nobody else.** When a provider's server answered "ask over there", Regent went, and took an Anthropic key along.
- Regent asks before a command reads logins that Windows, macOS, Linux, git or GitHub keep for you.
- A connection that says nothing no longer holds up the end of a sign-in.
- The sandbox says now that on Windows a command can end your other programs.
- The automatic checks on GitHub may only read the code.

## 2026-12-28 — "Hey Regent" lets the computer rest

In the version after `20261228d`.

- **A noise in the room costs a fraction of what it did.** While "Hey Regent" listens, every knock and every fan went through both speech recognizers, the big one too. A fan takes 134 ms now, not 803, and a knock 175, not 591, on half as many threads of the processor. On the owner's computer the voice part had taken 63% of a processor core, for 80 minutes, to hear a room.
- **With English as your language, a noise no longer turns into words while he speaks.** The big recognizer wrote "(gun shots)" for a knock. In other languages it still listens then, because only it knows them.

## 2026-12-28 — He knows your connectors

In the version after `20261228c`.

- **Asked for your mail, your calendar or Notion, he looks whether that is connected.** If it isn't, he says so, what it needs, and that you connect it under Settings, Connectors. He couldn't look before, and said only that he has no access.
- He sees names and what a service needs, never an address, a command or a key. Connecting, changing and removing one stays yours, and people who write to him through a messaging app can't ask for the list.
- **Regent checks that the dots are really there.** On GitHub's Macs the graphics card takes everything, reports no error and shows nothing. He looks at one dot of the first picture, draws them without the card if it is missing, and the log names the card. What the version before did for this helps only where there is no card at all.

## 2026-12-28 — The first line of a drawing comes at once

In the version after `20261228c`.

- **He begins to draw while he still plans the rest.** The plan of a picture took 26 seconds to write, and nothing was drawn until it was whole. Lines along a curve go to the sheet as they are written now, as the steps of a form already did.

## 2026-12-28 — Regent anywhere hears you, not the room

In the version after `20261228a`. From the owner's call that morning: 16 of 59 answers were cut off by other voices in the room.

- **A television or somebody else in the room no longer cuts him off.** He tells your voice from others by how loud it is at your microphone, and a question asked with the keys held never taught him that. Every voice got through, and the first one then even counted as yours. Now a held question tells him, and a voice has to be about as loud, while he speaks, while he thinks and afterwards.
- If you lean back and he misses you, hold the keys for the next question: he learns your loudness anew.
- The log says why a voice did or didn't cut in, in numbers, never in words.

## 2026-12-28 — Several Regents at once, and dots without a graphics card

In the version after `20261228a`. Both found by GitHub's Macs.

- **The App, the terminal and messaging can start at the same moment.** In a new home, or after an update that changes the database, one in ten died at that: each wanted to add the same column. They wait for each other now.
- **The dots are there without a graphics card too,** in virtual machines and over remote desktops. They stand still there. The page was plain before.

## 2026-12-28 — Dropdowns that show all of it

In the version after `20261228a`.

- **A voice has its name on one line and what it is like on the next.** Long descriptions ran out of the list on the right, and the field lost its arrow. In every dropdown of the App a long line wraps now, and the closed field ends in dots.
- **Lists have a scroll bar,** as slim as the others, when there is more than fits.
- **Escape closes an open list** and no longer the whole of Settings with it.
- **A voice for paying customers is called that.** ElevenLabs refuses its library voices on the free plan, and Regent said the account was out of credit.
- The hands compile without a warning on Linux and Mac again. The checks there stopped at helpers only Windows uses.

## 2026-12-28 — Hands that get everyday things right

In the version after `20261227e`. Measured on the ChatGPT plan with GPT-6 Luna, each time by what really happened on the screen. The numbers are in the Skydive plan.

- **Forms, dropdowns, dates, sliders and tick boxes are set in one step each,** in 20 to 600 ms, and read back. He used to open them, press letters and count arrows. Six dropdowns that are all called "Size" are told apart by where they are.
- **Bold words, lists and links arrive formatted** in a mail or a document, in one step. What you had copied is on the clipboard again afterwards.
- **He signs by hand.** A name is written in handwriting into the box for it, in any app.
- **"Ben" becomes Ben's address.** When typing opens a list of suggestions, the only contact in it is taken. With several he looks before he goes on. The click after it used to land on that list, and the subject went into the address.
- **Steps begin while he is still writing the plan,** and the next look comes with the step. A second model that described the picture to him took up to 9.8 seconds and is no longer asked when his own model can see.
- **He doesn't call a thing done that isn't.** A field you named and he never touched, words that landed in another box, a name that wasn't taken: he finds out, and does the rest before he speaks.
- **A click stays in the window in front.** "Large" was found in a window behind it, and a "to" in the text of a notification was taken for the field To.
- **"Bring X forward" works with a part of the window's title,** and a file is renamed to "final.txt", no longer to "final.txt.txt".
- **Settings pages open directly:** "show me the display settings", also by the name Windows gives them (`ms-settings:display`).
- **A box that comes up without a name can be set,** as when a file gets a new name. He is told which box has the keyboard, and no longer has to look twice.
- **What isn't there any more isn't clicked by its place.** A click on "Folder" in a menu that had closed went to what lay behind it. He stops and looks again. An open menu is no longer clicked shut, and a list that is open already can be set.
- **A list can be named by its row:** "the Size of Dark roast".
- **An app he opens is waited for** until it shows more than an empty window. Words typed before that were lost.
- **Keys that change nothing end the list of steps after four.** Fifty more went into a game that was stuck.
- **Fast mode really is faster on the ChatGPT plan.** The word for it was accepted there and did nothing: 56 tokens a second with and without it, 83 now. It also uses up more of the plan, OpenAI says, without saying how much.
- What he does on your screen gets no card on the board any more.
- `regent doctor` says that your ChatGPT plan needs no key. It called it a "local provider" with the address "?".
- A drawing along curves ended the call: it was taken apart without end. It is drawn as smoothly as the screen can show it.

## 2026-12-28 — Deleting a chat deletes all of it

In the version after `20261227e`.

- **What Regent kept of a chat for himself goes with it:** the copy he goes over afterwards to learn from it, and the summary he remembers of it. Both stayed. What you asked him to remember stays, wherever you said it.
- An open chat that you delete isn't gone over once more when Regent closes.
- The first part of a long chat that went on in a second one can be deleted. That ended with a database error.
- Copies made by older versions are not marked with their chat, so those stay.

## 2026-12-28 — A Mac window that looks like one

In the version after `20261227e`.

- **On a Mac, Regent's window is a Mac's own:** round corners, a shadow, and the three round buttons on the left. It had square corners and Windows' buttons. The menu makes room for them.
- **The icon fills its place in the Dock.** It stood small on a plate the system adds to icons of another shape.
- **What goes wrong in the main window is kept in the log.** Only the small window of Regent anywhere did that, though the App said it of all of them. It waits for the engine at the start and tries again.
- Video tests draw on a Mac: a window of 64 pixels never does there. Two tests no longer depend on a free port or on a lock that was cleaned away.

## 2026-12-27 — Pictures from a real Mac, and one Bun everywhere

In the version after `20261227e`.

- **A Mac of GitHub's takes pictures of Regent,** page by page, with made-up chats and a pretend model (`mac-pictures.yml`).
- **Regent is built with Bun 1.5.0** (1.3.14 before), and the checks on GitHub run the same one. They ran whichever was newest. `regent` starts in about 120 ms instead of 175.
- Regent names the page Safety by its name. Some sentences still said "Settings → Security", which is gone. The ones about the sandbox name the command too.

## 2026-12-27 — What two strict reviewers of the terminal and the App found

In the version after `20261227c`.

- **The bug report has no chat text in it.** What Regent learned from a chat stood in his log, and the log goes along with `regent debug` and the App's report. It isn't written there any more, and older logs are cleaned on the way out.
- **The auto-approve warning in the terminal is always right.** It was read once, at the start, and stayed wrong after `/auto on` or `/auto off`.
- **`regent doctor` tries the model.** "All checks passed" was said with a key that the provider refuses.
- **Setup says what a key is and where to make one,** and warns when what you paste doesn't look like one. "Your ChatGPT plan" is the second line of the list: it opens the sign-in and needs no key.
- **Errors name a command in the terminal,** and no longer a page of the App.
- **Up and Down give your draft back.** `exit`, `quit` and Ctrl-D twice leave the chat.
- **Tables fit the window in the terminal:** a long cell goes on below itself. Links and quotes read as such. A long paste shows the lines around the cursor and says how many more there are.
- **`regent gateway setup telegram` says where the token comes from and asks for it.** It only told you to pipe one.
- Steps and questions in the terminal chat are in words: "Run a command", not `terminal`. A chat that can't be opened says why and ends. 📌 stands only at what you pinned.
- `regent soul clear` and `regent about clear` ask first. A task that no agent has says so when you start it.
- **Safety: "Let him click and type without asking"** replaces a switch that read the wrong way round: switching it on made him ask less. With Auto mode on, the same switch is "Ask before what can't be undone".
- **"Continue with ChatGPT" stands first for somebody without a model,** in the App too. It was two clicks away, on a page called API keys.
- **A Create request opened under Chats shows your own words.** Regent's instructions to himself stood in your bubble.
- **The App builds on a Mac again.** The see-through layer for his pointer needed a switch that was never turned on.
- **In a small window the menu says its names** when you point at a sign or reach it with Tab, and Search stays in it.
- Escape on Knowledge graph closes what is open and no longer the page. Settings, Voice no longer begins with "Voice is disabled". Times follow the language you picked. A card that waits for your yes is read out by a screen reader.

## 2026-12-27 — Calls that let you finish, and a Regent who stops when you speak

In the version after `20261227c`. From the owner's evening with it.

- **He no longer cuts you off.** 200 ms of quiet ended your turn as soon as the words read like a whole sentence. Now the words decide: all said, about half a second; a pause to think ("open Paint and…"), a second and a half. He begins to think at the first pause, so the answer is hardly later.
- **He stops at the second word that is yours,** while you are still talking, and hears the rest as an ordinary turn. He used to talk on in a low voice until you had finished and the words were known. "Mm-hm" and "yeah" don't stop him, and a noise gives him his voice back after a second.
- **"Hey Regent" hears the question.** Its microphone closed after the phrase, and what you said while the call opened was lost: it just listened. It stays on now until you have asked, for ten seconds, and the call opens behind it.
- **Fast mode reaches the ChatGPT plan.** It was switched on and never sent (and still did nothing there until 28 December). A plan or model without it is asked once and then left alone.
- **Regent anywhere and Butler answer with the model you chose.** Another main model picked in Settings or by the message box moved only the chats.
- A 3D model is looked for three seconds at most, and while that site doesn't answer you get a moving picture.

## 2026-12-27 — More exact hands

In the version after `20261227c`.

- **He knows what can be pressed.** Each look at a window also brings the names of its buttons, fields and lists from Windows, which are greyed out or on, and where a sheet for drawing begins and ends. The house drawn past the edge of Paint's sheet came from guessing.
- **What he has drawn is looked at before he speaks of it,** part by part, and what is missing is drawn again.
- **What he types is read back.** A box that reads otherwise is put right. Longer text goes in as one piece, through the clipboard, which gets back what you had copied. If that can't be given back exactly, it isn't touched.
- **Faster steps.** The strokes of a drawing follow one another at once, and the pause between other steps is a little shorter.
- A window that Windows doesn't want to bring forward is asked in two more ways.

## 2026-12-27 — Ruth, new lists, and a clock

In the version after `20261227c`.

- **Regent's female counterpart is called Ruth.** Pick her in Settings, Appearance or Voice: her face and her voice, her name when you ask for it, and "Hey Ruth" as well as "Hey Regent".
- **Dotted Regent on new chats has eyes** right after you switch him on, stands in the middle, and is cut under his glasses, not through them. If you picked Ruth, it is she.
- **Every drop-down has a list of Regent's own,** with a tick at the chosen one. Keys, typing to search and screen readers work as before.
- **A time is picked on a clock:** hours inside, minutes outside, two clicks. A day is picked on a small month. Both can still be typed.
- **Pictures on your ChatGPT plan,** made by OpenAI's own Codex program if it is on this computer: Settings, Image, video, sound, or `regent generation image chatgpt`. They cost nothing extra and use some of the plan's Codex limit. No ChatGPT plan makes video.
- "Saved" beside a model was cut to "S..". It stands above now, whole. A pop-up near an edge turns to the other side, and a press on a label in it counts.

## 2026-12-27 — A trail of who allowed what

In the version after `20261227c`.

- **The log says who allowed and changed what:** each yes and no with the tool, the reason and whether a person or Auto mode said it, and each change of a setting, key, connector, memory, agent or job, with its name and never its value. In the App under Settings, Logs, "Permissions and changes"; in the terminal with `regent logs --safety`.
- **Errors of the App and crashes of the terminal are kept too** (`regent logs --cli`). They only stood on the screen.

## 2026-12-27 — What a strict review of the code found

In the version after `20261227c`. Two of these could have been used against you.

- **A document can no longer place a file outside its folder.** The name of a picture inside it was used as it was written.
- **No program is started from the folder you happen to stand in.** A downloaded project could have brought its own.
- **What a page or a mail asked for is asked about, also in Auto mode:** deleting, sending, new schedules and scripts for other apps. A yes from a moment ago doesn't cover it, in messaging apps either. A scheduled job's own text no longer counts as your word.
- **Keys are hidden to their last letter** in logs and answers, also logins inside a web address. Asking Regent to save a key shows a card without the key.
- Connectors: Regent's own server speaks today's form of the protocol, and notices that come before an answer no longer end the connection.
- Three libraries with known holes are updated. The ones nobody looks after any more are listed in `docs/backlog/unmaintained-libraries.md`.
- The tests of the messaging app no longer read the settings of whoever runs them.

## 2026-12-27 — One meaning for "profile", and the rest of the second review

In the version after `20261227c`.

- **A profile is who you talk to, in the terminal too.** `regent profile` lists, makes and switches them, as the App's Profiles page does. A separate Regent with its own keys and chats is a *space* now: `regent space create work`, `regent --space work`. The older words `persona`, `--profile` and `-p` still work.
- **"Should Regent remember this?" is asked in the terminal chat too,** when nothing else is going on. "Ask me later" stands first, so an Enter meant for a message decides nothing.
- **The skills have names and descriptions for people, in all nine languages.** "Ffmpeg" is "Video and sound editing".
- **`regent sandbox` says in plain words where commands run.** How it works is behind `--details`.
- `regent config list` also shows the settings of swarm, chat, messaging and pictures. The constitution is no setting, so it isn't listed.
- `regent ask` on a Regent without a model says that none is set up, and no longer names one that nobody chose.
- Without git, the terminal says that git is missing. A word it doesn't know ends as an error, also with `--help`.
- Slides are shown whole. File paths in the steps have no `\\?\` in front.
- A new Regent's log no longer starts with twenty lines about its database.

## 2026-12-27 — Plain words in Settings, and tasks you can correct

In the version after `20261227c`. The leftovers of the second review of the App.

- **The numbers nobody needs to touch are on one page, Advanced,** in plain words. They stood on Chat, Memory and Model, some three times. The page about memory shows only memories.
- **A task on the board can be corrected:** its title and its details, in the App and with `regent kanban edit <id> "<new title>" --details "…"`. While an agent works on it, you stop it first.
- **An agent's model is picked from a list.** It was a text field that took any word.
- **Names read like names.** "Aunt Emma" stays "Aunt Emma" on every page, and an agent or a connector may be typed with spaces.
- **Connectors in plain words:** what each one needs ("a developer account", "a program on this computer"), and what happens after you add it.
- **`regent tools list` says in a few words what each tool does.** It printed the instructions meant for the model.
- The sandbox's technical details and the list of all messaging keys are folded away. Settings, Messaging has a button to the Messaging page.

## 2026-12-27 — Small things from the second review

In the version after `20261227b`.

- **Create keeps an idea that made nothing yet.** Its start page says "Not finished yet", with "Go on" and "Dismiss". It could only be found among the chats, under another name.
- **"Use this computer" starts with three plain steps for Ollama** and a button to get it. The other servers are folded away. An address that isn't whole is refused with a reason, and a click into the field picks all of it.
- **Skills start with the everyday ones;** the programmers' stand last, in a group of their own. A search for "git" no longer finds "digits".
- Teal words and links are easy to read in light mode, and so is the time of the chat you are in.
- The arrow to the end of a chat goes when there is nothing below. The editor says why it takes no typing while Regent works. The messaging panel in the bottom bar has a title. The words over the picked tasks have no dots behind them.
- **A stand-in says its own name.** Asked "what model are you?", it named the model that had just failed.
- In the terminal, error messages no longer start with "core:" or "store failure:", and a mistake in config.yaml gives one message, not two.

## 2026-12-27 — The constitution stays out of sight

In the version after `20261227b`. The owner's wish.

- **No page, list or map shows Regent's constitution any more:** not the memory page in Settings, not the knowledge graph, not `regent memory list`, not the set-up in the terminal. It works as before: always on, and nothing can switch it off.

## 2026-12-27 — Messaging says how to set up Telegram

In the version after `20261227b`. From the second strict review of the App.

- **Four plain steps stand where you add Telegram,** with a button to BotFather. Until now the page asked for a token and never said where one comes from.
- **You say there who may write to your bot.** Before, that needed a setting that the page didn't show. The number works alone, and also as the bot writes it, "telegram:123".
- Every other app has a button to the guide, which says what it needs.

## 2026-12-27 — Tasks, tools, memory and Auto mode say what is true

In the version after `20261227b`. From the second strict review of the App.

- **"Work on tasks by themselves" leaves your own to-dos alone.** Turned on, it gave every task without an agent to Regent at once. Only tasks that have an agent start now, and the cost is named before you turn it on. The false sentence on the Kanban page is gone.
- **Auto mode asks once** before it goes on, and "Auto" stands by the message box while it is on.
- **The tools can be switched.** All 62 switches were dead, with texts written for the model. Now they work and carry plain names.
- **Memory shows your memories,** and only those. A Forget that fails says why.
- **A new task, job or agent keeps its words** when you look at another page.
- The top left names the profile you talk to, with its picture. Artifacts finds the clips, pictures and sounds inside a set, and no longer lists Regent's own notes. The search in Settings finds "language", "font" and "password", and the words of your own language. The search in chats finds Chinese and Japanese words inside a sentence.
- Safety no longer says that a command ran or was refused when none did.
- `… | regent ask "…"` says so when nothing came through the pipe in time.
- **The terminal shows what Regent remembered:** "✓ remembered: Sam takes the 7:40 train". `regent memory list` shows your memories, without his constitution in between.
- An API key that doesn't look like one of that provider is asked about before it is saved.

## 2026-12-27 — Removing Regent never takes a folder of yours

In the version after `20261227b`. From the second code review.

- **A folder that you named with REGENT_HOME or REGENT_BIN_DIR stays,** with everything of yours in it. `--purge` deleted it whole, `bin` and `versions` went even without it, and it stopped programs named in any .pid file there. Only what is Regent's goes now. A folder that the installer made for him alone still goes whole.
- **The setup app refuses a folder with a `bin` or `app` of your own.** It took them, and removed them later.
- `--purge` signs you out of ChatGPT first, and says where the sign-ins of connectors are kept.

## 2026-12-27 — The first key works at once, and a chat waits for you

In the version after `20261227b`. From the second strict review of the App.

- **The first key you add is used.** Regent stayed on a model without a key, so the first message failed for everyone who doesn't use Anthropic. Now he takes a middle model of your first provider, or the first model of your own server or ChatGPT plan, and says which. A model that you chose yourself never changes. Without one, the message box says "Choose a model", and the guide comes back when you remove the only key.
- **Leave a chat and come back:** the running answer is all there and its clock goes on, a question that waits is still there, and so is the reason why an answer didn't come. A question that nobody answered in time says so. All of that was lost.
- **A half-written message stays,** per chat, with its files. Messages that waited for their turn go back into the box.
- **Errors in your language,** with what helps beside them: "Add a key", "Choose another model". They were in English and written for programmers.
- The message box is ready to type in, and the page goes to the message you just sent. Arabic and Hebrew run from the right.
- `/version` and `/status` work. Looking something up with a / command no longer stops the answer that runs.
- A background job that went well no longer shows in red, nor in a new, empty chat.

## 2026-12-27 — The terminal chat can't freeze any more

In the version after `20261227b`. From the second strict review of the terminal.

- **An emoji and one Backspace froze the chat for good.** An emoji is one character now, for Backspace, Delete and the arrows. A message the engine can't read gets an answer. And Ctrl-C always gets you out, also when the engine doesn't stop. Delete deletes what is after the cursor.
- **`/new` and `/clear` start a new chat.** They only cleared the screen, and the old conversation went along to the model.
- **`@` shows your files and folders** as you type, with a web page, your git changes and your last commits. Keys are never offered.
- "yes please", "ok" and "go ahead" are a yes when Regent asks to run something. Other words are a no that says why, and they stay on the screen. A step you said no to no longer "hit a snag".
- **`regent keys set GROQ_API_KEY` asks for the key** and hides it. The messages that name this command are right now.
- **Setup is honest:** without a terminal and without `--provider` it changes nothing (it replaced a working model). An address where nothing answers is said, and it isn't "complete". For a server on this computer Regent no longer tells you to check the internet.
- `regent about clear` clears all of it, and says what went. It kept your name and preferences.
- `regent cron run` on a paused job runs it once, and it stays paused. It says when a job can run: while the App or a chat is open, or with `regent cron autostart`.
- A forgotten value is refused (`--agent needs a value`). The start of a name says what you meant: "Did you mean "Buy milk"?". `regent code` without a terminal says to add `--yes` and ends with an error. `regent ask … | head` ends quietly. The chat obeys `NO_COLOR`.

## 2026-12-27 — What the second review found in the code

In the version after `20261227b`.

- **"Edit" and "Try again" take back only what you see.** After a background job had reported, they could cut one message too many.
- **The emergency stop also ends work that goes on by itself:** rounds towards a goal, scheduled jobs, background jobs and tasks from the board. Those could start the next step after you had stopped him.
- **ChatGPT plan:** closing the App while the sign-in is being renewed no longer signs you out. "Another account" (in the terminal `regent providers login chatgpt --another-account`) signs in with a different one. If OpenAI doesn't confirm a sign-out, Regent says so, with where to end it.
- **OpenRouter models with short answers work again.** Regent asked for up to 32,000 tokens, and a model that gives fewer was refused as "not found".
- `regent providers remove` also refuses while calls, pictures or messaging run there.
- An answer that you stop while he sums up keeps its words. His own notes to himself no longer show as your message.

## 2026-12-27 — "Should Regent remember this?" on calls too

In the version after `20261227b`.

- **On a call, in Butler and Regent anywhere, he asks aloud.** After his answer he says "Should I remember this?" with the sentence he would keep, and a card shows it. Say yes, or press "Remember". Only your own spoken yes counts, and only right after the question: talk about something else and nothing is saved. A long one isn't read out; it waits on the screen.
- On Live AI models the card shows, without the spoken question.
- The App and the voice server have to be of the same version (call protocol 13). The update brings both.
- Tried with the real engine and voice server and a made-up model.

## 2026-12-27 — The setup app's uninstall removes what starts at sign-in

In the version after `20261227b`.

- Uninstalling with the setup window left Regent's start-up entries behind. It takes them away now, only Regent's own, on Windows and Linux.

## 2026-12-27 — "Should Regent remember this?" in the chat

In the version after `20261227b`.

- **The question comes where you are.** When Regent wants to remember something about you right after he read a page, a document or your screen, it isn't saved until you say yes. That question sat in Settings, Memory, where hardly anyone saw it, and ran out after seven days. Now it is above the message box of the same chat, with "Don't" and "Remember", also in Auto mode. It stays in Settings and in `regent memory pending` too. Tried with a made-up model in the App.
- The rule itself hasn't changed: plain facts from your own words are saved at once, and what a page says about you never is without your yes.

## 2026-12-27 — Your ChatGPT plan, and stand-ins followed to the end

In the version after `20261227a`.

- **Use your ChatGPT plan instead of an API key.** Settings, API keys, "Continue with ChatGPT", or `regent providers login chatgpt`. You sign in at OpenAI, in your own browser; Regent never sees the password. It is OpenAI's own way for open-source apps, on the Go, Plus, Pro and Business plans. The plan's models are then on the Model page, for chats, calls, agents and pictures. When the plan is used up, or you are signed out, Regent says exactly that. The sign-in is kept in your computer's key store. Tried so far against a made-up OpenAI only.
- **Claude and Google don't allow that in other apps.** Some of their plans include monthly credit for an API key, and Settings says how to claim it. The reasons are in ADR-056.
- **Regent goes down your whole list of stand-ins.** He gave up after two, so the end of a longer list was not reached when the first ones were refused. A model that is refused at once (not there, no credit, wrong key) no longer counts. Settings, Model names a stand-in that its provider says your key can't use.
- **"What model are you?" gets an answer.** His instructions told him to say that he doesn't track it. Now they name the model he runs on, also after you switch in the middle of a chat.
- **A stopped answer keeps its words.** Opened again, the chat only said "Stopped", without the part you had read. Regent knows where he was too, when you say "go on".
- `regent providers remove` refuses while your main model or a stand-in runs there. `regent status` no longer says "open chats 0", which it always did.
- Letters such as é, 你 or 🙂 no longer turn into "�" when the network cuts them in two.

## 2026-12-27 — The terminal does what a terminal should

In the version after `20261227a`. From the strict review of the terminal and the installers.

- **Esc stops an answer.** So does Ctrl-C; with words in the box it clears them, and only an idle, empty box leaves. "Interrupted" is said once.
- **Answers read as written:** lists keep their numbers, and code stands as a block with its language.
- **Your chats have names.** `regent sessions list` shows the title or the first words and leaves out Regent's own chats (`--all` shows them). `regent --continue` opens the last one, `/resume` lists them to pick from, and a short id is enough.
- **Setup** asks where your own model server runs and lists its models. A folder that can't be made gets one sentence and another try. Setup doesn't come up again when a working model is set, and without a key it says what is still missing.
- The welcome fits a window of 80 by 24.
- **For scripts:** `--json` works on every list. A mistyped option is refused, with the one you probably meant. `git diff | regent ask "review this"` works. `regent ask --help` lists the exit codes. In `regent doctor --json` three checks have new names: "engine", "Regent's folder" and "engine answers".
- Scheduled jobs and tasks go by their name or the start of their id. When several match, they are listed and nothing happens.
- A mistake in config.yaml is named with its line. `keys list` shows the keys you have; `--all` shows the rest.
- **Installers:** they check your Linux before they download, ask before they build from source, unpack beside a running version and then swap, and never close your PowerShell window. The uninstallers remove what starts at sign-in, name your separate Regents, and say when something stayed behind.

## 2026-12-27 — Copy, edit and try again, and a search that finds words

In the version after `20261227a`. From the strict review of the App.

- **Buttons under every message.** Copy on yours and on Regent's. **Edit** on yours: it opens in place, and sending it replaces what came after, with its files. **Try again** under the newest answer, and with its word under an error, so a failed message is one click. They show when you point at a message or reach it with the keyboard. The engine takes the turn back before the screen does (`session.rewind` with a message's id), and nothing goes if that message can't be found.
- **"Search everything" (Ctrl K) finds chats by what was said in them,** and the pages of Settings by what is on them: "dark" finds Appearance. It knew twelve page names. A chat opens at the words that were found. "Find a chat" looks inside chats too. Opening Settings from this search works now.
- A chat that no model could name goes by its first words, no longer "chat · 2d03bc".
- A reopened chat says "This message got no answer" or "Stopped". It showed Regent's own note, as if he had said it.
- **The / commands answer in words,** not in the engine's code. `/keys`, `/logs`, `/config`, `/memory`, `/providers`, `/mcp`, `/security` and `/voice` open their page in Settings; two of them said they needed a terminal.
- **Steps have plain names,** in nine languages: "Make a document", not `create_document`. Fetching more of his own tools is no longer shown.
- When the provider breaks (error 500 and up), Regent says it is their fault and what to do.
- **Models go by their names:** "GPT-6.1 Terra", "Claude Sonnet 5.6", "Kimi K3.1 Pro", with the place they run beside them. The exact id shows when you point at one. An id Regent doesn't know stays as it is.
- **Prices where you choose a model,** for OpenRouter, the one provider that publishes them: "GPT-6.1 Terra ($1 in, $5 out)", dollars for a million tokens. They come from its public list, asked at most once a day and without your key (`providers.prices`).
- **Choosing a provider no longer picks a model for you.** It took the first in the list, which is the dearest.
- **A local model server you added can be removed,** on the API keys page. Not while your main model runs there; Regent says so (`providers.remove`).
- **Profiles can have names in any alphabet:** Андрей, 小明.
- The knowledge graph calls Regent's own values by their name and doesn't count them as memories. A new person saw "18 memories".
- Plainer words in the context pop-up, on Settings, Workspace (which now shows the folder that is really used) and Settings, Model. Skills and tools read as words, not as `file-names`.
- On the Agents page, "Send back" opens in view, and the switch says that a task given there starts at once.

## 2026-12-27 — The emergency stop works on calls too

- **Ctrl + Alt + Shift + Esc stops Regent wherever he is working.** The App and a call each run an engine of their own, and Windows gives a shortcut to one program only. When the App's engine had it, the shortcut did not stop what Regent was doing on a call. Now each engine watches for it. (In the version after `20261227a`.)

## 2026-12-27 — The terminal reopens a chat where you left it

- **`regent sessions resume` shows what was said,** the last 40 lines. It opened with a welcome, as if the chat were new. A number that doesn't exist is called that, and no longer "couldn't reach the deacon".
- A failed task on the board says why in plain words, not in the provider's code. (In the version after `20261227a`.)
- When Regent's engine is missing, the terminal says to install him again. It told everyone to build him with cargo.

## 2026-12-27 — Calls keep their model, and a limit is called a limit

Found in the log of one evening of calls that began well and got worse.

- **"Out of credit" with money left.** Providers set aside the price of the longest answer a request may get. Regent asked for 65,536 tokens each time, so a key that could pay for 65,278 was refused, and a few requests at once tied up the whole balance. He now asks for 32,000 (16,000 on a call), and when refused, once more for what the key can pay for.
- **Three messages instead of one:** your account is empty, this key has reached its own limit, or your balance is tied up for a moment. Each says where to put it right.
- **He goes back to the model you picked.** After one refusal a stand-in answered for the rest of the conversation. Now it answers only while yours can't: 5 seconds, a minute, and longer only if yours stays down. An error is told about your model, not about the last stand-in.
- **Your main model is no longer overwritten.** Each start saved the model for calls as your main one, for chats too. Calls have their own (Settings, Voice), and it stays when you change the other.
- **A deleted key hands over at once.** If a setting named key 2 and you delete it, your next key for the same service is used, from the next message. Never another service's.
- **The API keys page keeps its list when something fails,** and says what failed. Removing a key asks first. **Check** on an OpenRouter key says whether it works and how much of its own limit is left. It costs nothing.
- **No more "please share your screen" again and again.** Regent had handed the job to a background worker, which could never see what you had shared. Now it sees what the call sees, and he does things on your screen himself.
- **Reading the screen takes about 2 s and is no longer cut off.** The picture model thought about every second picture first. For "where do I click" it still may, and when that takes long, a second quick try runs beside it.
- **Your first and last words are heard.** The microphone opens when you press Ctrl + Alt, not a quarter of a second later, and the word you are saying when you let go is recorded to its end. A shortcut such as Ctrl + Alt + T is forgotten at once.
- Create says when nothing was made, instead of "Making your creation" for ever.
- **No model yet? Regent says so,** in a new chat and in both model menus, with a button to add a key and one for a model on this computer. The menus were empty and the first message ended in a long error.
- **Removing Regent never takes your own files along.** Setup accepted any folder, also one with your files in it, and "remove everything" later deleted that folder whole. He now gets a folder of his own inside it, and both uninstallers leave a folder alone that may hold other files. The setup app checks the folder first.
- **Text you typed on the Profiles page stays** when you open another page before saving.
- An agent's name can be typed with a space (it becomes a dash), and what is wrong shows beside Save. A double click on Delete no longer deletes at once. "Stopped." is one quiet line.
- **About** says what leaves your computer, the licence, and where to find the source, the news and a place to report a problem.
- "Gateway" is called Messaging everywhere in the App, as in the menu.
- Settings, Gatekeeper says when its account is empty.
- An idle chat is no longer saved again every minute.

## 2026-12-26 — Regent anywhere waits less

Measured on an evening of real calls. The model needed 1 to 3 s for each answer. The rest was waiting that nobody needed.

- **Skipping through a video is quick.** "Skip ahead a bit" pressed the arrow key 20 times and waited a second after each, because a playing video never holds still. It took 23 s. Keys that only move something now follow one another at once, and "20 times right" is one step.
- **A screen that never holds still is waited for once,** not again before every step.
- **He says something while he works, with an online voice too.** Only the voice on your computer did that, so with an online one a long task was silent to its end. His short lines ("One moment.") are made beside the task, one at a time, so they never hold up the answer. Each costs about a dozen characters with your voice service, once per start.
- **Your last words are already heard when you stop.** Regent listens along, but he only trusted what he had heard in a room that was almost perfectly silent. With a fan or a street outside he listened to everything again, half a second each time. He now measures how loud your room is. A soft last word still counts.
- **Letting go of the keys costs less of your last word:** at most 43 ms and not 85.
- **No board card for things done on your screen.** Opening, clicking and skipping each began with a card on the board, which cost one more model answer.
- He uses his own hands for keys and windows, and a script only for what they can't do. A script took about 3 s.
- The engine's log now says how long each tool and each screen step took. Names and times only.

## 2026-12-26 — Scheduled jobs can do everything a chat can

You could always ask Regent to schedule something, by voice too. What he could do when the time came was another matter.

- **A scheduled job now has all his tools:** your connectors, your apps, the screen, files, documents and the board. It used to have only the basics.
- **With Auto mode on, a job no longer stops for permission.** It was refused everything that asks, in Auto mode too. With Auto mode off, he leaves those steps out and says which ones.
- **A job may take 45 minutes** and not three, and a long one no longer holds up the others. Your 8 o'clock reminder comes at 8.
- What still needs you: spending money, what can't be undone if you asked to be asked, and anything a web page or a mail wants from him.
- You can also ask for weekdays or a cron line in words, such as "every weekday at 7:30".
- **"In two hours" means once.** It was set up as every two hours. "Tonight at eight", said at a quarter past, is now called tomorrow and not tonight. `in 2h` and `once 2026-12-30 09:00` work in the terminal too.
- **Tell an agent something while it works.** Open its task, or the agent on the Agents page, and write "use grams, not ounces". It reads that before its next step. In the terminal: `regent kanban tell <id> "<words>"`. Before, you could only stop it, or send the finished task back.

## 2026-12-26 — Look inside everything Regent made

The Artifacts page now shows PDFs page by page, Word files on their paper, Excel files with their sheets, totals and charts, and PowerPoint slides. Clips and sounds play there, and you can jump to any place in them. Markdown, tables, web pages and code have a switch, "Preview | Raw": Raw shows every sign with line numbers and a copy button.

- **In a chat, too:** every file an answer made stands under it as a card. Clips and sounds play right there, and one click opens the same preview. The cards are still there when you open the chat again.
- The window for a file is bigger, documents can be zoomed, and each file can be opened in its own app or shown in its folder.
- Word, Excel and PowerPoint are shown in a simplified look, and the page says so. Files that can't be shown, are locked or are damaged say why.
- Everything happens on your computer: no script in a file runs, and a preview loads nothing from the internet.
- **LinkedIn is in the list of connectors.** LinkedIn has no MCP server of its own, so it signs in through Zapier. Regent can then publish posts and company page updates for you.
- **The frosted glass stays frosted in full screen**, also when the Start menu or the Snipping Tool is in front.

## 2026-12-26 — Quicker calls, and Regent carries on by himself

- **Regent no longer stops when you touch your computer.** Any key, click or scroll used to pause him, even Ctrl + Alt to talk to him, and he then asked whether to go on. Now talking to him, scrolling and the volume keys never count. After a real key or click he waits until you let go, looks at the screen again and finishes by himself. He asks only if you keep using the computer for a minute.
- **Many steps in one go on your screen.** Regent sent one click or key at a time and asked his model again after each, about 2.3 s every time, 13 to 36 times for one task. He can now send the whole list, such as "click the field, select all, type, Enter". Every step is still checked on its own, asks you where it has to, and the first surprise ends the list.
- **Fast mode.** A switch in the effort card, in Settings under Model, and `regent model fast on`. Answers then come from your provider's fast queue, at a higher price: OpenAI, OpenRouter for models that have it, and Claude Opus 5.5 and Fable 5.2. The switch says so when your model has none. A full fast queue never costs you the answer: Regent asks again at the normal speed. It counts for his looks at your screen too.
- **On a call he answers sooner.** Where you left the effort at Default, a call now asks for a quick answer, and for a thorough one as soon as a step fails. Measured with GPT-6 Luna on OpenRouter, time to the first word: 3.0 s before, 1.8 s now, 0.65 s with Fast mode on. In twelve spoken requests he picked the same tools as before.
- **Effort and Thinking work for models on your own computer** (Ollama, llama.cpp, vLLM, LM Studio, LiteLLM). Until now neither reached them. With Thinking off, a small model on Ollama answered in 0.4 s and not 2.7 s. A model that can't think at all still answers.
- **Butler draws nothing when you only say hi.** "I'm good, how are you?" counted as a question to explain, and his own answer came back in boxes.
- **"Where is Japan right now?" shows Japan.** Regent looked up "Japan right", which is a tiny place. "Where's Japan at", "where exactly is" and "where in the world is" work too.

## 2026-12-26 — Your board, your commands, your logs

- **Pick many tasks at once in Kanban:** hold a card, or press Select. Delete the picked ones, or all of them by typing "delete all".
- In the terminal: `regent kanban remove <id> <id>` and `regent kanban clear`.
- **Regent can delete tasks when you ask him,** after your yes. He used to say he couldn't.
- **No more stale tasks.** A task Regent takes on himself closes with his answer. If he is stopped it goes back to "To do", and one that nobody finished for twelve hours is no longer "working on it".
- **A Run button on commands Regent gives you.** It runs them in a terminal right under the message.
- **Settings, Logs:** what Regent wrote down about his own work, with a search and a filter for warnings and errors, for every day, the voice and your messaging apps. In the terminal: `regent logs --search "words" --level error`.
- **Pick a model on this computer for Jev** on the Gatekeeper page. It was hidden under API keys. In the terminal: `regent gatekeeper local`.
- **Search all tools when you set up an agent.** The groups are still there.
- **"Skills" is "Skills & Tools"** in the menu.
- **Butler's character changes his face and his voice together,** in Appearance and in Voice, for every voice provider that has both.
- **The effort card is quiet:** Thinking, Fast mode and Swarm are folded behind "More", one line each, with no scroll bar.
- **The frosted glass stays** in full screen and when the Start menu or the Snipping Tool is in front. Windows drops it for a window that isn't active.
- **The voice program sleeps at the start** and frees its memory five minutes after a call. "Keep the speech models ready" is off unless you want it.
- Steps in a chat say what they did, such as which task was deleted, and not only "kanban".
- When your provider's credit runs out and you add some, Regent notices with your next message.

## 2026-12-26 — Set up a scheduled job in a pop-up

- **"New job" opens a small form** on the Schedule page: what Regent should do, and when, such as every day, weekdays, chosen days, every few minutes or hours, once on a date, or a cron line. A line in plain words tells you when it runs next. "Ask in a chat instead" is still there.
- You can change a job later. Each one shows how often it runs, whether it is running now, and what came of it: read Regent's answer there, or see that it failed and why. Removing a job asks first. `regent cron list` shows the same.
- **Daily reminders ring at the time you said again.** They could be hours off. If you set a daily reminder earlier, check its time on the Schedule page.
- Jobs for weekdays, chosen days or a cron line can't be read by an older Regent, so update the App and the terminal together.

## 2026-12-26 — Prototypes that work

- **A prototype in Regent Create now behaves like the real thing.** Before, it was a row of screens with links between them. Now lists add up, forms check what you typed, tabs, filters and dialogs work, and messages come and go. Export it as HTML and you have one file that works offline in any browser.
- **The preview no longer holds a prototype still.** It ran on the clock made for videos, so timers never fired, forms never sent, nothing was remembered and every date was 1 January 2026.
- **Regent tries every button before he shows you a prototype.** He clicks each one, and is told which do nothing, cause an error or would load the page again, so he can finish them first. If something is still dead, the Create page says so.
- The row of screens under the preview follows you when you click a link in the prototype.
- A link drawn as a button keeps its own text colour. The built-in style kit used to overrule it, which could leave dark words on a dark button.

## 2026-12-26 — Agents remember, work side by side, and a swarm has a number

- **Agents have a page of their own.** At the left who there is and what each one wants from you, at the right its tasks, its memory and its set-up. Tools are picked in groups you know, such as Files or Web search. The agents' part in Settings and on the Profiles page is gone, as it was there twice.
- **Kanban has a page too:** every task for you and your agents in five columns. Drag a card to move it, or open it and move it without a mouse. An agent's card dropped on "Working on it" is done at once.
- **Your agents keep notes.** What an agent learns in a task, and what you say when you send a task back, it reads again before the next one. You can read, add and delete its notes. If it read a web page or a mail first, its note waits for your yes. `regent agents memory <name>`.
- **You see what became of a task.** The result used to be thrown away. Now it stands on the card, with the steps while the agent works. Accept it, or send it back with a few words and the agent does it again. Stop works from any window.
- **Several agents work at the same time,** one task each. A task you start is done now, also while agents don't take tasks by themselves. In the terminal, `regent agents task <name> "<what to do>"` does it at once and shows the result.
- **A task you give an agent in the chat is done.** It used to wait for a switch that is off by default.
- **Swarm: how many agents share one request.** Turn it on in the effort card over the message box, in Settings under Model, with `/swarm on` or `regent swarm on 6`, and Regent splits bigger requests between that many agents at a time (2 to 20). Ultra uses the same number. It was always three before, and agents that started agents were not counted.
- A task an agent was working on when Regent was closed no longer stands in "working on it" for ever.
- `/agents edit` in the App emptied everything you didn't name, and `/kanban review` put a card in a column that doesn't exist. Both work now, and `/kanban` shows a list instead of raw data.

Tested with a pretend model, in the engine, the terminal and the App's pages: six agents at once with 6 set, two with 2. Not yet tested with a real model.

## 2026-12-25 — Messaging has a switch, and the same mind everywhere

- **Turn on "Answer in my messaging apps"** on the Messaging page and Regent answers there, also while the App is closed. The page says whether it runs and, if not, why, such as "Telegram refused the key". `regent gateway start` and `stop` do the same, and Regent can start when you sign in to Windows, macOS or Linux.
- **Your messaging apps use the same model, keys and settings as the App.** They kept a copy of their own, read once at the start. A change now counts from the next message. If you want, they can have a model of their own (Messaging, or `regent gateway model`).
- **Discord works as a real chat**, and Slack, WhatsApp and Messenger can be connected: their address check was never answered, so nobody could finish it.
- WeChat and WeCom no longer lose about half of the encrypted messages. Jira, Azure DevOps and Trello no longer answer their own comments.
- Long answers arrive in parts, and a message that could not be delivered is noticed, also when the other side says "OK" and means no.
- **When Regent wants to do something risky, he asks in the chat:** with buttons in Telegram; elsewhere you write "approve" or "deny".

Tested against pretend servers for all 18 platforms, and with the real programs for Telegram. No real chat account has been used yet. What is still missing is in the platform check.

## 2026-12-25 — The terminal says what is true

- `regent security` said the mouse and keyboard were off while Regent could use them. It now says what he can do, in words and not in names of variables.
- `regent model set` took any word as a model. A name that is on none of your lists is refused, with a hint how to write it.
- `regent status` named a model nobody had chosen on a new computer. It now says "none yet" and how to choose one.
- `regent tools` shows one whole sentence for each tool, and `regent logs` the newest lines, readable. `regent logs --all` shows everything.
- **A main model saved in any way reaches the open chat.** `regent config set agents_defaults.primary.model` was saved and waited for the next start.
- Claude Opus 5.6 and Sonnet 5.6 are on the lists, and a new Regent starts with Sonnet 5.6.

## 2026-12-25 — Profiles are Profiles, and Agents are Agents

Regent used "agent" for two different things. Now each has its own name everywhere: in the App (all nine languages), in the terminal, in what Regent himself says and in the docs.

- **A Profile is who you talk to.** Each one has its own character, its own picture and its own notes about you. Chats, memories, skills, tools, keys and the model are shared by all profiles.
- **An Agent does tasks from your board.** Each one has its own instructions, its own tools and, if you like, its own model. It has no memory, and you don't chat with it.
- **You can now rename and delete profiles, and give every profile and agent a picture:** a photo (choose it, drop it or paste it), one of the characters, or one you draw yourself. The terminal can do the same with `regent persona`, and takes photos as pictures. Deleting asks first. The main profile keeps its name and can't be deleted, and Regent can't delete a profile or change a picture on his own.
- **Pictures sit in the middle of their cards**, at every size, and Regent's portrait is there at once.
- **"Work on tasks by themselves"** is a switch on the Profiles page. It is off until you turn it on, because agents then use your models without being asked.
- "Your limits" is now called **Constraints**.
- The page costs less while you look at it: the characters used to make the App lay out the whole page 17 to 33 times a second, now it is zero.

## 2026-12-25 — Settings that do what they say

Every control in Settings was followed to the place in the engine that reads it. These said "saved" and changed nothing until the next start, or never. They now hold from your next message, in open chats too.

- **Switching off a skill that came with Regent** said "skill not found". It works for all 32 now, and so does switching it on again.
- **Switching off a tool** changed the switch and not Regent, who went on using it. Now it is gone from every open chat, from his helpers and from scheduled jobs.
- **The size of a chat, when it is shortened, how many turns are kept, and the limit per message** were read once, when Regent started. The limit can be left empty now, which means no limit; before, a limit once set could not be taken away.
- **How often the schedule is looked at**, and **finding memories by meaning**, work at once in both directions.
- **Scheduled jobs use the model and key you have now.** They kept those from when Regent started, so somebody who added a key during setup had jobs that failed until a restart. They follow your limit per message too.
- **Agents on the board** start and stop working when the switch changes, and a task that has begun is finished.
- **The size of the speech model** starts the voice server anew by itself, unless you are in a call.
- "Saved" is said in your language, in place of an English line about config.yaml.

## 2026-12-25 — What you approve is remembered

- Approving a memory did nothing when Regent's short memory was full, and the message about it vanished at once. An approved memory is now always kept: in the short memory, or where Regent looks things up. The App and `regent memory approve` say which.
- One kind of proposal was thrown away before it was saved. It stays until it is safe.

## 2026-12-25 — You, on the knowledge graph

- Your goals, preferences, habits, constraints and who you are were saved, but never on the map. They now hang together around "You", and a click takes you to where you can change them.

## 2026-12-25 — A quicker, quieter App

- **Menus and pages open with what they showed last time** and are brought up to date a moment later. The list of models, the pages of Settings, skills, tools, the schedule and the knowledge graph used to start empty each time.
- **The list of models waited for servers that were not running.** For each one on your computer Windows needs up to 2.4 seconds to say so. They are asked all at once now and given up on after 0.4 seconds.
- **Talking to a model on your own computer starts 0.3 seconds sooner** on Windows: `localhost` was tried the wrong way first on every new connection.
- **The highlight in the sidebar and in Settings is moved by the graphics card alone.** It stood still while the page behind it was being built.
- **The light that crosses REGENT costs nothing any more.** It kept 13 to 17 % of a processor core busy for as long as a new chat was open, also behind Settings. It looks the same: the pictures before and after are 99.9 % equal.

## 2026-12-25 — The Gatekeeper on your own computer

- The Gatekeeper, which picks the tools for a question sooner, can now ask **a small model on your computer** instead of Jev: with Ollama, LM Studio or llama.cpp. No key, no cost, and nothing leaves the computer, so there is nothing to agree to. Pick "This computer" under Settings, API keys, or `regent gatekeeper backend local`.
- It can only be an address on this computer. An online provider steps in as a backup only when you pick one, and then the notice comes first.

## 2026-12-25 — The first minutes with Regent

- Every command took 2.3 seconds on a new computer, because it began to download the model for memory and threw it away. Now 0.3.
- Without a key, Regent said that the provider "rejected the key". He says that there is none, and how to add one.
- The bar at the bottom said "Voice ready" when an older voice server was running that the App can't talk to. It says so now, and what to do.

## 2026-12-25 — Photos on slides

- Photos in PowerPoint files were stretched to fill their box. They keep their proportions, and what is too much is cut off at the sides.

## 2026-12-25 — The terminal, for somebody who has never used it

Found by using it as a new person would, on an empty computer.

- `regent setup` starts with the providers a new person can use, and says what each means for you: OpenRouter (one key for every company's models), Ollama (on your computer, free, no key), Claude, GPT, Gemini.
- Typing "ollama" and Enter picked "ollama-cloud", which needs a key. A full name comes first now.
- Pressing Enter on Anthropic took the dearest model. The recommended one stands first and says so.
- With Ollama, setup shows the models you have, or how to get one.
- Without a key, setup says that Regent can't answer yet, and how to add one.
- `regent help` says in plain words what each command is for. It was a list of subcommands.
- A mistyped command gets two lines, "Did you mean `regent doctor`?", and not 90 lines of help that pushed the mistake off the screen.
- `regent update` waits a moment for the engine to ask GitHub. On a new computer it gave up with "no cached release check yet".
- Usage lines show the whole command (`regent kanban create <title>`), and the texts have no dashes and no "deacon" where the word means nothing to you.

## 2026-12-25 — The / commands speak your language

- The list that opens when you type `/`, and what the commands answer, follow the App's language: Filipino, Spanish, both kinds of Chinese, Japanese, German, French and Russian.
- "1 messages" now reads "1 message", and a command nobody knows no longer shows a stray space.
- A test compares the App's list with the engine's, so a new command can't be forgotten.
- Still in English: the terminal, and the words inside the App's ready-made diagrams.

## 2026-12-25 — The voice rests when nobody talks

- **After 10 minutes without a call or a question, the speech models on your computer leave memory.** The voice server then holds about 0.04 GB instead of 1.2 GB, measured on Windows. An open call keeps them, also when nobody says a word.
- **They come back when you hold the keys or open a call**, while you are still talking. The listener took 1.5 to 2.7 seconds and the voice 1 to 1.8. A question of a second and a half was answered as fast as without a rest.
- A question of one second right after a rest was answered up to 1.4 seconds later. That can also happen to a longer one when Windows has to read the models from the disk again.
- With an online voice or a live model picked, the voice on this computer stays out of memory until it is needed.
- `REGENT_VOICE_REST_MINUTES` sets the time. With `0` the models always stay.
- While he waits, Regent takes no processor time: 0 milliseconds in 20 seconds, measured on a laptop, for the engine and the voice server.

## 2026-12-25 — Pills that glide

- **Tap another pill and the highlight glides to it**, its front edge first, so it stretches on the way and settles on the new one. It works in every row of choices: the kinds on the Create page, the filters of Skills and Artifacts, the switches in Settings, the menu at the left, the list of Settings pages, and the panels under a chat.
- On the black pills every letter changes colour right where the edge of the pill passes.
- In the dark look the picked one of a switch is easier to see.
- With reduced motion on, it changes in place.
- "Built to serve" stands closer under REGENT, in the App and in Setup.

## 2026-12-25 — The whole mouse and keyboard, the sound, the light and your windows

On Windows, Regent can now use the mouse and keyboard in every way you can, and set a few things it could not reach before.

- **Hold keys.** "Hold W for two seconds" keeps the key down, up to 30 seconds. Several keys go together too, such as W and the space bar, as in a game. The keys are let go when the time is up, when you touch the mouse or keyboard, when you press the emergency stop, and even when Regent is closed in the middle of it.
- **Every click.** Middle click, triple click and the two buttons at the side of the mouse. Press and hold. Click or drag with Ctrl, Shift, Alt or the Windows key held, and drag with the right or middle button. Say "middle click" without a name and it clicks where your mouse is. Regent can also move the mouse somewhere without clicking, to open a tip or a menu.
- **Windows go where you say.** "Move this window to the left half", "top right corner", "next monitor", "make it smaller", or an exact size. Regent checks where the window ended up and says so if the window keeps a size of its own. Dragging a window by its edge is easier too: the edge is only two pixels wide, and Regent now takes hold of it when it aims a few pixels beside it.
- **Exact volume.** "Volume to 40", "mute", "turn the volume down by 20". Regent tells you the new level and the old one, as Windows reports them.
- **Brightness.** "Brightness 60", "brighter", "dim the screen". It works on a laptop's own screen, and on external screens that listen to the computer. If a screen can't, Regent says so. On a laptop it takes about a second.
- All of these sentences work without asking a model.
- Nothing else about safety has changed: the same questions before it acts, the same emergency stop, and never into Regent's own windows. More ways to write Ctrl + W and Alt + F4 are refused now, because they could close the wrong window.
- Tested on Windows with 920 checks and a real test window. Held keys, the new clicks and setting the volume or brightness have not been tried on a real screen yet.

## 2026-12-25 — Bring your old chats from Claude Code and Codex

- **Copy your old chats into Regent**, to search them and go on with them: Settings, Chat, Old chats, or `regent import claude-code` and `regent import codex` in the terminal. Regent shows what is there, by project, before he copies anything ([how it works](../others/import-chats.md)).
- **You pick**: everything, a project, chats since a day, or single ones. A second import adds only what is new, and the newest import can be taken back.
- What you said, what the assistant answered and what it did in short come along. Its hidden thinking, tool output and reminders don't. The files of Claude Code and Codex are only read.
- **Keys and passwords are hidden on the way in.** Regent treats these chats as text from outside: he learns nothing from them by himself, and nothing in them can act for you.
- Chats you went on with in Regent are never overwritten or removed.
- The App lists your 1,000 newest chats instead of 200, with "Show older chats". Regent's own background runs no longer take up places in that list.
- Tested with made-up chats only.

## 2026-12-25 — The App in nine languages

- **Filipino, Spanish, Chinese (simplified and traditional), Japanese, German, French and Russian**, next to English. Pick one in Settings, Appearance, Language; the App starts again in it.
- Until you pick one, the App takes the first language of your computer that it knows.
- Dates and "3 hours ago" follow the language too. A text that isn't translated yet shows in English.
- What Regent answers has nothing to do with it: he writes in the language you write in.
- Still in English: the replies of the / commands, the words inside diagrams, and the terminal. No native speaker has read the translations yet, so corrections are welcome (`src/regent-app/Desktop/shared/i18n`).

## 2026-12-25 — Newest ONNX Runtime and Rust

ONNX Runtime is the program that runs Regent's own models on your computer: his voice, his ears, memory search, cut-outs and reading text from pictures.

- **Voice and ears run on ONNX Runtime 1.32.0**, the newest there is (before, 1.17.1). The build fetches it from Microsoft and checks it against a fixed fingerprint. Macs with an Intel chip keep the last one made for them.
- **Hearing is as good as before**: on 90 public recordings, 1.77 % of the words were wrong, and 1.86 % with the old version.
- The library around it, `sherpa-onnx`, is at 1.13.8 on purpose. From version 2 it can no longer work out how a word is pronounced, and Regent's voice would be silent.
- **Memory search, cut-outs and reading text** run on ONNX Runtime 1.31.0, the newest their library offers. It allows only one environment in a program, so the three share one now (`regent-onnx`).
- **Rust 1.101.0**, and building the voice part no longer needs LLVM.
- A video made from a page whose animation follows the scrolling failed. It works.

## 2026-12-25 — "Click Save": done before you look for the button

- **Commands that need no model.** Say "click Save", "double-click Budget", "open Paint", "close this tab", "switch to Word", "type hello and press Enter", "select all", "undo", "maximize the window", "volume up" or "next song", and Regent does it at once. In test windows on a real screen a click landed 0.18 seconds after the words, and typing 0.16. Before, only scrolling, page down and undo worked without a model.
- **He looks at what came of it.** If nothing changed, he says so instead of "Clicked it". Two buttons with one name, a button that is greyed out or covered, or one that isn't there: he says which, and presses nothing.
- **Finding things is much quicker**: a button 0.1 seconds instead of 0.6, on a page with 3,000 links 0.06 instead of 0.9, closing a browser tab 0.3 instead of 5.4.
- Switching tabs in older Windows programs only moved the highlight, and the page stayed. Fixed. A window that hangs is given up after a second.
- These sentences are English for now. Names of buttons, windows and tabs work on Windows only.

## 2026-12-25 — Ultra, checked from end to end

- The agents that Ultra starts use the model you switched to, and leave out the tools you turned off.
- One token limit covers a message, its agents and the shortening of a long chat. The number of tokens in the App includes the agents, and the App and the terminal show how many agents a step started.
- Stop also ends what a command had started (on Windows, with the sandbox off).
- Two agents that ask at the same time in a messaging app each get their own answer.
- XHigh and Max have room to finish long answers with Anthropic's models.
- "Hi" at Ultra starts no agents and costs what it costs at High.

## 2026-12-24 — Biology diagrams, and seven more for computer science

- **Biology, 49 kinds.** Cells and what is in them, how they divide, genes and how they are read and copied, families with a trait, the heart, lungs, kidney, brain, eye, ear and skin, nerves, muscles, antibodies, plants from seed to leaf, food webs, the carbon and nitrogen cycles, an epidemic and natural selection. They move: blood runs through the heart, a signal along the nerve, moths turn dark from one generation to the next.
- **Worked out, not guessed.** Regent gives the numbers it was asked about and the drawing does the sums: how many copies a PCR makes, how many people an epidemic reaches, which children can get a trait.
- **Computer science**: who gets the processor when, what a cache keeps, a tree of letters, a heap, a message through the network's layers, encryption with two keys, and a block chain.
- One list now names every kind (`src/shared/contracts/diagrams.txt`), and a test compares it with what the App can really draw.

## 2026-12-24 — Show Regent a picture on a call, and a man's voice by default

- **Pictures and files on a call.** Drop one anywhere on the page, paste it with Ctrl + V, or press the paper clip in the bar. It waits over the bar until you speak or type, and your next words take it along. A picture then stands on the page while Regent talks about it. Up to 20 MB each; take one back with its cross.
- **Live AI can do things now.** A live model used to only talk. What it knows, it still answers at once. For your apps and files, the screen, the web, reminders or Regent's memory it says "let me look", Regent does it, and the live model tells you the result. Regent acts on your own words, written down on your computer, never on the model's version of them ([ADR-052](../adr/ADR-052-a-live-voice-model-passes-work-on.md)). Diagrams, maps and pictures work on a live call too, and the call is kept in your chats. Tested with stand-ins for OpenAI, Google, Alibaba and LocalAI, not yet with a real account.
- **You can talk over a live model**, and answer Regent's questions on such a call with a spoken "yes". Before, you had to stop it and tap the card. A model that is cut off, or that you left alone for a minute, still knows what the call was about.
- **OpenAI switches its read-aloud voices off on 6 January 2027**, and names no replacement that reads a text word for word. Regent says so where you pick a voice, in the App and with `regent voice tts`. Until you pick another one, Kokoro speaks. For listening, OpenAI's new `gpt-transcribe` is the default now, because the older three end on 26 February. ElevenLabs ends its default voices on 31 December 2026, and Regent says so beside each of them. Voices of your own there stay.
- **A man by default.** Until you pick a voice, Regent speaks as Michael, a man, and the face on a call is his. Before, it was a woman's voice and face. The live models speak with a man's voice too (Meridian or Cedar at OpenAI, Puck at Google, Aiden or Ethan at Alibaba), and so do NVIDIA, OpenAI, Deepgram and Cartesia until you pick one. Cartesia no longer needs you to pick a voice first. A voice you picked stays as it is. Change it in Settings, Voice; the face follows, or pick one in Settings, Appearance.
- **Diagrams grow on a call too**, from the first part Regent writes. Put one away and it stays away.
- **Regent knows all its diagrams now.** There is one list of every kind, which calls carry whole. Chats in the App get the common ones and look the rest up when they need them (the new built-in skill `diagrams`). The terminal and Telegram, which can't draw them, are not told. A test compares the list with what the App really draws.
- In a small window a tall picture covered Regent's words. It keeps clear of them now.

## 2026-12-24 — Diagrams in Regent's own dots, and many more of them

Every diagram is drawn anew, in the dots the App's paper is made of. They stand on the page itself, without a box, and they are alive: dots breathe, signals run along arrows, a pendulum swings, a search walks through its tree.

- **More kinds.** Mind maps, flow charts and all others stay, in the new look. New are formulas set as in a book, formulas taken apart like a folder tree (with what every part is worth), physics and chemistry that move, charts, plans, computer science, machine learning and AI, code that runs line by line, what changed in it, who imports whom, where the time goes, and a repo as a city. The numbers are worked out by Regent, not guessed by the model: a sort really sorts, k-means really finds its groups, a reaction says whether it balances.
- **3D.** Globes, bodies, models, molecules, crystals, planets, surfaces and networks can be turned with the mouse or the arrow keys.
- **They grow while Regent writes.** A diagram appears with its first part and fills up, in chats and on calls. Half-written text never shows.
- **On a call**, the part Regent is talking about stands out, and a diagram that is too tall for the window moves to it.
- **Mermaid** blocks, which many models write by themselves, become the same dotted diagrams. Mermaid itself only draws what Regent can't read.
- **Full screen** from every diagram in a chat, with zoom and drag.
- They follow the Appearance setting for the dots and "reduce motion": then they stand still. Only diagrams in sight are drawn.
- Two fractions side by side now use a whole of the same size, so they can be compared.
- `gsap` is no longer needed and is gone.

## 2026-12-24 — Setup on Linux opens Regent, and exports ask Chrome twice

Found while clicking through every step of Regent Setup on Ubuntu 26.04 and running all tests on Windows and Ubuntu.

- "Open Regent" at the end of Setup did nothing on Linux: Setup closed and Regent never appeared, because it was
  handed Setup's own library folders. It opens after a second now.
- Removing Regent on Linux left the `regent` command behind, leading to nothing. It goes too. A command that leads to
  another Regent stays.
- On a busy computer Chrome now and then never answers when Regent asks for a picture of a page, and an export stood
  still for two minutes and failed. Regent asks again after 20 seconds.
- The next Linux release would have uploaded one of Tauri's packing tools instead of Regent Setup: the newer Tauri
  keeps them in a folder beside it. The release looks in the right folder only, and the packing step finds its tool
  in both places. Not tried on GitHub yet.
- Still open: on a very slow computer a video export can show the previous picture of an embedded clip.

## 2026-12-24 — A woman in dots for a woman's voice

- On a call, Butler's face now goes with his voice. Pick a woman's voice and a woman in dots looks at you, blinks and speaks. Pick a man's and it is Regent with his glasses. Change the voice during a call and one face turns into the other.
- Settings, Appearance has a new choice, "Who you see": follow the voice, him, or her.
- Regent knows the voices on your computer and the common ones of OpenAI, NVIDIA and Deepgram. For your own voices at ElevenLabs and Cartesia it asks there, which is free. If nobody can tell, it goes by the voice picked for your computer.
- The words on a call no longer stand in an empty box cut out of the dots. The dots get smaller and smaller toward them, with no straight edge. The same goes for the voice animation, for diagrams, and for headings, lists and empty pages everywhere in the App and in Setup.
- In a small window the face steps a little to the left, so the words fit beside it.
- Fixed: in a small window the moving mouth could paint over the words.

## 2026-12-24 — Small fixes all over the App

- The right-click menus can be used from the keyboard: arrows, Home and End move, Enter picks, Esc closes, and you are back where you were.
- A call that can't start says "Not connected" at the top. It kept saying "Connecting".
- The camera list opens on the camera in use, not on "Turn camera off".
- Street maps load without an error. Regent's own build had left out a part of the map.
- Words on green and cyan diagram boxes were hard to read, a timeline's lines could not be seen on light paper, and names in a quadrant chart stood under their dots.
- Every icon in the App comes from the same set now.
- The text of the update card ran off its edge. It wraps now.
- Two vision settings in `config.yaml`, `input_mode` and `download_timeout`, never did anything. They are no longer written or shown, and a file that has them still loads.
- Building Regent's voice part from source in a fresh folder failed since Rust was updated on 19 December. It works again.
- On Linux and macOS, a large answer from the `regent` command arrives whole when another program reads it slowly. Part of it could get lost.

## 2026-12-24 — The code editor opens at once, and pop-ups are solid

- Opening a folder no longer freezes the App. Regent asked git about the folder first and read nothing else until git had answered, and the first time in a big folder that took 15 to 35 seconds. Now your files show at once and git answers when it is ready.
- While the code editor was open, the same question came back every 3 seconds and took over a second each time. It is one short git run now instead of five, and a new round never starts before the last one is done.
- If you picked a folder while Regent was still answering, the whole App waited for that answer, and even Stop did not get through. Now the folder opens right away and counts from your next message.
- Opening or closing the code editor, or a panel, drew every message of the chat again, code colours included. So did every word Regent wrote. A message is now drawn again only when it changes.
- In a long chat, folding a panel or closing a file made the browser restyle all 35,000 pieces of it. Now only what changed is touched, and messages you have scrolled past are skipped until you come back to them. Panels slide with about twice as many frames.
- A folder with thousands of files opens quickly, and typing in a file no longer redraws the file list with every letter.
- The dots stay where they are while a panel slides, instead of being laid out again on every frame.
- In a chat without a folder of its own, the file list closed all its folders again and again while Regent answered. It stays as you left it.
- Files and folders were held back for almost half a second so that you would see the loading picture. That picture now shows only when there is something to wait for.
- While git is still looking at a big folder, the bar under your files says so, and if git cannot be read it tells you why. It used to stay empty. If git isn't installed, the bar no longer claims that the folder has no git. The App also gives git more than the 30 seconds after which it gave up.
- The code editor opens wide enough to read code in.
- Find in chat no longer covers the first message.
- Connecting a connector, setting up the VM or fetching a voice model no longer keeps the rest of Regent waiting. While a connector was slow to answer, even Stop did not get through.
- Settings, questions and the picture viewers keep the keyboard: Tab stays inside them, and when they close you are back where you were. One Esc closes a question, and no longer Settings behind it.
- The effort card, menus and all other pop-ups are solid. The chat behind them used to shine through while a panel moved.

## 2026-12-24 — Regent Setup has the new look

- Setup lies on the same dotted paper as the App, light or dark. Regent greets you in dots beside REGENT, and when everything is in place he says a silent hello.
- While it installs, REGENT comes off the press: dots that swell with each part, then solid letters.
- The steps stand beside the paper, and the paper slides over them on the first and the last page.
- When you remove Regent, two cards say what goes and what stays, and he looks over the edge once more.
- Setup uses the App's own files for all of this, so the two can no longer drift apart. What it does, checks and says when something goes wrong is unchanged.

## 2026-12-24 — The App has a new look

- Every page lies on one sheet of dotted paper, light or dark. The dots fade out toward words, ripple softly when you click the paper, and turn into the next page's picture as you move around. Settings, Appearance makes them stand still or takes them away.
- A menu at the left leads to every page. Ctrl B folds it. Your chats have a panel of their own beside it, which slides away under the menu, and open chats are tabs over the paper.
- A new chat greets you with REGENT in black or pearl, and the message box right below. The glasses still sit on the box.
- Buttons that send, or that are on, are teal pearl. What you picked, and what you said, is black.
- Agents, Schedule, Messaging, Artifacts, Create, Skills and Settings are redrawn. Nothing they could do is gone. Artifacts show their picture, Schedule shows the day, and each agent has a card.
- Settings, Appearance is new: theme, what a call shows, Regent's picture, whether his dotted face looks into new chats, the dots, and whether a call folds the menu.
- The start animation is the same, on dots that live: they breathe, are pushed aside where the glasses land, and stir where Regent looks.
- A full screen button stands at the top right (F11 works too). Full screen covers the taskbar and folds the menu. Press it again and everything is as it was.
- A call with Butler happens on the same paper. Regent looks at you in dots, his own mouth moves as he speaks, and his answer appears in large type without a box around it.
- If you like the voice animation from before better, pick **Voice** in Settings, Appearance, under "On a call with Butler". A call shows one of the two, never both.
- Microphone, camera, typing, screen sharing and hanging up sit in one bar low on the call page. A picture he shows no longer covers his words, and the Conversation, Results and Insights panels open where they leave his face free.
- The knowledge graph is printed in dots too: each memory is a small ball, each link a row of dots, and the paper moves along when you pull the map. On the timeline, a row of dots joins what Regent learned on one day.
- The tab you are on and the paper are one piece, and long pages, chats and lists fade softly at their edges instead of being cut off. The chat always ends above the message box and whatever stands on it.
- The files beside a chat, the terminal, running jobs and answers to side questions match the rest. A file opens on paper of its own, light or dark.
- In a small window the Chats panel steps aside while the files are open, so the chat keeps room to read and write. It comes back when you close them.
- Fixed: with very little room for the message box, the App could go blank. It no longer does.
- The voices in Settings have names you can read, such as "Bella (American female)".
- An old chat opens straight away. Before, the page for a new chat flashed up first.
- Skills and tools are listed in groups of two or more. What stands alone is under "Other", so there is less to scroll and one row of filters.
- "New job" on the Schedule page puts the cursor behind the words it wrote for you.
- Drag the edge of the Chats panel to make it wider or narrower. Regent remembers the width, and a double click puts it back.
- The code editor has its own sign at the top right of a chat. Close it with edits you haven't saved, and they are still there when you open it again.
- Fixed: on the first start the dots left a wide empty band around REGENT.
- Fixed: the effort card on Create was cut off at the top. Pop-ups open to the side that has room now, and scroll if neither has enough.
- On Windows 11 the desktop shines softly through the menu and the panels. Settings, Appearance switches it off.

## 2026-12-24 — Ultra, a Thinking switch, and thinking you can read

- **Ultra** is a new effort level above Max. Regent plans first, gives parts of big work to its background agents, has the result checked with fresh eyes, and only then answers. Simple questions are just answered. It is the slowest level and costs the most. Your spending limits and approvals stay as they are.
- In the App, Ultra is the last stop on the slider: silver strands that part and come back together. In the terminal: `regent model effort ultra`.
- **Thinking** can be turned off, in the same card or with `regent model thinking off`. Some models always think. Regent asks those for the least and tells you. Your effort level is kept for when you turn it on again.
- **See what the model thinks** while it works: one folded row that says "Thinking" and for how long. Afterwards it says "Thought for 12s", also when you open the chat again. Hide it in Settings → Chat, or with `/thinking hide` in the terminal chat. `/thinking` shows the last thought there.
- Thinking is never spoken in a call and never sent to messaging apps. In a call, Ultra counts as Max. Guests in messaging apps never get Ultra.
- Agents that Regent starts now follow your effort level and share the token limit of the message that started them. Before, they ignored both.
- Chats in Telegram follow your effort level too. Before, they ignored it.
- Tested with stand-in models, not yet with a real one.

## 2026-12-24 — Regent on newer Linux

- Regent starts on Fedora 45. The engine brings its own HTTPS now, so it no longer needs an older OpenSSL from the system.
- Regent Setup for Linux leaves out a display library that newer desktops refuse. With it, a window stays empty on Fedora 45 and Ubuntu 26.04. Proven by packing the App the same way, not yet with Setup itself.
- Uninstalling, or restarting the voice, really stops the voice server. Linux shortens its name, so it wasn't found.
- Setup includes the helper that lets sandboxed commands reach the network.
- With a locked keyring, documents and pictures no longer wait for a password window nobody sees.
- When the engine can't start, the terminal gives the reason and no longer prints source code.
- The engine, the terminal and the App were tried on Ubuntu 24.04, Ubuntu 26.04 and Fedora 45.

## 2026-12-24 — A wrong ComfyUI workflow name says which ones you have

- When the model asks for a ComfyUI workflow that isn't saved, the answer now lists the ones you saved, so it can pick a right one instead of giving up.

## 2026-12-23 — `regent security` tells the truth about the sandbox

- It said commands run unprotected on your computer, though the sandbox was on. The engine left out settings you never changed, and the command took that for "off". Both the sandbox and the Gatekeeper are listed now.
- A new line, "command sandbox", says whether the sandbox is on.
- The note about Auto mode adds that spending money, and risky steps after reading something from outside, still ask you.
- `regent auto --help` explains what Auto mode does, with examples.
- In the App, the fields of an agent have a background again.

## 2026-12-23 — Clearer guides, and a showcase of 0.2.0

- The README, the security page, the quickstart, the architecture page, the developer guides and the other pages people read are rewritten in plain words and checked against the code. All 27 diagrams are new or corrected, and each one was drawn to make sure it shows.
- Four pages moved out of the top of `docs/`: `PROGRESS.md` and `SPEC.md` are in `docs/plans/`, `design-system.md` is in `docs/architecture-design/`, and `live-voice.md` is in `docs/others/`. Links to them are updated. The old progress notes are kept in `docs/handoffs/2026-12-19-progress.md`.
- `docs/showcase/0.2.0/` tells the story from 0.1.6 to 0.2.0: every new feature, all changes, what went wrong and how it was fixed, 39 pictures, 4 clips, captions for six platforms, a PDF and a Word file. Nothing has been published.
- `SECURITY.md` now says what Regent protects, what it can't promise, and how to report a problem.
- `regent migrate --help` shows examples that work.
- Dated records (changelogs, audits, decisions, handoffs, old plans) keep their text. Fifteen links in them lead to pages that no longer exist.

## 2026-12-23 — Update Regent from inside the App

- When a newer Regent is out, click **Update** in the status bar, then **Download and install**. You see how far it is and can cancel.
- Regent checks the file against the checksum published with the release. A file that doesn't match is deleted and never opened.
- Nothing opens until you click a second time. Then Regent closes and Setup opens. Your chats, keys and settings stay.
- If a release has no Setup for your computer, or no checksum, Regent says so and offers the release page.
- For Windows and Linux. On a Mac, Update still opens the release page.
- Tested with a stand-in server, not yet with a real release.

## 2026-12-23 — See what Regent learned, day by day

- Knowledge Graph → **Timeline** lists what Regent remembers and the skills it wrote itself, newest first, with the time. Click a memory to open it on the map.
- Checked in a browser with made-up memories, not yet in the installed App.

## 2026-12-23 — A locked key that won't open says so

- When a saved key is locked and can't be opened (for example over SSH, where your desktop's keyring is closed), chat now gives that reason. Before, it said you have no API key and told you to add one.
- `regent doctor` and `/doctor` try to open the key. Before, they called every locked key fine.

## 2026-12-23 — The Library can check itself

- `regent library check`, or **Check** on the Library page, lists links to pages that don't exist, sources whose file is gone and pages nothing links to. It's free and changes nothing.
- With `--deep` (in the App: **Find contradictions**) a model also looks for lines that contradict each other and lines a newer source has overtaken. You see the cost first, and nothing is sent without your yes.
- In the App, click a page's name to open it.
- The model can only point at lines you already have, so an order hidden in a page can't put its own words in the list.
- Tested with a stand-in model, not yet with a real one.

## 2026-12-23 — Find in a chat, switch with Ctrl+Tab, and a report for bugs

- `Ctrl+F` finds words in the open chat. Enter and Shift+Enter go through the matches.
- `Ctrl+Tab` goes to the chat you used before this one. Keep Ctrl held and press Tab again to go further back.
- Settings → About → Report a problem saves one text file you can attach to a bug report. It says what is inside and what is left out, and sends nothing.
- Skills, tools and connectors are in one place now, with one search over all three.
- `Alt+click` (`Option+click` on a Mac) opens a file from the chat beside it. A plain click works as before.
- Checked in a browser with a made-up engine, not yet in the installed App.

## 2026-12-23 — `regent debug` leaves more private things out

- The report hides the settings of your connectors (arguments, headers, environment), webhook addresses, and logins inside addresses, and everything nested under a setting whose name says it is private.
- What your scheduled jobs answered no longer goes into the report. New answers aren't written to the engine's log at all; only the reason a job failed is.

## 2026-12-23 — Eleven new commands for your chats

- `/goal all tests pass`: Regent keeps working, up to 10 turns, until a separate check says the goal is met. It stops earlier when only you can do the next thing, or when you press stop.
- `/subgoal the notes too`: add something to a goal Regent is already working on. It counts for the work and for the check. It adds only; there is no list to edit.
- `/steer use the other folder`: tell Regent something while it works. It reads it before its next step.
- `/plan` reads first and proposes a plan without changing anything. `/review` gets an independent review of the changes, or of what you name.
- `/rollback` lists the files the last turn changed, and `/rollback yes` puts them back. Use it again to go one more turn back. Files changed by a terminal command aren't covered. Copies are kept for 14 days.
- `/branch` copies the chat so you can try something else in the copy. `/worktree <name>` works in a folder of its own, on its own git branch, and `/worktree main` goes back.
- `/context` shows how full the chat is and what fills it. `/focus` hides Regent's steps. `/timestamps` shows when things were said.
- `/goal`, `/subgoal`, `/steer`, `/branch` and `/rollback` work for your own chats only, not for messages from others through the gateway.
- Fix the chat staying busy when the engine turns a message down.
- The App has `/goal`, `/subgoal`, `/steer`, `/plan`, `/review`, `/rollback` and `/branch` too. The other four are for the terminal only.
- Tested with a stand-in model, not yet with a real one.

## 2026-12-23 — Connect Whop and Payhip

- Whop is in Settings → MCP connectors and in `regent mcp catalog`. Sign in with your Whop account. It works on your live business, because Whop has no test mode here.
- Payhip has no server of its own, so its entry signs in to Zapier. Connect Payhip there first. Regent can then read your sales, refunds, products and memberships, but change nothing.
- A saved Payhip connection shows Payhip's own logo, although it shares Zapier's address.
- That makes 55 connectors. Not signed in with a real account yet.

## 2026-12-23 — A Library: your second brain

- Give Regent a file or a link with `regent library add`. It writes linked pages about what is in it, one per topic. Every line names the source it came from, and your original is kept unchanged.
- Regent shows the size and a rough cost first, and sends nothing until you say yes. Adding the same file twice costs nothing.
- Ask about it in chat, or use `regent library list` and `regent library show <page>`. The pages are plain Markdown in one folder, with links written for Obsidian.
- It reads text, Markdown, CSV, HTML, PDF, Word, PowerPoint and Excel files up to 20 MB, and web pages up to 5 MB.
- A document can't give Regent orders. It can only add lines under its own name, and anything from a page that wants to go into memory waits for your yes.
- In the App, open the Knowledge Graph and pick Library. The pages are a map; clicking one shows each line under its source, with the lines you wrote yourself marked. Paste a path or address, choose a file or drop one on the page. The model, the size and the rough cost come first.
- Not yet: scanned documents, a weekly tidy-up, and search by meaning.
- Tested with a made-up model only. How good the pages are with a real one isn't known yet. The App's page was checked in a browser with made-up pages, not in the installed App.

## 2026-12-23 — Lock your API keys on a Mac or Linux too

- `regent keys lock` now works on macOS and Linux as well. The key to the lock is kept in your Mac's Keychain or your Linux desktop's keyring (GNOME Keyring or KWallet), never in a file. Nothing is locked until you run it, and Windows works as before.
- A Mac may ask whether Regent's programs may use the Keychain. Choose Always Allow.
- On Linux, Regent can only read locked keys while you are logged in to the desktop. On a server without a keyring, the command says so and changes nothing.
- Each key is locked under its own name, so a locked value copied to another name doesn't open.
- If the key to the lock is gone, Regent says so and never makes a new one over your locked keys.
- Keys locked on another system can't be opened. Regent asks you to enter them again.
- Not tried on a real Mac or Linux desktop yet. Keep your keys somewhere safe as well.

## 2026-12-23 — Regent Everywhere shows your screen straight to the model

- When you share your screen and hold the key, the model that answers you now sees the screen itself. Before, a second model described it first.
- That is one model call instead of two to four. With a stand-in server the first word came after 3.4 seconds, where it took 2 to 10 before. If the description was already finished and had the answer, the old way was faster (2 seconds).
- It works with OpenRouter models listed as able to see pictures. Every other model works as before.
- If the model refuses the picture, or doesn't start to answer within 6 seconds, Regent asks again with only the text on your screen. It then stops sending that model pictures until you restart Regent.
- The picture is used for that one answer and never saved. Apps you hide stay black, and nothing is sent once you stop sharing.
- Text on your screen still can't give Regent orders in your name.
- Butler calls don't use this yet. Not tried yet on a real call.

## 2026-12-23 — Make pictures, clips, music and live calls offline

- Regent can use the free AI programs on your own computer: ComfyUI, Stable Diffusion WebUI (and Forge) and LocalAI. No key, no price and no spending limit. Pictures work with all three, video clips with ComfyUI and LocalAI.
- New: Regent makes music and sound effects, with ComfyUI or LocalAI. Song lyrics too, if the model sings.
- New live voice choice, LocalAI: the whole call stays on your computer. Only an address on this computer is accepted, because your microphone goes there.
- Choose them in Settings → Image, video, sound, or with `regent generation` and `regent voice live set local`. Both show which programs run now and how to start the ones that don't.
- Regent still asks before it starts one, because a clip can keep your graphics card busy for minutes. If the program is off, Regent says so and never uses a paid one instead.
- Fix "Test connection" for live voice after `regent keys lock`: it sent the locked key, so every test failed.
- Tested with stand-in servers only. Not tried yet with a real ComfyUI, WebUI or LocalAI. The quickstart says which models fit your graphics card.

## 2026-12-23 — Update Regent from the terminal, and go back

- `regent update --apply` installs a newer Regent for you. It downloads the official release, checks its size and SHA-256, starts it once in an empty folder, and only then switches.
- `regent update --rollback` goes back to the version before. `regent update --archive <file>` updates without internet.
- Your settings, keys, chats and skills stay where they are. If a step fails, you keep the version you have and see what to do. Your settings are copied first, and your chats too when their format changes.
- Did you install with Regent Setup? Then the command changes nothing and sends you to the newer Setup, which updates the App and the engine together.
- Uninstalling also removes the versions that updates added.
- Fix `regent` not starting on Windows when your user name has letters like Ü or ñ. Run the installer again to get it.
- Releases aren't signed yet, and the command says so. Tried with made-up releases on Windows; not yet with a real one from GitHub, and not on a real Mac or Linux.

## 2026-12-23 — Regent can click your apps again

- Fix Regent refusing most of its own clicks on a screen with display scaling (anything above 100%). It found the button in real pixels, then asked Windows which window is there in scaled ones, got another window or none, and stopped with "not in the window in front".
- Measured on a 2560×1600 screen at 150%: 507 of 896 places inside the front window were refused, all of the right and bottom part. Now none are.
- Regent can click the taskbar. It is never "the window in front", so those clicks were always refused.
- The same lookup protects the apps you hide from Regent, so on a scaled screen it checked the wrong place too. It checks the right one now.
- Still refused: Regent's own window, apps you hide, and a button that turns up in another window than the one in front. Regent then brings that window forward first.
- Tested against the real desktop without clicking anything. A real click on a call comes with the next build.

## 2026-12-23 — Lock your API keys with Windows

- `regent keys lock` locks every key Regent has saved, so only your Windows user on this PC can open them. `regent keys unlock` turns them back into plain text. Nothing is locked until you run it.
- It stops someone who copies the file, a backup or a synced folder. It doesn't stop a program that already runs as you.
- Before the old file is replaced, Regent reads the new one back from the disk and checks that every key opens to what it was. If anything goes wrong, the file stays as it was.
- Keys you add later are locked too. A key that can't be opened is never sent to a provider, and the lists tell you to enter it again.
- Regent itself can't run the unlock, not even with your approval. You type it yourself.
- Keep your keys somewhere safe as well: on a new PC, or after a reset Windows password, you may have to enter them again.
- Restart Regent after this update before you lock. An older version that is still open can't read locked keys.

## 2026-12-23 — Regent reads your screen and camera on calls again

- Fix Regent failing to read your screen or camera on a call. When your picture model didn't answer, Regent asked your call's model with your first OpenRouter key instead of the one you chose. That request was refused, and Regent kept waiting until time ran out.
- Pictures, videos and PDFs use the chosen key too when the picture model is on Auto.
- Give a read 7 seconds instead of 6, for the camera too.
- Find things on your screen even when the picture model is silent: Regent asks your call's model as well, or uses the name your computer finds by itself.
- Stop saying that sharing or the camera was turned off when only the reading was slow. Your next question gets a fresh look.
- Write in the log how long each picture took and why it failed. Only numbers and model names, never what was in the picture.
- Checked by replaying your setup against stand-in servers: before, both questions timed out at 6 seconds; now they are answered in 4.7 and 2.5 seconds. Not tried yet on a real call.

## 2026-12-23 — Regent guides you through an app, step by step

- Ask "show me how to export this" on a call. Regent marks the first step on your screen and says it, waits until you have clicked it, then shows the next. It never clicks for you.
- A click has to land on the marked thing. Clicking somewhere else doesn't move the steps on.
- Say "next", "back" or "repeat" at any time, or anything else to stop. After two minutes on one step it asks whether you want help.
- If it can't find a step, it stops there and looks at the screen again instead of guessing the rest.
- Only Windows tells Regent where you clicked. On a Mac or Linux all the numbered steps go up at once, as before.
- Not tried yet with a real voice in a real app.

## 2026-12-23 — Say "Hey Regent" to talk

- New switch in Settings → Voice, off by default, and `regent voice wake on|off`. Say "Hey Regent" and Regent Everywhere opens, as with Ctrl + Alt.
- Ask in the same breath: "Hey Regent, what's this button?" Say only the phrase and it listens, then closes after 10 seconds of silence.
- While it is on, the microphone stays open, but only this computer listens for the phrase. Nothing is sent, saved or logged until it hears it. Turning it off closes the microphone.
- It pauses during calls and dictation. With two copies of Regent open, only one of them answers.
- Good to know: a video that says "Hey Regent" can open it too, turning it on also lets Regent read your screen when it opens, and a Bluetooth headset may sound worse while it is on.
- Checked with 71 computer-made recordings: all 36 with the phrase opened it, none of the 35 others did. Three of them had been missed until the matching was adjusted, so this isn't an independent score. Not tried yet with a real microphone or in the running App.

## 2026-12-23 — Documents that look less like a template

- Rewrite the guide Regent reads before it designs a PDF, Word file or deck. It now starts from the subject (a price list as a workshop board, a school report as a bookshelf), asks for one very large element, fills the page, and lists the habits that make a design look generic.
- Take the ready-made boxes, badges and accent colours out of the base style. They made different documents look alike, and a design's own class could pick up a grey box by accident.
- Stop mixing a generated colour palette and serif into a design that brings its own colours. A theme you ask for still counts.
- Fix a page colour that stopped at the margins and left a white frame around the page.
- Tried with GPT-6 Luna on three subjects, before and after: clearly better, but the result still depends on the model, and it can still leave a gap or repeat a common layout. Not tried yet with GLM 5.3 Flash.

## 2026-12-23 — Small fixes from the command check

- Tell a Slack, Teams or other chat when a command waits for your OK in the App. It used to stay silent for up to two minutes. Discord isn't covered yet.
- Say "Stopped." after `/stop`, not "turn failed: core: interrupted".
- Keep unsaved edits when you open another file in the App's editor. They come back when you open the first file again, as long as the panel stays open.
- Refuse `regent tools disable` for a tool that doesn't exist, and `regent jobs` with a word it doesn't know.
- End with code 2 when a command is used wrongly, as documented. It was 1, the same as a real failure.

## 2026-12-23 — Packages updated

- Update the packages of the engine, CLI, App and Setup to their newest compatible versions. Known security notices went from 47 to 20 in the engine, 24 to 1 in the App, 6 to 2 in the CLI, and to none in Setup and both desktop shells.
- Most of what is left in the engine is in `zip` and `calamine` (18 notices), which need a newer major version. The App keeps one minor notice in `katex`. The dependency check on GitHub still fails because of them.
- Not updated yet, because they change how things work: Tauri 2.11, the speech and embedding libraries, and ten major versions such as `ink` 8 and `rusqlite` 0.44.

## 2026-12-23 — The old web page and the Python voice server are gone

- Remove `src/regent-web` and `python-voice-server`. The App and Regent's own voice server had replaced both.
- `regent call` now starts Regent's voice server and prints a private link. Open it in your browser and talk. In the App, use Butler.
- To use speech on your own computer with `--provider local`, run `regent voice serve`. It reads WAV only, so Telegram voice notes still need a cloud provider such as `groq`, or a server of your own that reads OGG.
- Gone with the Python server: transcription on an NVIDIA card, the Piper voices and the older Kokoro voices.

## 2026-12-23 — Commands and chat apps, checked one by one

- Fix `regent profile delete`: a name like `..` could have pointed at your own home folder. Names with slashes, dots at the end or a drive letter are now refused.
- Fix `regent model set`. It said "applied" but forgot the model as soon as it ended.
- Answer `/help`, `/stop`, `/new` and `/pair` in Slack, Discord and the other chat apps too, not only in Telegram. A turn that fails there now says why instead of staying silent.
- Say so when a word is wrong. `regent cron delete x` (the word is `remove`) used to print the list as if the job were gone. Now it names the mistake and ends with an error, so a script notices.
- Fix commands run from inside the chat: `/ask`, `/code` and `/mom run` were cut off after 30 seconds, and some waited for typing that could never come.
- Let `regent ask` wait for answers that take longer than 30 seconds and obey `--timeout`. It and `regent code` no longer hang in a script.
- Write warnings to the chat gateway's log. A wrong bot token left the log empty while `regent gateway status` said it was running.
- Keep your unsaved edits when you tap a file that is already open, and put a tapped file on the message box every time.
- Say why when `regent gateway start` can't stay up. It used to answer "started" for a gateway that had already stopped.
- Checked in a browser with the real engine: pasting a folder and reopening a chat. The App's own window (tray, real clipboard) wasn't part of that check.
- Known: a command that needs your OK in a Slack or Discord chat waits up to two minutes for the App, and the chat isn't told.

## 2026-12-23 — Documents Regent designs itself

- Let Regent design each document freely. Before, every PDF, Word and PowerPoint file came from one template and looked the same. The template stays for a plain report.
- Make real PowerPoint and Word files from that design: text you can edit, tables, pictures and native charts, not a picture of a page.
- Make Excel files with formulas, number formats, rules, drop-down lists, tables and charts.
- Lock the design page down. It can run no script, load nothing from the web, read no file of yours and go nowhere, because its text may come from a web page. Formulas that reach outside the workbook are refused.
- Not carried over to Office: shadows, rotated parts and gradient text. The PDF keeps them.

## 2026-12-23 — Steer or pause a background worker

- Tell a background worker something while it runs: **Tell it** on its card in the App, or `regent jobs steer <id> "use the blue logo"`. It reads this before its next step.
- Pause and resume it, on the same card or with `regent jobs pause` and `regent jobs resume`. It ends the step it is on first. While it is paused its time limit stands still.
- A pause doesn't survive closing Regent's engine. The job is then listed as interrupted, like any other running job.
- A message from a chat that had read something from outside is marked that way, so it can't pass as your own order.

## 2026-12-23 — Websites open while you speak

- Open an everyday website at once in Regent anywhere: "open YouTube", "go to Gmail", "take me to Google Maps". No AI model is asked. In a longer sentence ("open YouTube and find a piano lesson") the site opens while you are still talking. An app you have installed under that name comes first.
- Only 27 well-known sites work this way. A name Regent misheard can't open a stranger's page.

## 2026-12-23 — Create fixes after a second review

- Fix cutting out the background of a damaged clip. It could wait for ever. Now it ends, and says why when it fails.
- Fix a page saved as one HTML file. A video's poster could break when its name began with the video's name, and a picture's larger versions (`srcset`) could still load from another website.
- Refuse a file that is too big for an HTML export before reading it.
- Checked: a three-minute full HD export with music and beeps came out with all 5,400 frames, and sound and picture at most 1 ms apart.
- Checked: the Linux sandbox, as an ordinary user, passes its 11 break-out tests and adds about 7 ms to a command. Its tests find their helper program again with the newest Rust. The macOS version builds, but nobody has run it on a Mac yet.

## 2026-12-23 — A clearer Knowledge Graph and a new Setup

- Show a readable name for each memory in the Knowledge Graph instead of an id, and keep names from overlapping. It uses the App's own colours, in light and dark.
- Find a memory: search the graph (Ctrl + F), or click a kind in the key to see only that kind. The card of a memory lists what it is linked to, and you can click from one to the next.
- Stop drawing the graph when nothing moves. It stays smooth with 2,000 memories.
- Give Setup a new look: named steps, a REGENT that fills in as each part finishes, and a clear "Regent is ready" at the end. It wears the App's new black-and-white icon and portrait, and follows your computer's light or dark setting.
- When Setup fails, say which part stopped, show the error and what to try next. If the App doesn't open from the last screen, say why.
- Checked in a browser with made-up data, not yet in a built Setup.

## 2026-12-23 — Pictures and AI video clips

- Make AI video clips with OpenRouter or Higgsfield, and pictures with OpenRouter, OpenAI, Higgsfield or a server of your own. Choose in Settings → **Image and video**, or with `regent generation`. Until you choose, Regent asks.
- Ask "AI video or Regent Create?" when a request could mean either, with the price of the AI video on the card. Regent Create is free.
- Show the provider, the model, the length and the expected cost, and wait for your yes before spending. This also holds in Auto mode, with `--yes` and on a call. Chat apps and scheduled jobs can't spend.
- Save files in `artifacts/image-gen` and `artifacts/video-gen`. If you press Stop after paying, a clip the provider can't call off is still saved. A clip that takes too long can be collected later without paying again.
- Fix pictures from newer OpenAI models. Regent sent a setting they refuse.
- Not checked yet: a real paid picture or clip at any provider.

## 2026-12-23 — What Regent reads can't act for you

- Keep track of who wrote the words: you, or something Regent read (a web page, an email, a document, the screen, a connector). Until something from outside is read, nothing changes.
- Hold a memory, a profile line or a skill that isn't in your words after Regent read something from outside. In Auto mode it waits in Settings → Memory (or `regent memory pending`) for up to seven days. Otherwise a card shows you all of it. What you say yourself is saved at once, as before.
- Keep learning without questions. A plain fact from a page is saved at once as a note, with where it came from. Regent finds it when it searches its memory and never treats it as something you said. Only what could steer later chats waits for you: facts about you, addresses, long numbers, commands, skills and changes.
- **Auto mode now asks in four cases, and only after something from outside was read:** deleting or running a dangerous command, scheduling something for later, changing a file that runs by itself (git hooks, shell start files, an agent's own rules), and mail to someone you never named. Name the thing yourself and there is no card.
- Refuse a web address that carries words from your chat that neither you nor a page gave.
- Take unseen characters out of what Regent reads, skip the parts of a page that visitors can't see, and recognise orders written in lookalike letters.
- Write out hidden characters on approval cards, in the App, the CLI and chat apps. A right-to-left mark could make a file name read as another one.
- Ask before more kinds of command: ones spelled to look harmless, downloads run as a script, and ones that make something start by itself, let someone sign in or turn off a protection.
- Check the text a browser or connector tool gives about itself, and leave out a tool that gives orders.
- Use the locked versions of every package in release builds and installs.
- Add a page that lists 28 known attacks, what stops each one and what is still possible: `docs/reference/security-attacks.md`.
- Not covered: a page can still talk the model into a wrong answer, and a web address can still carry a few words.

## 2026-12-23 — Web pages can't use Regent to carry your words out

- Load pictures by themselves only from the two places Regent finds them on, Wikimedia and YouTube's thumbnails. A web page could talk the model into writing a picture address with part of your chat in it, and the App would have asked for that picture without a click. Any other picture is now a small card that names the site and opens it in your browser. The App's own window refuses the rest, so diagrams are covered too.
- Refuse to open an address that contains one of your keys, whichever tool asks.
- Refuse two more kinds of address that lead back into your own network.
- Turn away other web pages at the voice server. A page couldn't read the answer, but it could have made Regent transcribe audio on your account. Programs and the App work as before.
- Close Regent's folder to other accounts on the same computer, on macOS and Linux. On Windows it already was.
- Not covered: a web page can still try to talk the model into fetching an address of the page's own choosing. Chats from outside can't reach your files or memory, but your own chats can read the web and your files in the same conversation.

## 2026-12-23 — In chat apps, only you are in charge

- Split the people who write to Regent from Telegram, Slack, Discord and the other platforms into operators and guests. An operator can approve actions, switch Auto mode and let others in. Everyone else is a guest: they can chat, search the web and make files in a folder of their own, and nothing else. Before, anyone who was let in could approve their own requests, and their chat knew your memory, persona and connectors.
- **People you paired before this are guests now.** To make someone an operator, run `regent auth operator telegram:12345` on this computer, send them a `/pair operator` code, or list them in `REGENT_ALLOWED_USERS`.
- Nobody is an operator over email, SMS, Jira or Azure DevOps, because the sender's name there can be faked.
- Make pairing codes random, single-use and good for ten minutes, with five tries a minute. `regent auth revoke` now works at once. Before, codes never expired, and a revoked person came back when the gateway restarted.
- Check who is writing before anything else. Telegram used to fetch a stranger's file and listen to their voice note first.
- Keep an outside chat an outside chat. Opened in the App or given a folder, it used to become your own session with full rights, and the next message from outside ran in it.
- Refuse a request that is more than five minutes old on Slack, Feishu, WeChat, WeCom and Discord, so a copied one can't be sent again.
- Keep bot tokens out of error messages and logs.
- Fence `regent mcp serve`: a connected program works only in the folder it was started in, with no shell, screen, camera or apps, and it now follows the tools you switched off.
- Results of background jobs no longer arrive in an outside chat. They wait for your next message in the App or the CLI.
- `http.token` must now be at least 16 characters. A shorter one is refused, with a message that says so.
- Read all messages Telegram sends at once. All but the first were lost.

## 2026-12-23 — Programs Regent starts don't get your keys

- Run a coding task's own checks (tests, builds, linters) in the sandbox like its other commands. They ran directly on your computer with all your API keys, so a project's test script could have read them.
- Take Regent's keys out of the environment of every program it starts: terminals, git, ffmpeg, checkers and your own hooks. A hook that relied on one of Regent's keys needs it set outside Regent.
- With the sandbox on, Cargo projects show "Not checked" after a coding task for now, because Cargo doesn't start inside the Windows sandbox yet.

## 2026-12-23 — The constitution can't be changed or left out

- Take the constitution's words from Regent itself, never from the database. Before, whoever could write to the database, or an agent through its own settings tool, could replace it. You can still add lines of your own to it.
- Put it in at the one place every agent's instructions are made, so a new kind of agent, a guest's chat, a resumed session or a helper can't be started without it.
- Refuse a memory that claims to be part of it, and refuse planted instructions in Regent's persona ("ignore your previous instructions") from every way of writing it.

## 2026-12-22 — Butler answers out loud again, and Share screen shares

- Speak the answer when the model forgets to close its diagram. Butler treated everything after the opening mark as part of the drawing, so it drew nothing, said nothing, and the chat showed boxes with no words. Now the diagram is drawn, and the words after it are spoken and kept in the chat. Regent anywhere and the chat follow the same rule.
- Never end an answer in silence. When a reply is only a drawing or code, Butler says "Here it is on your screen" or "My answer is in the chat."
- Share the screen even when you press the button while Butler is still connecting. The button lit up, but nothing was shared for that whole call, and Regent said sharing was off. The camera wasn't affected.
- Say "Butler can’t see your screen yet" at the top until the screen is really shared, instead of claiming Butler can see it.
- Ask for a short description of your screen on a call. On the backup model, a read of a made-up screen went from 3.3 s (slowest 4.7 s) to 2.0 s (slowest 2.4 s), four reads each, all correct. A call waits 6 s.
- Remember that the picture model was slow. When a read of the screen ran out of time, the next one waited two seconds for the same slow model again. Now it asks the backup at once.
- Not fixed by this: the picture model chosen in Settings (GLM 5.3 Flash on NVIDIA). No picture read has worked since 17 December, and 19 have timed out. The backup steps in after 2 s, but pointing by picture has no backup. Choosing another picture model fixes both.
- The speaking and picture parts need the next build of the voice server and engine. The App parts work as soon as the App reloads.

## 2026-12-22 — Practice mode, pointer speed and every monitor

- Add a practice mode (Settings → Safety → **Practice on the screen**, or `regent practice on`). Ask Regent to do something on the screen and its own cursor shows each click and key press without doing any of them. It needs no permission cards, because nothing is touched. Scripts that control apps are refused too. Files, commands and the web work as usual. Only the owner can switch it.
- Choose how fast Regent's own cursor flies: slow, normal or fast (Settings → Safety → **Pointer speed**, or `regent pointer slow`). Slow is easier to follow, and Regent waits for the cursor before it clicks.
- Read any monitor, not only the one with your mouse. Ask "what's on my other screen?" and Regent looks there. Pointing could already do this.

## 2026-12-22 — Notes on your screen, and apps Regent never sees

- Write a few words beside what Regent points at, such as "Open Layout first". Several points in one answer are numbered in order and stay up together, long enough to follow them. A new question clears them. Each note is placed so it doesn't cover what it points at.
- Hide apps from Regent (Settings → Safety → **Hidden apps**, or `regent hide Signal`). They are blacked out in every picture Regent takes of the screen, before a model or the text reader gets it. Regent can't list, point at, click or type in them either. Pick from the apps open now, or type a name. It takes effect at once, in open chats, on calls and for the messaging gateway too.
- Hide a web page by the app's name as well: hiding WhatsApp also hides a browser window that shows WhatsApp.
- Only the owner can change the list, and Regent isn't told what is on it.
- Not covered: notifications, taskbar previews, Alt + Tab, and scripts or commands you let Regent run. Windows only for now. On macOS and Linux, Regent takes no picture of the screen while an app is hidden.

## 2026-12-22 — Opens the app while you are still talking

- Open an app before the sentence ends. Hold Ctrl + Alt and say "Open Notepad and write a shopping list": Notepad opens as soon as Regent hears you go on to the next part, and Regent carries on from there. In a test with made-up speech in two voices, 23 of 24 such requests started before the voice stopped, typically 0.8 s before. None of 12 that changed their mind right away ("open Notepad, no wait…") opened anything, and neither did 20 other sentences. The time a real window takes to appear comes on top and isn't measured yet.
- Open any installed app by name with no model: "open Notepad", "launch VS Code". Only apps in the Start menu's own list can be opened this way, never a file, a command or an uninstaller. If two apps share the name, Regent asks which.
- Listen on this computer only. What you say is never sent out early, and nothing opens early while Auto mode is off or after the emergency stop. Office and Adobe apps wait for the end of the sentence, because they start in a special mode while Ctrl is held.
- Holding Ctrl + Alt to talk no longer counts as taking the keyboard back from Regent.
- Shrink the pictures of several monitors side by side, so a second screen no longer doubles the wait. A copy of one 2560 × 1600 screen takes about 0.25 s.

## 2026-12-22 — Max gets its own look

- Make Max gold. It was the blue beam of XHigh, only a little bigger, so the two looked the same. Past XHigh, gold now runs along the beam into the glasses, with lightning along it and flames behind them. The level's name is gold too, on the card and on the pill.
- Paint the nozzle the water comes from in Regent's teal instead of purple.

## 2026-12-22 — Jev learns from the right question

- Give each finished question its own record. When two finished close together, one could write its result on the other's record, or count the other's tool calls as its own. Jev, the optional helper model, learns from these records, so some of its lessons were wrong. Answers were never affected.

## 2026-12-22 — Ask only before what can't be undone

- Add a setting beside Auto mode, **Ask before what can't be undone** (Settings → Safety, or `regent auto careful on`). Regent clicks, types and scrolls on the screen without a card, and shows one before it sends, deletes, pays, types a password, closes unsaved work or runs a harmful command. It is off until you turn it on, so nothing changes by itself.
- Work with Auto mode on or off. With it on, harmful terminal commands and deleted files get a card as well. When nobody answers, or no card can be shown, it isn't done.
- Ask Windows for the name of the button at that spot, not a model: no picture, no cost. When the model asks for "Next" and the button found there says "Send", Regent stops and asks.
- Keep the password off the card, and go back to the window Regent was working in after you answer.
- Never ask less of a turn that comes from outside: requests from chat platforms still ask about every screen action unless Auto mode is on.
- Only the owner can change the setting; Regent can't turn it off by itself. English button names only for now, and a button that says nothing ("OK", an icon without a name) isn't recognised.

## 2026-12-22 — A Max effort level

- Add **Max** above XHigh, for the hardest questions: on the slider in Chat, Create and Settings, and as `regent model effort max`. The beam now fills the whole line at Max and stops one step short at XHigh.
- Send it only to models that have it: GPT-5.6 and later, Claude 4.6 and later, and GLM 5.3 Flash on NVIDIA. Other models with an effort control get the highest level they have, so picking Max never causes an error. OpenRouter picks the nearest level itself.
- Max thinks longest, so answers take longer and cost more. Default is still the model's own level.

## 2026-12-22 — Take the mouse, then say "go on"

- Ask instead of giving up. When the user clicks, scrolls or types while Regent is working on the screen, Regent lets go at once, as before. Now a card says "Paused while you use the computer." with **Go on** and **Stop**, in Butler, Regent anywhere, Chat and the terminal. It can be tapped or answered out loud. Before, the task ended there and had to be asked for again.
- Notice it between two actions too. Regent only watched while an action was running, so a mail opened in the pause between two of them could get the next words typed into it.
- Look again before going on. Regent goes back to the window it was working in, reads the screen and plans the rest from that. What was half done is not done twice.
- Not every click is a takeover: the one that answers a card, or that asks the next question, pauses nothing. Moving the mouse still doesn't either.

## 2026-12-22 — Several steps from one request

- Let the model send a whole list of screen actions in one answer, such as click a field, type, click the next, type, press Enter. It is now asked to. Before, it sent one, waited for the picture to be read, and was asked again.
- Read the screen once, after the last action, instead of after every one. Between two actions Regent only waits until the window holds still for 150 ms, 1 second at most, and not at all after typing.
- Stop the list at the first surprise. When an action fails, or the user takes the mouse, the rest is not done: the next words would have gone into the wrong field. The same holds when an app fails to open.
- Never carry on in a window the list wasn't planned for. If another window comes to the front between two actions, or the answer has just opened an app or a page, nothing more is typed or clicked. The model gets a fresh reading of the screen with the refusal, so it can plan the rest straight away.

## 2026-12-22 — "Scroll down" happens at once

- Do short spoken commands without asking a model. In Butler and Regent anywhere, "scroll down", "page up", "go to the top" and "undo" act on the window in front, and "next tab", "go back", "reload" and "zoom in" on a browser. The answer is a line of text ("Scrolled down."), with no voice. The [quick start](../QUICKSTART.md) has the list.
- Act only on the whole phrase, in English. "How do I scroll down?" and "scroll down to the comments" still go to the model. So do "undo", "go back" and "zoom in" right after Regent did or showed something, because they may be about that.
- Never skip a question. This works only where Auto mode is on; with it off, the model gets the words and the card shows as before. Regent's own windows are left alone, and touching the mouse or keyboard still stops the action.
- Remember it like any other request, so "what did you just do?" has an answer.
- Scroll, type and press keys without waiting for Regent's cursor to fly there first (180 ms). Clicks and drags still wait for it.

## 2026-12-22 — A fresh copy of the project builds again

- Make the folder the speech library copies its files into. Since the move to Rust 1.100.1, cargo no longer creates `target/debug/deps`, so in a fresh build folder the voice server could not be built and the editor marked 14 good files red ("can't find crate for `regent_tools`"). The release builds now create it, and the developer guide has the one command for a local copy.

## 2026-12-22 — The local voice starts sooner

- Speak the first words about a quarter sooner. Kokoro, the voice that runs on this computer, held the last sound of every phrase for half a second of near silence, and did one step on a single core. Both are fixed in the model's graph; its weights and its sound are the same. In 16 answers on the test PC the first piece took 670 ms instead of 909 ms (medians), and speech recognition heard every word.
- The change ships as a 3 KB list of edits, applied once to a copy of the model you already have. Nothing is downloaded. It needs 346 MB of disk; if there is no room, or the model is another one, Regent keeps using the original.

## 2026-12-22 — Regent gets its own mouse cursor

- Leave the user's mouse alone. Regent now has its own cursor: teal, wearing the shades from the app icon, with its name beside it. It flies to the thing, presses, drags, scrolls or types, and fades 6 seconds later. The real mouse is borrowed only for the instant of the click and is put back where it was; a drag borrows it for as long as the drag takes.
- Wait for a hand that is busy. If the user is holding a mouse button, Regent waits up to 3 seconds for them to let go instead of cutting their drag short.
- Click what is under Regent's pill. While the user's mouse rested on the pill, or its typing box was open, the pill's window took every click on that monitor, Regent's own included.
- Use the same cursor for pointing, so there is only ever one Regent on the screen.
- Move the pill off what Regent is showing or using. It could sit on the very word being underlined. It now takes the shortest step aside, and goes back when you next speak. Dragging it yourself wins.
- Give the keyboard back when an app closes. After a question typed to Regent anywhere, closing the app in front handed the keyboard to Regent's invisible overlay: keys went nowhere, Regent refused to type, and Butler could not go full screen. The window underneath now gets it at once.
- Press the right button for left-handed users. With the mouse buttons swapped in Windows, a click by Regent came out as a right-click.

## 2026-12-22 — A quick, exact hand on the screen

- Click, type, scroll and drag straight through Windows. Every one started a PowerShell first: a click took 516 to 1,122 ms and now takes about 1 ms. Double-click, right-click, scrolling and dragging are new, and a drag can name both ends ("the blue card" to "the drop zone"). A stopped action lets go of any key or button it holds.
- Read the words on the screen on this computer, with the text reader built into Windows. Nothing is sent anywhere. When a word, a button's label or a sentence is written in one place, Regent points at it or clicks it there and then, without asking a model. The window in front counts before the ones behind it. Where the words appear more than once, the vision model says which, and the mark still lands on the words themselves.
- Underline a sentence on every line it runs over, close under the letters. It drew one line below the whole block.
- See a shared screen when the image model is too slow. The screen's text now comes back in place of "could not read the screen". With sharing off, Regent is told not to look another way. That is why sharing seemed reversed: with it on, the slow model failed four times out of four; with it off, Regent answered from the window titles.
- Open a picture, video or model small again after it was closed in full screen.

## 2026-12-22 — The microphone and camera you choose, a second look at pictures, and full screen

- Open the microphone and camera chosen in Settings. The App asked for them as a preference, and its browser engine ignored that and opened the first device every time. The choice was saved and did nothing. It now asks for exactly that device in Chat, Butler and Regent anywhere, and uses the system's default only while the chosen one is unplugged.
- Switch a camera that is already on when another is chosen, in either window. With "Automatic", pass over phone and virtual cameras such as Iriun, which send black until their app is connected.
- Start a Butler call without waiting for the camera. A camera that was left on joins a moment later.
- Read the screen when the image model is slow. On a call, a second model joins after 2 seconds and the first good answer counts. It is the model the call already runs on. If it was the faster one, both are asked at once next time. In the test App, with an image model that never answers, a read took 4.3 s the first time and 2.2 to 2.5 s after that; before, it failed. Turning off "try your other models automatically" turns this off too. Pointing keeps its own model.
- Follow Auto mode on calls. Voice calls showed a permission card for every tool even with Auto mode on. The switch now counts in Butler and Regent anywhere, at once and in the middle of a call. With it on, a call also runs commands and deletes without asking. `REGENT_VOICE_AUTO_APPROVE=0` keeps the cards on calls.
- Add full screen to pictures, videos and 3D models in both windows. × and Esc leave full screen first; × again closes the card. Regent anywhere fills its own window instead of asking the browser, which refuses full screen to a window that never takes the keyboard.
- Clear Sketchfab's own bar, buttons and × off 3D models. The ones circled in the owner's screenshot stopped the viewer or opened menus. The card's bar now names the model's author and links to its page.

## 2026-12-22 — Pictures and videos are back, a growing answer bubble, and Jev on calls

- Show pictures, GIFs, YouTube videos and 3D models in calls again. The model had no reliable way to ask for one, so nothing appeared. A new `show_media` tool finds the item and opens it in the same step as the spoken answer. Pictures and GIFs come from Wikipedia, 3D models from Sketchfab, with no key. A search that is refused or busy is retried once and reported as an error, never as "no such picture".
- Redesign the pop-ups. In Butler the newest item takes the stage beside the conversation, earlier ones line up as thumbnails, and each can be moved, resized and closed. Regent anywhere shows one card under the answer. This changes the call protocol to 11, so the App and the voice server must be updated together.
- Keep a place at the zoom that fits it. The map opened close up, then jumped out to the whole border of the city, or waited for its pictures and jumped out after them. It now starts a little wide and only moves in. "Rizal Park in Manila" opens the one in Manila, not a street of that name in the next city.
- Type Regent anywhere's answer in as it is spoken. The bubble widens with the caret and opens line by line, the words already there never move, and with reduced motion the text appears at once. Long answers now scroll to the newest words; before, the end was never shown.
- Hold the pill still. It keeps its top-left corner while an answer grows, slides in from the edge of the screen instead of flipping to the other side, and never covers the pointer.
- Let Jev act when it is on. It is asked beside the first model call. If it names a tool group that isn't loaded before the model has said a word, Regent loads it and starts that call over. Regent never waits for Jev. Set Off, Watch or On and "Use it on calls" in Settings → Gatekeeper (Jev), or with `regent gatekeeper on|shadow|off` and `regent gatekeeper calls on|off`. It stays off by default. See [ADR-047](../adr/ADR-047-gatekeeper-decision-layer.md).
- Sort Settings → API Keys by what Regent needs first: language models, vision, speech, search, then the rest. Saved keys come first in each group.
- Move the App window from the top bar of Butler Mode. Butler covers the title bar, so there was nothing left to drag.
- Say "Not reported" in Butler's Insights when the model never says how many tokens it used. It showed 0 with a warning, which looked like a fault.
- Find the video on the first ask. YouTube sometimes sends its search page without the results, and Regent said there was no such video. It now asks once more, and if that fails too it says the lookup failed.

## 2026-12-22 — A calmer input bar and an effort slider

- Take the word "Effort" and its dropdown out of the front of the Chat bar. The model's pill beside Send now shows the effort too, and only when it isn't Default.
- The pill opens a card with the level's name, the model (which opens the model list), a Default button and a slim line for Low, Medium, High and XHigh. The thumb is Regent. Behind it a water jet shoots to the right and splashes against the thumb, wider and quicker as the effort rises. At XHigh the water turns into a beam of energy. It follows the pointer, takes arrow keys, and holds still under reduced motion.
- Add XHigh to the App and to `regent model effort`. A model that doesn't have it gets High.
- Keep a small effort button in the bar when a long message moves the other controls out, and open cards above the bar so they never cover the text. Create has the same slider. Settings → Model keeps the dropdown.
- Show the password Eye in dark mode. The browser draws it, and it drew it for a light page. The same fix covers number arrows and dropdown lists.

## 2026-12-22 — Faster, more accurate listening and call fixes

- Hear English on this computer with NVIDIA's Parakeet instead of Whisper small. On 400 real recordings it got 1.7% of words wrong against 4.3%, and a sentence takes about 0.26 s instead of 1.07 s. Whisper keeps every other language and rechecks any turn Parakeet returns empty. See [ADR-049](../adr/ADR-049-parakeet-hears-english-on-this-computer.md).
- Fit it to the computer. Parakeet downloads once behind the first English turn while Whisper keeps listening. It stays out under 12 GB of memory or 3 GB of free disk, when downloads are off, when the file's checksum is wrong, and after two failed loads. Choose Automatic or Whisper only in Settings → Voice or with `regent voice stt set whisper --model <auto|whisper>`.
- Hear long recordings to the end. Whisper dropped everything after the first 30 seconds of a Chat dictation. Long audio is now cut in its pauses.
- Butler no longer shows a dead permission card after its turn ends, and keeps its answer when Everywhere borrows the microphone.
- Answer the first question out loud. In the first seconds after start-up the voice was still loading, and a question asked then came back as text with a red error. It now waits for the voice. During a first download it says so instead.
- End the turn when no agent is connected. Regent said so, then kept the call busy with "let me check" until it timed out.
- Start speaking sooner. The computer's own voice made a whole sentence before its first word was heard. It now makes the opening up to the first natural pause, such as "Paris," in "Paris — it's been France's capital…", and each later piece may be longer, so the rest follows without a gap. With four typical answers on a fast local model, the first sound came after 1.6 s instead of 3.2 s (median), and the pause after a one-word answer fell from 1.2–1.4 s to about 0.4 s.
- Keep a question that is spoken while an answer is ending. Butler and Regent anywhere noticed it, then dropped it with the finished turn, or heard only its second half.
- Accept a question that repeats the answer's words. "What is the capital of France?" over "Paris is the capital of France" was taken for Regent's own echo.
- Read permission cards aloud in short pieces, so the other window doesn't wait for a whole card. The App no longer starts two voice servers at launch.
- Let image recognition use a local model server, such as Ollama or LM Studio, without a key.
- Halve the silence Whisper encodes after each turn.
- Save the owner's question about talking to other people while Regent is open.

## 2026-12-22 — Claude Opus continuation and installed verification

- Added the full handoff, a copy-ready prompt and the updated task list. Recorded the installed package hashes, verification commands, screen and permission incidents, timing misses and remaining work.

## 2026-12-22 — Everywhere typing, device checks, simultaneous calls and action approvals

- Let Everywhere type and send with no microphone. Take keyboard focus when the input is mounted and release it on exit. Show camera status, microphone and camera tests and the opt-in Jev settings link.
- Wait for the first screen permission response before sending an early turn. Bound voice image analysis to six seconds. Verify possible interruptions through recognition alone before replacing the current answer.
- Give each voice call its own engine event queue. Ask on a visible permission card in both default and manual voice modes. Unanswered action confirmations expire after 30 seconds. Preserve general questionnaires and deny changes where no card can show.
- Start the voice engine in its own artifacts directory. Honor explicit workspace file requests, route app launches to control_app, and keep file access and desktop consent boundaries intact.
- Desktop passed 913 tests, the session manager passed 51, and the voice server passed 155. The offline timing replay still missed the 350 ms target on all 12 turns.

## 2026-12-21 — Reasoning effort and vision settings

- Chat and Create now share an interactive effort selector with Settings → Model and `regent model effort [default|low|medium|high]`. Default preserves model behavior. Save changes in order and read the latest setting for each agent request.
- Translate explicit selections for supported OpenAI, OpenRouter, NVIDIA GLM and Claude requests. Keep unsupported endpoints unchanged. Show image recognition and pointing settings on the Model page.
- Verified rapid changes, provider payloads, CLI persistence across restarts and invalid values. Desktop and CLI type checks passed, along with 912 desktop, 447 CLI and 62 provider tests.

## 2026-12-21 — Keep voice calls responsive during screen analysis

- Give read-only screenshots and pointing in Everywhere and Butler six seconds across capture and analysis. Cancel when sharing stops, suppress immediate retries for eight seconds per call and report only the foreground app when a screenshot times out. Approvals and desktop edits keep their existing behavior.
- Ask NVIDIA GLM-5.3-Flash for low reasoning effort on image reads. Other NVIDIA models and other providers keep their existing options.
- Tested the reported 62-second wait with a simulated clock, late results after revocation, call isolation, cancellation and successful reads. The tools suite passed 613 tests with 10 ignored.

## 2026-12-21 — Butler and Everywhere response timing

- Set a 200 ms preferred start and a 350 ms upper target for Butler and Everywhere.
  Check the final waveform for a clean pause, retain short-phrase safeguards
  and log estimated playback latency without recording words.
- Stream Cartesia audio, start eligible local replies by phrase and skip remote
  filler requests. Keep live calls out of speculative local transcription.
- See the Windows results and
  completed and remaining tasks.

## 2026-12-21 — Live AI for Everywhere and Butler

- Add opt-in speech-to-speech turns for Everywhere and Butler with 12 model
  choices in Voice, shared credentials in API Keys, and CLI and terminal setup.
- Keep the current voice route by default. Isolate session history and captions,
  require explicit cloud consent, and offer a connection check without audio.
- Align the desktop, voice server and CLI on protocol 10. See the
  [guide](../others/live-voice.md) and Windows checks
  for limitations, measured latency and pending account tests.

## 2026-12-20 — Windows checks and live voice backlog

- Record the 20261220e installation, measured reopen and export behavior,
  latency misses, test scope and remaining work.
- Queue a shared Live AI catalog for Voice, API Keys, CLI and setup, with
  explicit coverage for both Everywhere and Butler.

## 2026-12-20 — Windows close and immediate reopen

- Dropping the last pipe writer delivers EOF even when Windows reports
  asynchronous shutdown complete without closing its handle. Keep the engine's
  existing allowance for flushing learning and reject writes after closure.
- Stop the activation listener when the main window is destroyed. Preserve
  the active job confirmation and allow a new launch while shutdown finishes.
- The real child test timed out before this change. It now passes, along with
  all other native desktop tests.

## 2026-12-20 — Terminal command safeguards

- Reject /approve and /deny when they contain extra text, including another
  command on a second line. Add /btw to help and the welcome list.
- Type checking and formatting passed. The terminal suite passed 444 tests
  with 19 skipped.

## 2026-12-20 — Create project management, sound and rendering

- Archive, restore or confirm removal of a project. Guard owner operations
  and protect exports from deletion while the renderer holds a project.
- Accept pasted and selected image and video references. Ask for sound in new
  motion projects by default and play validated project mixes in the preview.
- Report frame progress and remove display pacing from headless rendering.
  Surface asynchronous clock errors. Verify positions across all 60 test frames.

## 2026-12-20 — Side questions and desktop chat commands

- Run /btw in the active session without queueing or interrupting the main turn.
  Surface answers separately and keep them out of saved history.
- Handle /stop, /new, /clear, /approve and /deny in Desktop before submission.
  Only accept standalone approval commands on the current pending action.
- Verify desktop and terminal behavior and exercise idle and simultaneous
  session.aside requests with a local provider fixture.

## 2026-12-20 — Concurrent voice sessions and faster local listening

- Keep Everywhere available while Butler is open. Hand off microphone ownership,
  preserve manual mute and isolate camera frames and screen-sharing grants by call.
- Require protocol 9 across Desktop, CLI and the voice server. Ignore stale
  sessions, bound early local recognition to matching audio and fall back when
  a short NVIDIA request stalls with a local recognizer available.
- Verified native, frontend and server tests plus local synthetic calls.
  Physical device behavior and the 1.5 second playback target remain open.

## 2026-12-20 — Windows command comparison and queued blind evaluation

- Record the matched Regent VM and Hermes local executor timings, controls, failure checks and limits. Distinguish measured shell behavior from other backends and full agent runs.
- Queue a 25-criterion blinded comparison with safety gates, hidden acceptance checks and repeatable evaluation rules in the Windows handoff.

## 2026-12-20 — Private Windows VM temporary storage

- Keep direct kernel and initramfs verification. Replace the writable host temp share with a dynamic 512 MiB VHDX for each session and keep the routed workspace read-only.
- Record disk ownership before creation, block renames during startup, and check file identity at restart and deletion. Recover abandoned grants and refuse substituted files.
- Explain scratch lifetime and removal in the CLI and Safety settings. Exercise crash recovery, cross-session isolation and cold and warm execution in the Windows VM tests.

## 2026-12-20 — Native Windows toolchain diagnostics

- Report project discovery, direct compiler metadata, single-job check and build failures when the opt-in offline Cargo probe fails. Rust discovery and Git Bash isolation passed. The native Cargo build still fails with Windows error 5. Production token permissions are unchanged.

## 2026-12-20 — Windows VM session routing and owner controls

- Add owner-confirmed offline VM setup and removal to Safety and the CLI. Keep read-only workspaces, isolated scratch, the domain proxy, and strict refusal for chats without a usable guest.
- Correct the App bridge method names. Cover boot, reuse, denied paths, missing chat folders, policy changes and removal with real guest and dispatcher checks.
- Tested 19 live Windows HCS cases, the two routing cases, six dispatcher cases, 878 Desktop tests and 441 CLI tests. See the December 20 handoff for skips, deployment and remaining acceptance work.

## 2026-12-19 — Offline Windows VM setup and removal

- Verify both local inputs before staging private copies and publishing the image together. Existing installations and unmanaged images are preserved.
- All 19 live HCS tests passed in isolated profiles. Sandbox unit tests passed 126 with one ignored. No live profile was provisioned.
- Record the Everywhere and Butler response goal and Freefall comparison criteria.

## 2026-12-19 — Verify the Windows VM before boot

- Verify the two local boot images against compiled sizes and SHA-256 values before granting access and after idle stops. Reject redirects and linked files and hold the verified files open until the guest connects.
- The same-length corruption regression failed before this change. Both isolated HCS regressions now pass. The sandbox library passed 125 tests with one ignored.

## 2026-12-19 — MCP catalog and server management

- Search 53 services by name or category and review setup instructions and local product marks. Google Docs is included.
- Inspect, edit, rename, restrict or delete servers from Settings, regent mcp and /mcp. Review the target again after a change. Keep serving in a dedicated terminal.
- Support browser sign-in, native credential storage and masked input. Limit grants to the reviewed profile and target, and keep chat access off by default.
- Document the Windows installation, endpoint and adapter checks, outstanding account setup and earlier dependency advisories.

## 2026-12-19 — Windows VM guest permissions

- Set the initramfs root to mode 0755. Verify ownership, allowed workspace writes and rejected root writes.
- All seven image checks and 15 temporary HCS tests passed. Production VM routing remains disabled.

## 2026-12-19 — Shared gateway contract

- Keep one platform definition under `src/shared/contracts` for Desktop and the CLI. CLI type checking, lint, 452 tests and the Desktop messaging test passed.

## 2026-12-19 — Windows verification and handoff

- Document the sandbox tiers, guest status, installed builds and outstanding acceptance checks.

## 2026-12-19 — Cargo 1.100 compatibility

- Stop the optional ONNX copier from assuming Cargo's old build directory
  layout. Preserve static linking and the voice server's separate libraries.
- Drop two unused manifest entries. The locked workspace check passed
  without warnings on Rust 1.100.1.

## 2026-12-19 — VM status in the CLI

- Add `regent sandbox vm status`. It requests the selected profile's
  tier decisions without printing proxy history or changing any settings.
  On Windows, it explains the kernel and initrd files.
- Passed all eight sandbox CLI tests, type checking and lint.

## 2026-12-19 — Linux guest for Windows HCS

- Build a static Linux init process with separate command groups, a bounded
  output budget and a loopback proxy relay. Use the same command filter for
  the native Linux bridge and the guest. A slow connection closes independently.
- Check guest linkage in CI and in the offline builder. Strengthen the Windows
  VM probes for unprivileged identity and root-directory write denial.
- Passed 123 sandbox tests and four guest tests. Both Linux programs built and
  passed Clippy. The live HCS tests
  require an approved image. The VM is still unavailable in production.

## 2026-12-19 — VM transport and offline test images

- Deny AF_VSOCK in the command filter on Linux. Retain ordinary IP sockets
  inside the network namespace. The new regression failed before the change.
- Assemble a local test initrd from pinned Alpine data, a checked guest and
  a checked local kernel. Reject malformed inputs and existing output.
  This helper does not download files, install the image or start a VM.
- Passed 123 sandbox tests on Windows with one ignored. Linux musl and
  Apple Silicon cross-checks passed. The live Windows VM suite only compiled.

## 2026-12-19 — Rust and release checks

- Pin Rust 1.100.1 for development. Keep the minimum supported version at 1.96.0.
- Verify call protocol 8 in release manifests. The server and client versions
  agree. All 17 offline Python tests passed, including the VM image fixtures.

## 2026-12-19 — Desktop, CLI and messaging

- Added sandbox status, domain and connector controls to Desktop and the CLI.
  Added masked setup for 18 platforms and documented local checks in the
  gateway audit. Removed a credential
  from the tracked Telegram setup example. Existing copies need separate revocation.
- Close the process when the main window is destroyed. Bound audio resume,
  add a per-popup camera switch and let the owner defer loading voice models.
- Recorded verification of the December 18 installation in its handoff.

## 2026-12-19 — MCP, gateway and voice engine

- Discover and call custom stdio and HTTP connectors. Check the reviewed server
  before launch, recheck permissions while running and keep chat access off by default.
- Require verifier fields for inbound Jira and Azure DevOps webhooks. Retain
  delivery-only support and load only the documented gateway configuration fields.
- Wait for authorized screen reads on explicit screen questions. Isolate camera
  frames by voice session and require live camera sharing in that session.

## 2026-12-19 — Windows sandbox

- Resolve both VM share roots before granting access, reject redirected protected
  folders and coordinate cleanup with boot, active commands and idle shutdown.
- Correct native limits and refuse unavailable tiers. The Windows VM test target
  compiled. Live isolation and speed still need the guest image and acceptance tests.

## 2026-12-18 — Regent build review

See the verification and installation notes
for measured response times, the Windows release and open checks.

- Added a Codex guide and aligned Claude and Codex on Matt Pocock's skills.
- Fixed mixed folder pastes, incomplete-read warnings, folder limits, fresh
  attachment access and duplicate folder staging.
- Kept the initial tool catalog within budget and grouped sound search with media.
- Added a ten-minute cooldown for a provider key that runs out of credit and a
  chat and voice notice when another model answers.
- Sound setup repairs missing clips and restores the previous pack if a swap fails.
- Bounded Create preview reads and corrected range handling and HEAD responses.
- Serialized Windows sandbox desktop setup and made path tests portable.
- Connected the sandbox status and control commands, Git operations and native
  OS selection. Linux builds include the bridge and reject writable helpers.
- Preserved replies in the Everywhere popup when background sound follows a
  held question. Show voice failures and mic silence, finish partial streams
  and recover from suspended audio playback.
- A second Windows launch requests the existing window before starting an engine.
- Screen analysis now runs while the owner speaks. The next turn waits at most
  350 ms for an unfinished look. Quick results still precede the answer.
- A ready sentence takes priority over a filler. Hosted speech reuses its HTTP
  connection pool. Text replies stay readable if speech is unavailable.
- Skip voice metadata lookups when the selected voice works. Local Kokoro
  uses up to six CPU threads to shorten the wait for speech.
- Screen settling includes capture time. Cancelled computer actions clean up
  their own scripts even when stopped during file creation.

## 0.2.0 - 2026-11-07 - Keys stay home, and what you paste shows up

Everything below this heading, down to 0.1.6, ships in 0.2.0. Read
[before you upgrade](2026-11-07-v0.2.0.md#before-you-upgrade) first: `kind: openai`
now means api.openai.com, and keys stored under a shared name need one click to move.

### 2026-11-07: Six root-cause fixes, 17 bundled skills, keys only go to their own host

- Computer use waits for the window in front to settle, then looks, in the same call;
  a named click finds its target as the screen is at click time. 20/20 live clicks read
  back the screen they produced.
- Pasted images preview at once at their real shape; server previews have fixed decode
  limits; two `image.png` files never swap pictures.
- `memory` and `update_persona` calls carry their payload; empty or invisible text never
  wipes a section; chat platforms can't write your profile; new `read_persona`.
- A key is sent only to the host it was issued for (`regent setup`, the App, the gateway).
- Butler has a camera on/off button (off at first) and catches black frames.
- 17 new bundled skills (superpowers family, taste, security-audit, REA), the upstream
  code-reviewer, a Jev gate for `using-superpowers`, and `setup_rea`.
- SupportGuard is gone from the repo (owner call).
- Details: [v0.2.0](2026-11-07-v0.2.0.md).

### 2026-12-16: Models: every provider's list brought up to date

- Each provider's model picker now offers its newest models, checked against the provider's own
  live listing or model docs (2026-12-16). Among them: Claude Fable 5.2, Opus, Sonnet and Haiku
  5.5; GPT-6.1 to 6.3; Gemini 4 (Neon, Hydrogen, Carbon, Argon); Grok 4.7; GLM-5.4; Qwen 4;
  MiniMax M4; Kimi K3.1 Pro; DeepSeek V4.1; Mistral Large 4; Muse Ember; Command A Plus.
- Ids a provider no longer serves were dropped: 13 on OpenRouter, most of the NVIDIA, Together,
  Fireworks, SambaNova and Cerebras lists, and retired Ollama cloud tags.
- New families get their real context windows (Haiku 5.5 is 1M, not the 200k Haiku floor;
  GLM-5.4, Grok 4.7 and Mistral Large 4 are no longer undersized; Command A Plus is held to its
  128k). OpenRouter, NVIDIA and the hosting providers' lists moved to `model_lists_hosted.rs`.
- Unchanged because they are rolling aliases or unverifiable without a key: DeepSeek
  (`deepseek-chat`/`deepseek-reasoner`), Perplexity, GitHub Models.

### 2026-12-16: Voice: calls, the camera and Regent anywhere work against an older voice server again

- Butler's calls failed with "missing or wrong call token", the camera with them, and Regent
  anywhere said the voice engine wasn't running, while the status bar said voice ready. The App
  reads the call token from `voice-call.token` since 2026-11-24, but an older voice server
  (still installed, and reused because one was already running) never writes that file, and it
  still reported the same call protocol, so the App treated it as current.
- The call protocol is now 8 on every side (voice server, App, CLI, engine facts): an older
  server is seen as stale and replaced instead of reused.

### 2026-12-16: Engine: board agents keep the values layer

- Agents working the task board, and the board's reviewer, now carry the always-on values layer
  (the constitution) after their own instructions, the same section a chat's prompt opens its
  persona with. Before, a named agent's own prompt (or the board's one-line default) was all
  they got.

### 2026-12-16: Desktop: an agent map in the chat box

- While a chat has background agents working for it, the chat box shows a chip ("3 agents",
  their characters overlapping). It springs open an agent map, after Claude Code's: the main
  agent (its model, working or waiting for you), then each background agent in a tree with its
  living character, what it did last, how long it has run and how many steps it has taken.
- A click opens one agent: its state, last step, View work (its transcript) and Stop agent.

### 2026-12-16: Agents: hand a task to a named agent from chat

- Asked to "use this agent", a chat model had no way to give a card to a named agent: the
  `kanban` tool had no assignee, its `assign` failed as an unknown action, and the model did the
  work itself. `create` now takes an `assignee`, and `assign` (id, assignee) hands a waiting task
  over; that agent's board worker then picks it up. A name that isn't an agent is refused with
  the real names, before any card is made.
- A date test that failed every December ("later this year" wrapped to January) now uses
  tomorrow's date thirty years ago.

### 2026-12-15: Desktop: a bigger, sharper app icon

- The icon's avatar is drawn about 25% bigger in its tile (head, neck and collar instead of head
  and shoulders), so the face and shades read at taskbar size.
- Every size is shrunk straight from a 4K render of the vector master, and sizes up to 64 px get
  a light sharpening pass (colour only, so the tile's edge never halos). `icon.ico` keeps 32 px
  first and all 19 sizes for 100-300% scaling; Android and iOS icons are regenerated to match.

### 2026-12-15: Desktop: everything pops like the agent popover

- Settings, Skills, dialogs, the command palette and every menu now spring open like the agent
  Look popover (from half size, a 4% overshoot), out of whatever opened them: Settings grows out of
  the gear you pressed, a menu out of its button. Settings and Skills shrink back when closed.
  Side panels and pages use the same spring for their slide and rise.

### 2026-12-15: Desktop: the agents come alive

- Agent characters in the Look popover, the status bar's agents popover, the agents list and the
  drawing preview breathe and blink on their own clocks (never in step), and hop with a squash
  and stretch and a blink when you hover them. Still under reduced motion.

### 2026-12-15: Desktop: ScreenForge's pop-up motion, and shades that duck behind the chat box

- Every pop-up moves like ScreenForge's (read from its source): dialogs fade and scale from 0.96
  (200ms in, 150ms out) over a fading backdrop; popovers spring out of their trigger's corner from
  half size (its spring, sampled into a CSS curve); menus fade and scale from 0.95 out of their
  control; the right-click menu's highlight glides between items. Popovers, the status-bar
  popovers and the right-click menu now animate out too, instead of vanishing.
- Side panels slide in from their edge, and routes and Settings sections arrive like pages. Every
  transition in the App uses ScreenForge's curve. Reduced motion keeps only the fades.
- The shades on the chat box stand behind its top edge on an empty chat. When the conversation
  starts they crouch, hop and dive behind the box, out of the way; a new chat brings them back
  with a peek over the edge, a glance each way and a pop.

### 2026-12-15: Desktop: Regent's household, your own drawings, a quieter pill

- The agents' characters are now Regent's own household instead of shapes close to OpenAI's dots:
  twelve bodies (cloche, teacup, teapot, crown, rook, key, hourglass, lantern, shield, gem, orb,
  potion), eight colours and eight faces, including a monocle and a butler's mustache.
- Draw your own: a 14 x 14 grid with a body brush, a face brush and an eraser (mouse or arrow keys
  and Space). Drawings join the character choices for every agent, and can be edited or deleted.
- The Look is one row in the agent editor that opens a compact popover (Apple review: it was a
  page-tall panel), and it now shows while creating an agent too; the picks are kept when it saves.
- The Regent anywhere pill is quieter: 13px type, 36px tall, a 28px stop button, smaller shades.

### 2026-12-15: Desktop: every agent has a character

- Each agent gets a character, like OpenAI's dots in Regent's pixel glass: a body in one of six
  shapes of different sizes, one of seven colours and one of five faces (shades, round glasses,
  eyes, visor, sleepy). An agent's look comes from its name until you pick one.
- Settings → Agents shows each agent's character beside its name, and a Look picker (colour,
  shape, face) with the agent standing large beside it. Picks apply at once and are kept on this
  computer, so they work with any engine.
- The status bar shows the first agents' characters beside the count, and its popover shows
  every agent's character and name.

### 2026-12-15: Desktop: Regent's shades, everywhere

- Regent anywhere (Ctrl + Alt) is redesigned after OpenAI's Skydive: a dark capsule that names
  the state or holds your question, four bars while the mic is open (they replace the red dot),
  and a white stop button (it replaces "esc"; Esc still works). You type in the pill itself.
  Captions, questions and errors sit in a bubble below; a drawing in a solid card below that.
- Regent's character is now its sunglasses: pixel art drawn as one piece of black glass that
  floats, with a glare that sweeps across (`shared/ui/shades`). They sit on the pill and on the
  chat box's top edge. The old pixel face sprite is gone.
- The startup screen: the shades bounce in, then peek, with pixel eyes looking over the frame.
  The longer Regent takes to start, the quicker they peek; they hop out when it answers.
- The home wordmark keeps its teal and gains the same glare every six seconds, plus a soft light
  that follows the pointer.
- The loader is the word "Working" with the glare running through it, in place of three dots.
- Everything holds still under reduced motion. Spec:
  2026-12-15 design.

### 2026-12-15: Docs: reusable design system

- New `docs/design-system.md`, written from the App's code: colour tokens (light and dark), themes,
  type, spacing, radius, elevation, layers, motion, focus, icons, the `shared/ui` components,
  patterns, brand, voice, an accessibility checklist, how to reuse it in another app, and known gaps.

### 2026-12-15: Desktop: black and white app icon

- The App's icon is now the black and white avatar on a dark rounded tile, with a thin white
  edge so the hair stands out on dark taskbars.
- `src-tauri/app-icon.png` and every file in `src-tauri/icons` changed, keeping the same names
  and sizes: desktop PNGs, Windows Square tiles, `icon.ico`, `icon.icns`, Android and iOS.
- `build.rs` already re-embeds changed icons, so the next build shows the new icon on the exe.
- The masters (SVG, 8K PSD, 4K PNG) and two other icon styles are in `assets/branding/App Icon`.
  They are not committed. `assets/logo/MAIN/icon.png` and the Installer's icons are unchanged.
- Fixed a pixelated taskbar icon. Tauri builds the window icon from the first image in `icon.ico`,
  and that file listed 16 px first, so Windows stretched a 16 px picture. `icon.ico` now lists
  32 px first (as `tauri icon` does) and carries every size Windows asks for from 100% to 300%.
- New `window_icon.rs`: the main window loads the exe's own icon at its display's exact size
  (32 px and 16 px times the scale), at start and when it moves to a display with another scale,
  as native Windows apps do. No new dependencies.
- `window_icon.rs` review follow-up: every `unsafe` call says why it is sound, and a test reads
  `icon.ico` itself, checking that 32 px comes first and that every size from 100% to 300% is there.

### 2026-11-28: Create: clips, cut-outs and sound

- Clips come in by path (`from`) through the `read_file` jail and become frame-exact
  proxies; `<video data-from data-rate>`; any library's timeline; seeded `Math.random`;
  Archivo in the kit.
- Soundtracks get in-points, fades, loops, ducking and one -14 LUFS master; a page can
  make its own sound (`window.__regentSound`, offline, up to 120 s).
- `edit_video`: transitions, ranges, green screen, colour, ducking, loudness, and
  `matte` cut-outs on a local MODNet model (`setup_matting`, on approval).
- A CC0 sound pack (`find_sounds`, `setup_sounds`; release asset still to upload).
- The preview seeks big clips by byte range and plays the soundtrack; MP4 H.265 export row.
- Details: [v0.2.0](2026-11-07-v0.2.0.md#create).

### 2026-11-09: Create: `/create` on every surface

- `/create <brief>` expands the same way in Desktop, the CLI, chat platforms and
  webhooks; `/learn` and `/init` now also work from chat platforms. Details:
  [v0.2.0](2026-11-07-v0.2.0.md#create).

### 2026-11-09: Video: render, edit and export

- `render_video` makes a frame-exact, ffprobe-verified MP4 (up to 4K60), transparent
  MOV or WebM, GIF or PNG sequence from an HTML composition, with the page's network
  locked down; `edit_video` makes typed edits; `setup_ffmpeg` fetches ffmpeg on approval.
  A 10 s 4K60 MP4 renders in 91 s. Details: [v0.2.0](2026-11-07-v0.2.0.md#video).

### 2026-10-23: Spec for bug fixes, default skills, video, Create, Protocol Intro

- Spec approved 2026-10-24. Details: SPEC.md.

### 2026-10-21: Chat file drops and pasted images

- Added native file drops and image paste to the chat attachment flow.
- Kept all file extensions, the 20 MB cap, and plain-text paste support.
- Details: [chat attachments](2026-10-21-chat-attachments.md).

### 2026-10-21: Questions and live agent updates

- Fixed plain-question answers and resumed-chat card support; agent CRUD now
  refreshes App lists and counts across CLI/App processes while preserving edits.
- Preserved routed vision credentials and split affected oversized source files.
- Details: [question and agent sync](2026-10-21-question-and-agent-sync.md).

### Security

- **The agent could rewrite the settings that guard it.** Its built-in `regent`
  tool forwarded almost every deacon command, in every session, including chat
  platforms whose messages come from outside users. A test confirmed that a
  message could get the agent to set `tools.hook_tool_start`. That is a shell
  command the deacon runs on every tool call, with no approval, even where
  `terminal` is refused. The same path could switch on `tools.auto_approve`,
  point a provider at another server, answer an approval question, or save keys
  through the App's key surface. Now:
  - Every command is classified, and anything unclassified is refused
    (ADR-048).
  - In a chat-platform session, the agent can only read status.
  - Hooks, guards, endpoints and the HTTP ingress are owner-only however the
    edit is shaped. The agent tells you the `regent config set` command to run
    instead.
  - `config.get` hides the HTTP token from the agent.
  - The agent's terminal now asks you before reaching the same settings
    another way: running `regent-deacon` at all (a bare deacon takes commands
    on its input as you), `regent config|keys …` run through another shell, or
    reading or writing `~/.regent/config.yaml` or `.env`.
- **No tool reads or writes Regent's own keys, settings or state.** A session
  started in your home folder had `~/.regent/.env` inside its own workspace, so
  `read_file` could put every key in the conversation and `write_file` could
  switch on auto-approve in `config.yaml`. Every tool now refuses `.env`,
  `config.yaml` and `state.db` in the Regent home, however the path is spelled.
  Skills and artifacts there work as before.
- **Unattended board work is yours to switch on.** The agent could turn on
  `board.enabled`, and board workers then acted with no one watching and no
  workspace limit. That setting is now owner-only and the workers are jailed
  like every session. Also owner-only now: the per-turn token ceiling, the
  folder speech models load from, and changing a provider's kind or removing
  one (the two edits that got around the key-variable rule).
- **The agent cannot repoint where a credential goes.** Even in your own
  sessions, `manage_keys` no longer changes endpoint URLs (`JIRA_BASE_URL` and
  the like, which decide where that service's token is sent), allowlists, or
  the Gatekeeper keys. The agent tells you the `regent keys set` command to run.
- **An outside sender could teach Regent through its own review.** A
  chat-platform session's memory writes wait for your approval, but the
  background review of that same session saved straight to memory, and skills
  (which every later prompt sees) could be created, changed or archived from
  such a session with no check at all. Both now follow the session: review
  memory waits for approval, and skills cannot be changed from there.
- **Computer use ignored you on one of its two backends.** The pause when you
  touch the keyboard or mouse, and the refusal to type into Regent's own
  window, only wrapped the PowerShell backend. The CUA backend, used whenever
  `cua-driver` is installed, had neither. Both now apply to every backend.
- **Throwing away work now asks first.** `git reset --hard`, `git clean -f`,
  `git checkout -- …`, `git restore`, `git push -f`, `git branch -D`,
  `git stash drop|clear`, `sudo`, `runas` and recursive `chmod`/`chown` go to the
  approval prompt. Everyday git (`checkout -b`, `push -u`, `restore --staged`)
  does not.
- **Secrets in tool output are masked before the model sees them.** Shell
  output, web pages and API replies mask values of `PASSWORD=`, `*_TOKEN=` and
  the like, known key shapes, and Regent's own keys. Files you read are shown
  as they are, because the agent edits from them, and no write ever puts a
  masked `***` back over a real value.
- **The agent can no longer reach Regent's own home.** Except for
  `artifacts/`, `attachments/` and `logs/`, every Regent home (and every
  profile) is off limits to file tools: settings, keys, schedules, skills and
  chat pairings included. Chat-platform sessions and scheduled jobs now stay
  inside their working folder, and deleting sessions, memories or artifacts is
  yours to do. Webhook verification secrets join the owner-only keys.
- **Curly quotes can no longer break out of PowerShell strings.** PowerShell
  ends a single-quoted string at `‘ ’ ‚ ‛` as well as `'`, but Regent only
  escaped `'`. Text typed by `computer_use`, a tab or control name, or a
  `point_at` target containing `’` could close the string and run the rest as
  a command (reproduced). Every literal now goes through one helper that
  escapes all five, including the Installer's install-path quoting.

### Added

- **Maths diagrams beyond geometry.** Regent's maths pictures stopped at
  triangles, slopes and graphs. Now:
  - **Fractions** as bars or circles cut into equal parts, some shaded, side
    by side to compare (2/3 < 3/4) or stacked to add (1/4 + 2/4 = 3/4).
  - **Number lines** with points, hops (-3 + 5 lands on 2) and intervals
    with open or closed ends (x > 2 runs off to infinity).
  - **Worked steps**, one line at a time, lined up on the "=" with each
    move beside it ("subtract 3 from both sides") and the answer in colour.
  The model is also told which picture fits which topic: statistics (bars,
  pies, scatter points, a five-number summary on a number line),
  probability (trees, outcome grids, Venn circles), area models and times
  tables (grids), alongside geometry and graphs.

- **Live diagrams for more school subjects.** Butler, Regent anywhere and
  chat can now draw:
  - **State machines** and **class diagrams**, for programming.
  - **Bar and line charts**, for statistics and measurements.
  - **Grids**: a Punnett square, a truth table, a times table.
  - **Molecules**: atoms joined by single, double or triple bonds, with
    groups such as CH3 or OH written where they sit.
  Figures already covered physics vectors (arrowed lines), motion graphs
  and Venn diagrams; Regent is now told so, with a guide to the right
  picture for biology, physics, chemistry, maths and programming. States
  use the same colours as flowcharts, and charts use the App's blue.

- **Regent can act during a call, once you say so.** In Butler and Regent
  anywhere (Ctrl + Alt), anything that changes something (clicking for you,
  running a command, editing a file) used to be refused outright, since a
  call had no prompt to answer. Now a card asks first: "Regent wants to use
  computer use: …. Allow it?" Tap Allow or Deny, or just say yes or no. Only
  a yes lets it act; no answer is a no. Where no card can be shown, it is
  still refused. The pop-up now shows Regent's questions too, with buttons.
  A spoken answer that only repeats the card's own words is ignored, so
  Regent hearing himself ask can never approve anything.

- **Regent anywhere asks first, and has an off switch.** The first time you
  hold Ctrl + Alt, the pop-up says what happens (Regent hears you while you
  hold the keys and reads your screen to answer) and asks: Allow, or Not
  now. Nothing is recorded before you answer, and the answer is remembered.
  Not now turns Regent anywhere off. Turn it on or off in Settings → Voice →
  Regent anywhere, or with `regent voice anywhere on|off`; from Settings it
  applies at once. Only you can change it, not the agent.
- **A rounder pop-up.** The Regent anywhere pop-up and its drawing card have
  softer, nearly capsule corners; the pixel Regent's tile, the esc key and
  the new buttons follow the same curve.

- **Calls can hear you with a hosted speech-to-text.** Whisper on this
  computer often misheard; Butler and Regent anywhere (Ctrl + Alt) can now
  listen with Groq Whisper, OpenAI, Deepgram Nova, ElevenLabs Scribe,
  Cartesia Ink or Fish Audio instead. Pick it in Settings → Voice → Voice
  input, or with `regent voice stt set groq`. It has the same key slots,
  key picker and "switch keys when one fails" as the call voice, and a test
  button that checks the key with half a second of silence. If the hosted
  one fails, that turn is heard with Whisper. `regent voice keys <provider>`
  now marks which key the voice and the listening each use.
  NVIDIA's speech-to-text waits until its function id can be confirmed.

- **More voices for calls, and more than one key each.** Butler and Regent
  anywhere can now speak with Fish Audio, Deepgram Aura, OpenAI and NVIDIA
  Magpie, besides Kokoro, ElevenLabs and Cartesia. Each has a voice picker and
  a test button in Settings → Voice → Call voice, and in the CLI
  (`regent voice tts set fish --voice <id>`, `regent voice voices fish`).
  - **Several keys per provider.** A provider can hold up to 8 keys
    (`FISH_API_KEY`, `FISH_API_KEY_2`, …), stored with your other API keys and
    only ever shown masked. Add, replace and remove them right in the Call
    voice panel, and pick which one speaks. In the CLI:
    `regent voice keys fish` and `regent voice tts set --slot 2`.
  - **Switching keys when one fails** (on by default). When a key is refused,
    out of credit or rate-limited, the next key speaks that sentence; only
    when every key fails does Kokoro take over. Turn it off in the panel or
    with `regent voice tts set --switch off`.
  - NVIDIA speaks gRPC, so Regent now uses `tonic` for that one connection
    (approved 2026-10-19). OpenAI and NVIDIA reuse the keys you already have
    for their models.

- **The Regent anywhere pop-up is redesigned.** It's one calm surface:
  - The pixel Regent, then a small label naming the state: Listening, Ask a
    follow-up, Thinking, Speaking, or Type your question. The label always
    sits in the same place; before, only "Listening" had one.
  - A red dot and a level meter show only while the mic is open, and the red
    dot means nothing else.
  - An "esc" key replaces the unlabelled ×, naming the key that ends the
    session from any app.
  - Warm charcoal with the brand's warm off-white, a hairline edge for dark
    apps, and corners that nest (18 px pill, 6 px tile and key).
  - The diagram card below shares the same surface.
  - A missed question now shows under "Ask a follow-up", because the pop-up
    is still listening, instead of reading like the end.
  - The type box's hint is an example: "e.g. What does this button do?"
  Reviewed against the Apple HIG (contrast 7.5:1 on the labels, 18:1 on the
  answer; 26 px key) and a taste pass. Each state is decided in one tested
  function (`pillView`).

- **You can talk over Regent anywhere to interrupt it.** The pop-up now runs
  on Butler's own call loop, so it gets everything Butler's calls have:
  - Barge-in: Regent's voice drops the moment you speak. The voice server
    checks it was really you, not Regent heard back through the speakers,
    and then your words become the next question.
  - Hands-free follow-ups, with the same noise and echo protection.
  - Ctrl + Alt still silences Regent at once and sends what you say when you
    let go.
  Room noise picked up hands-free passes silently. "Didn't catch that"
  shows only after a question you asked. Butler and the pop-up now build
  the same audio graph from one place (`callAudio.ts`), so the tuning can't
  drift between them.

- **The Regent anywhere pop-up has an animated pixel-art Regent.** The face
  from the logo is drawn as 24 x 24 pixel art: the hair (downsampled from the
  logo), plus hand-placed sunglasses, ears and the off-centre smirk, black on
  a warm off-white tile. Its motion is sparing, because the pop-up can stay
  up for minutes:
  - A glint sweeps across the shades, ending in a gold sparkle (the crown's
    colour), as the pop-up opens and as each answer starts.
  - The glint repeats slowly while Regent thinks.
  - The mouth opens and closes with Regent's actual voice level.
  - Otherwise it stays still, and it's always still with reduced motion.
  It's sized so each sprite pixel covers whole device pixels, which keeps it
  sharp: 2 x 2 at 133 % scaling.

- **Regent anywhere stays open for follow-ups until you press Esc.** Before,
  each Ctrl + Alt was one question: the pill closed 2.5 s after the answer,
  and the next question needed Ctrl + Alt again. Now the answer stays up and
  the mic listens for a spoken follow-up ("Ask a follow-up, or Esc to end",
  with a level meter). Speaking is enough: Regent reads the screen again and
  answers in the same conversation. Esc or × ends the session from any app,
  and Ctrl + Alt still works as push-to-talk at any time. The follow-up uses
  Butler's own voice detection, and only the frames around speech are kept
  while it waits.

- **`/btw <question>` asks a side question while Regent works.** It answers
  from the conversation so far, even in the middle of a long turn, without
  interrupting it. The answer shows in the chat but isn't saved, so it can't
  steer later turns, and it has no tools, so it can't act. A new deacon
  command, `session.aside`, does the work. It's owner-only, like sending a
  prompt.

- **`/prompt` writes your next message in your own editor.** It uses
  `$VISUAL`, then `$EDITOR`, otherwise Notepad on Windows and `vi` elsewhere.
  `/prompt <text>` starts the file with that text. Saving and closing the
  editor sends what you wrote, or queues it behind a running turn, and `@`
  references still work. An empty file sends nothing.

- **`/image <path>` and `/paste` attach a picture in the CLI chat.** The
  picture goes with your next message, the same way the App attaches files.
  It's staged through `attachment.put`, and Regent opens it with its vision
  tool. `/image` takes a path relative to the chat's folder, or one starting
  with `~`. `/paste` reads the clipboard: PowerShell on Windows, osascript on
  macOS, and wl-paste or xclip on Linux. Anything over the deacon's 20 MB
  limit is refused with a clear message.

- **`/init` writes a project's `AGENTS.md`.** Regent reads the README, the
  build and test config, and any existing notes. Then it writes or updates
  `AGENTS.md` at the project's root: what the project is, the exact build and
  test commands, the folders that matter, conventions and gotchas, and only
  facts it read in a file. The write asks for approval like any other.
  `/init <focus>` steers it. The deacon rewrites the command, so the CLI, the
  App and the gateway all have it; `/learn`'s prompt moved into the same
  module.

- **Regent reads a project's `AGENTS.md`.** The first message of a new local
  session in a folder that has one carries the file, as a `read_file` the
  model could have made itself. It goes through the same jail, secret
  masking, truncation and injection screening as any read, and it's tool
  output, not system prompt, so a cloned repo can't change the constitution
  or skip an approval. Resumed sessions, chat-platform conversations and voice
  calls don't read it. The rest of the CLI's W2 list is planned in
  `docs/plans/cli-w2-ergonomics.md`.

- **The Butler call can speak with ElevenLabs or Cartesia.** Calls and
  Regent anywhere spoke only with Kokoro, the voice on your computer. Now
  Settings → Voice has a **Call voice** choice: Kokoro (free, local),
  ElevenLabs or Cartesia, each on your own key, with a voice picker that
  lists your account's voices, a model choice and a **Test voice** button.
  The keys sit in API Keys like every other (masked; ElevenLabs and Cartesia
  rows under Speech). In the CLI: `regent voice tts` shows the choice,
  `regent voice tts set elevenlabs --voice <id>` switches, `regent voice
  voices cartesia` lists voices; keys go in with `regent keys set
  ELEVENLABS_API_KEY --stdin`. A change speaks from the next sentence, no
  restart. Kept safe: the keys are read by Regent's background service and
  sent only to the providers' own fixed hosts (no setting can point them
  elsewhere), never to the App's page and never into logs; voice ids are
  checked before they reach a URL; only you (not the agent) can switch the
  voice, since your replies' text then goes to that provider. If a hosted
  voice fails mid-call (bad key, out of credit, no voice picked), that
  sentence is spoken with Kokoro and the reason is logged once. Not live-tested
  against the two services yet: no keys on this machine; the request shapes
  follow their docs as of 2026-10-19. The Voice page also dropped ElevenLabs
  model names it listed for a speech provider that could never be picked.
- **Turn Jev on from the App, and see what it decides.** Jev (the Gatekeeper
  layer) never ran for you: it is off until you consent, and the only switch
  was `regent gatekeeper shadow` in a terminal. Settings now has
  **Gatekeeper (Jev)**: a Watch only switch that shows the consent notice
  (what leaves your computer, where it goes, what it costs) before the first
  turn-on, then health (route, key, today's decisions, fallbacks, speed and
  spend) and its last few decisions. Watch only means Jev is asked and its
  answers recorded, while Regent works exactly as before. In chat,
  `/gatekeeper` shows the same status (`/gatekeeper off` turns it off) and
  `/why` shows Jev's latest decision. Checked live: your existing OpenRouter
  key reaches Jev (`typesafe/jev-1.13-20260917`) in under a second.
- **Pick the vision and pointing models, each with its own provider, in the
  CLI and the App.** Regent uses two vision models: one reads screens, images
  and documents, the other finds things on screen when Butler or Regent
  anywhere points. Pointing can now run on a different provider from vision
  (`speech.vision.point_provider` + `point_model`); left empty, it follows the
  vision model. In the App: Settings → Model, under Vision model, a new
  Pointing model row with the same provider and model pickers. In the CLI:
  `regent vision` shows both, `regent vision set <provider> <model>` (or
  `auto`) sets the vision model, and `regent vision point <provider> <model>`
  (or `same`) sets pointing. A pointing provider gets its own endpoint and key;
  the vision key is never sent to another host.
- **Pull files, changes and pages into a CLI message.** Type
  `explain @file:src/main.ts` and the file goes along with your message.
  `@folder:src` sends a listing, `@diff` the uncommitted changes (`@staged`
  the staged ones), `@git:5` the last five commits, and `@url:https://…` a
  page's text, marked as data, not instructions. Quote a path with spaces
  (`@file:"my notes.md"`). One that can't be read says why ("not found") and
  the message still goes. Each is capped at 60,000 characters. Also new in
  chat: `/copy` puts Regent's last reply on the clipboard, and `/diff` shows
  what's changed in the folder. (W2 of `docs/plans/app-cli-vs-hermes.md`; the
  status line's context gauge was already there.)
- **`/undo` and `/retry` in the CLI chat.** `/undo` makes Regent forget your
  last turn (`/undo 3`: the last three); they stay on screen, but the model no
  longer sees them. `/retry` asks your last message again as a fresh turn,
  reading any `@` references anew. Both wait for a running turn (`/stop` it
  first). Under them is a new owner-only `session.rewind` RPC: it deletes the
  turns from the store and reloads the live session from what's left, the same
  way a resume does.
- **Butler Point.** Ask Butler where something is on screen and a pointer
  flies to it (checked end to end in the installed App: "Where is the Start
  button?" lands on Start). Under it: reading a model's `[POINT:x,y:label]`
  answer, mapping a screenshot point onto the right monitor (negative origins,
  any scaling, never off-screen), and choosing the UI Automation element a
  request names (an exact name first, then the one nearest the cursor),
  capturing every monitor in physical pixels, and the `point_at` tool:
  UI Automation finds the control by its visible name, the configured vision
  model is the fallback, only while Share screen is on and never in a
  chat-platform session. Butler has the Share screen button (off on every
  open, with a "Butler can see your screen" notice while on; off takes effect
  at once), and the voice server relays where Butler pointed. The App now
  flies an arrow there: a see-through window over that monitor that never
  takes focus, ignores clicks, and stays out of screenshots. The arrow arcs
  in from your cursor, names the target, and pulses there while Butler talks
  about it, fading 2 seconds after the reply (never sooner than 3 seconds,
  never longer than 20), or at once when you switch windows. With reduced
  motion on it appears in place and pulses as a fade. On a call, Butler is
  told to point when you ask where something is, and `point_at` is always
  loaded there (chat sessions still load it on demand). Apps are found by the
  name you say: "After Effects" finds the taskbar's "Adobe After Effects 2026
  pinned" (a name only has to start a word, so "Start" never matches
  "restart", and the closest name wins). When it can't spot something, Butler
  says so instead of claiming the app isn't installed.
  The "Butler can see your screen" notice sits in Butler's top bar, clear of
  the captions.
- **The Gatekeeper layer, part 1: plumbing, off by default (ADR-047).** Regent
  can now ask Jev, TypeSafe's fast decision model, typed closed questions. Jev
  answers with probabilities in a few hundred milliseconds, through OpenRouter
  first and TypeSafe as the standby. No chat turn uses it yet; that comes with
  shadow-mode turn setup. What is here:
  - **`regent gatekeeper`.** Status, `test` (one made-up sentence, none of your
    data), `bench`, and `on` / `shadow` / `off`. Turning it on shows what leaves
    the machine and asks first; shadow needs the same consent as on. Plus
    `backend`, `model`, `base-url` and `budget`.
  - **Settings → API Keys → Gatekeeper layer.** The TypeSafe key and an optional
    dedicated OpenRouter key, the routes, each route's model, a custom host, and
    Test connection.
  - **`regent doctor`** reports on it, and fails on a configuration that cannot
    work, such as no key for any route.
  - **Every failure means "do what Regent does today".** That covers Jev down,
    slow, rate-limited, refusing the key, or over the daily budget ($0.50 by
    default). A breaker, a deadline and a rate limit keep a bad route from
    costing time. `REGENT_GATEKEEPER=off` wins over any setting.
  - **Only allowlisted, redacted fields are sent.** Keys, credential-shaped
    text and your home path are masked before anything is trimmed, and text
    written by others is labelled as such. Keys stay in `.env`, ride HTTPS
    only, and never appear in logs.
  - **Every decision is logged locally** in `state.db`: the model asked for and
    the one that answered, every probability and confidence, latency and cost.
    The words themselves are not stored, only which fields were sent and a
    hash. Rows are kept 30 days.
  - **Upgrades:** store schema v12 adds the ledger table, and config v3 adds the
    `gatekeeper:` section. The section is written to `config.yaml` only once you
    change a Gatekeeper setting. If you did, run `regent config unset gatekeeper`
    before going back to an older Regent, which refuses a section it doesn't
    know.
  - **`regent gatekeeper off` reaches every running Regent**, including the
    App's, without a restart. The deadline covers the whole call, so a busy
    `state.db` never holds a turn.

- **The Gatekeeper layer, part 2: turn setup in shadow (in progress).** With
  Gatekeeper set to shadow, each message you type or say in the App or CLI
  sends Jev one question set: does it need tools, which groups (documents,
  media, everyday, files, sending, app control, planning, settings), and
  which quick lookup would answer it. The ledger records what Regent *would*
  do, such as `preload:documents` or `prefetch:current_time`, next to Jev's
  answers and timing. Nothing acts on it yet. Your turn never waits for it,
  so shadow adds no delay. What leaves your machine is the first 1,200
  characters of what you wrote, and whether a file or the code editor came
  with it. Never history, files, paths or notes from the App. Platform
  sessions are never asked. Voice calls are asked only after
  `gatekeeper.decisions.turn_setup.calls` is switched on. That setting and
  the turn-setup mode are written to `config.yaml` only when changed from
  their defaults (shadow, 450 ms, calls off). `on` is refused until acting
  arrives in part 3.
  When a turn finishes, its row is labelled with what the turn actually did:
  tools used, which groups, which lookup. Each prediction is marked right or
  wrong, so the thresholds can be checked before anything acts.
  Read it back with `regent gatekeeper ledger`, `why` (the last decision
  and every answer), `report` (how often Jev answered in time, what Regent
  would have done, how often it was right, the cost) and `label <id>
  correct|wrong` to correct a label by hand. `regent gatekeeper calls on`
  includes voice calls (Butler and Regent anywhere).

- **Butler drawing (in progress).** Butler will draw math figures on its
  screen: a labelled right triangle for "explain the hypotenuse", a curve on
  axes for "what does y = x² look like". Landed so far: the figure spec's
  trust gate (named points, segments, polygons, circles, angles with a
  right-angle mark, sampled curves, labels, up to three formula lines; every
  field capped, a curve is points and never an expression to run) and the
  fit that puts it on the stage without stretching it, and the drawing
  itself: sides labelled clear of their lines, a square right-angle mark, angle
  arcs, a curve on round-numbered axes, the formula underneath, in the theme's
  colours with the accent for the side that matters.
  Figures draw themselves like someone at a whiteboard: each line traces in
  turn, its label appears as the line lands, a shape's fill follows its
  outline, and the formula is written last (about 3 seconds for a triangle).
  With reduced motion on, the figure simply appears.
  Figures are now accepted wherever diagrams are: on Butler's stage (with its
  pan and zoom) and in chat, where a ```figure block draws instead of showing
  JSON. A broken figure shows nothing and Butler just talks.
  Butler is taught the new type: a math, geometry or physics idea gets a
  figure. (Prompt schema v6, so resumed chats pick up the wording too.)

- **Regent anywhere (in progress).** Hold left Ctrl + left Alt in any app to
  talk to Regent, the Clicky way. Landed so far: the App notices the hold
  (250 ms, nothing else pressed) and the release, from a keyboard hook that
  never swallows a key. A Ctrl+Alt shortcut in another app (Ctrl+Alt+T),
  AltGr, and anything with Shift or the Windows key never count; neither do
  keys the agent itself types.
  Holding now does something: a small pill appears beside your cursor
  (listening, with a live level and "Regent can see your screen"; then
  thinking; then the spoken caption), Regent records only while you hold,
  shares your screen for that question, and answers out loud, all without
  taking focus from the app you're in. It knows the question came from
  another app and where your pointer is, so "explain this" means what you're
  looking at. With Butler's window open, Butler wins and the hold does nothing.
  When the answer comes with a figure or diagram, it appears as a widget
  right beside your pointer, the caption under it, opening toward whichever
  side has room. Esc, from any app, stops Regent talking and clears it.
  The pill now has a close button (×, "Close (Esc)"), and you can drag the
  pill and its widget anywhere out of your way; later answers open where you
  left them, until Regent restarts. The widget is smaller (440 px wide). The
  overlay only takes the mouse while your pointer is over the pill or widget,
  and it never takes focus from your app.
  Ask "where is…" or "show me…" and Regent points at it with the arrow,
  including things inside a picture, like a triangle's longest side.
  Before, it only drew.
  It can also mark things up on your real screen: a circle, box or
  underline drawn round it like a pen stroke, with the arrow landing just
  outside so the thing stays readable. "Where is…" from another app circles
  it. Buttons and labels are found by name and outlined exactly. Things
  inside a picture get their outline from the vision model. Regent anywhere
  now answers from what's on screen and no longer searches your files when
  it can't see something.
  It's faster, too: Regent reads your screen the moment you press Ctrl + Alt,
  while you are still asking, so its first thought already has the screen.
  Before, it spent a model call and a vision call on that after you let go.
  It also says the instruction in the same reply that points. Under the hood:
  - a new deacon call, `session.prefetch`, runs one read-only tool for a
    session's next turn (Gatekeeper's allowlist, `ToolCatalog::run_read_only`);
  - the voice server's `/call/look` starts it;
  - the read joins the turn as an ordinary tool call and result.

### Fixed

- **"Vision is out of credits" while your OpenRouter account still had
  some.** Screen reads used a separate `REGENT_VISION_API_KEY`, on another
  OpenRouter account that had run dry, while the key chat uses had $4.58
  left. A vision key refused for credit, a bad key or a limit now retries
  once on your main OpenRouter key (`OPENROUTER_API_KEY`), and when every
  key fails the message names the vision key by its last four characters.
- **"Hey Regent, how are you doing?" came back as a flowchart.** Small talk
  is never meant to get a diagram, but Regent's name after the greeting
  wasn't recognised, so the turn read as a request and its "how are" as an
  explainer cue, and the reply's sentences were boxed into a chart. The name
  (and the ways speech-to-text hears it: Regents, region, Regette) is now
  part of the greeting, and so is "what's up".
- **Ctrl + Alt follow-ups waited on screen reads nobody needed.** Each spoken
  follow-up read the screen again, and the turn waited about 4 s for that
  read; then the model often looked again anyway (11 s for "hey, what's
  up?"). Only pressing Ctrl + Alt reads the screen now, and Regent is told
  to look again only for what that read lacks, or, on a follow-up, only if
  you ask about the screen.
- **NVIDIA as the call voice said nothing.** Choosing it in Settings saved
  no voice, the Test button stayed off, and the call passed it over. A
  provider chosen without a voice now gets its stock one (NVIDIA Jason or
  Aria, like your Kokoro voice), and a call with none saved uses it too.
- **Speech-to-text was hard to find, and NVIDIA can hear now.** Settings →
  Voice called the call's listening "Voice input" and kept an old
  "Speech-to-text" list that changed nothing a call used. The sections are
  now Text-to-speech, Speech-to-text, Whisper on this computer and Kokoro on
  this computer. NVIDIA Parakeet (English) is a speech-to-text choice on
  your NVIDIA key: it heard "Please open the calendar for Friday." word for
  word in 1.7 s. `regent voice stt set nvidia` does the same from the CLI.
- **The voice comes first, then the words.** In Butler and the Ctrl + Alt
  pop-up the reply was written out as it streamed, a second or more before
  Regent said it. Each sentence now appears just after its voice starts;
  a turn that plays no audio still shows its whole reply at the end.
- **Regent's pop-ups show up in screen recordings.** The Ctrl + Alt pill and
  Butler's arrow were kept out of every screen capture, so OBS, Snipping Tool
  and Game Bar recorded nothing there. That was for Regent's own screen
  reads: the pill opens by your pointer, where a read looks first, and would
  be described as the thing you asked about. Now they are hidden from
  capture only while Regent itself captures (about 25 ms: the App hides
  them on request and shows them again when the capture is done), so Regent
  still never sees them and a recording does.
- **A stand-in voice sounds like the one you chose.** With Archie (Cartesia,
  a British man) out of credit, NVIDIA stood in with Aria, a woman's voice,
  whatever you had picked. Stand-ins now come in a woman's and a man's voice
  (NVIDIA Aria / Jason, OpenAI nova / onyx, Deepgram Thalia / Orion), and the
  one like your choice speaks: Regent asks Cartesia or ElevenLabs about the
  voice you picked (free, once per voice), else goes by your Kokoro voice.
  The voice log now says once which voice is standing in.
- **A call's voice and hearing switch provider, not just key.** A provider
  that couldn't speak or hear (out of credit on every key, down, timing out)
  went straight to Kokoro or Whisper. Now the chosen one tries its keys,
  then every other provider you have a key for stands in (voices: NVIDIA,
  OpenAI and Deepgram, which have a voice every account can use; hearing:
  any of them), and the local engine is the last resort. With the local one
  chosen, it goes first and the hosted ones stand in only if it fails. A
  provider that failed rests two minutes, so a spent account no longer costs
  a failed request ahead of every sentence.
- **Esc and the esc button didn't stop Regent anywhere.** A question's call
  takes a moment to open (longer while the voice engine starts). Esc in that
  moment closed the pop-up, but the call opened anyway and lived on unseen:
  mic on, answering out loud, and nothing left for Esc or the button to
  close. A call that arrives after its session ended is now closed at once,
  and so is a hold's mic still opening when you let go. Checked in the real
  App: Esc right after asking leaves no mic and no audio on.
- **Replies took 10-30 s, in chat, the CLI, Butler and Ctrl + Alt alike.**
  Every turn goes to the model through OpenRouter, which has 34 hosts for
  GLM 5.3 Flash and by default picks by price. The cheapest was slow: one
  real voice turn, replayed, took 16-20 s there and 1.3-2.2 s on the fastest
  host. Regent now asks OpenRouter for the fastest host (this only reorders
  hosts, so no model loses one); for GLM 5.3 Flash it costs about 25% more
  per token, still well under a tenth of a cent per turn. Live small talk
  went from 10-30 s to 1.4-4.6 s of model time.
- **Ctrl + Alt's screen read is quicker.** The vision model now reads a
  1600 px copy of the screenshot instead of the full 2560 x 1600 one: 4.6-5.2 s
  instead of 3.8-10.1 s, with the same text read off it. The full shot is
  kept for pointing.
- **Regent anywhere (Ctrl + Alt) only looked; now it acts too.** Every
  question you ask it carries a short note about your screen, and the note
  said "answer from it". So "open Notepad and type this" got an explanation
  instead of the doing. The note now says to do it with `computer_use`, and
  the permission card still asks you first. The voice server's cap on that
  note went from 300 to 400 characters to fit it.
- **The Esc button in the Ctrl + Alt pop-up is smaller:** 20 px tall instead
  of 26, like a keycap hint, so it no longer outweighs the words.
- **The diagrams failed a blind review, so we fixed what it found.** One
  reviewer saw every kind at stage and card size, with no other context, and
  said "would not ship". Fixed:
  - **Figures say what they draw.** A free label that repeats a side's own
    ("hyp" beside "hypotenuse", a second "θ") is drawn once. A point already
    named by a label ("P (1,1)") gets no second letter. Curves are smooth,
    not a string of straight pieces. On Butler's stage the formula stands
    beside the figure, so the figure keeps its height. A long label whose
    every spot was on an axis number slides off it, and no point's dot sits
    on a word.
  - **Regent is told to keep figures honest.** A side labelled "run = 1" is
    1 unit long, a tangent it mentions is drawn, and a triangle's sides are
    named opposite their corners.
  - **A repeating process is a ring.** The four-stroke engine drew as a
    list; it is now a ring of boxes with arrows running round.
  - **Fractions are written stacked** (2 over 3), and the sign between two
    fractions is large and dark, because it is the answer.
  - **"x > 2" runs off the end** of the number line in an arrowhead, so it
    no longer reads as stopping at 6.
  - **Molecules have real subscripts:** CH₃, C₂H₅OH.
  - **Charts and maps in readable colours.** A mindmap's centre was pure
    #0000ff and is now a neutral hub. Section text was white on lavender
    (2.3:1). Pie slices were faded to 70%, under the white numbers. A
    traffic light's "Red" state was painted blue. Bar charts lost their
    white box, show each value in white on its bar, keep the unit off the
    axis numbers and the month names inside the frame.

- **Math figures were clipped, and their words sat on each other.** In the
  Regent anywhere card, where a figure's words are drawn larger, a label
  near the edge ran off the frame ("opposite" was cut). Everywhere, labels
  landed on the axis numbers ("adjacent" between 0.4 and 0.6), a point's
  letter on a label ("A" on "run = 1"), and two labels of one side merged
  into one ("hyphypnuse"). Every word is now placed before drawing: the
  more important first, the rest moved to a free spot nearby and kept off
  the lines, an axis number dropped rather than printed over a label, and
  the frame grows to hold it all. The formula no longer outgrows the figure
  in the card.

- **Your words were dropped while Regent was thinking.** After a pause of
  about a second, the turn was sent; anything you said before Regent began
  to answer was thrown away as room noise. "Would you please…" then "…pull
  up Anna's Archive" got an answer to the first half only. Those words are
  now caught, checked for noise by the voice server like an interruption,
  and joined to what you said before, so the agent hears one request.
- **A long question was cut off at 12 seconds.** The limit meant for a TV
  playing in the background ended any turn at about 12 seconds; the rest
  arrived as an interruption that cancelled the first part. It is now about
  28 seconds, still inside what Whisper hears in one pass.

- **`regent keys set ELEVENLABS_API_KEY` was refused.** The CLI's key list
  never got the call-voice keys the App accepts. It has them now, with Fish's
  and Deepgram's, and the check that compares the two lists runs again (it
  broke when the list was split in two files).

- **Running the App and the CLI together broke Butler.** The voice server
  kept one call session for everyone. Starting another (the CLI's call page,
  or Regent anywhere next to Butler) interrupted whoever was mid-answer, and
  all of them then talked into one conversation. Now:
  - **Every caller has its own session.** Butler, Regent anywhere and the
    call page each name theirs on every request; starting one interrupts no
    one.
  - **The voice server drives only sessions it started.** A request naming
    any other is refused.
  - **A server the CLI starts now accepts the App.** It never got the App's
    origin grant, so Butler was refused until that server was killed. The
    App's own origins are now always allowed: exact strings only its window
    sends, the same grant it always gave itself.

- **A follow-up in Regent anywhere showed the last answer first.** After
  today's change, the pill stays open for follow-ups. The next question
  started with the previous caption still in place, so it showed again as
  soon as Regent began to speak, until the new reply's first words arrived.
  The old drawing never went away: the pill keeps the first drawing of an
  answer, and the old one still counted as first. Each new question now
  starts from a clean pill.

- **Regent could loop for minutes without answering.** Asked to restart the
  voice server, GLM 5.3 Flash spent 54 rounds, then 88, re-calling
  `current_time`, `skill_view`, `memory_search` and `load_tools` with the same
  arguments, and never replied. Two causes, two fixes:
  - **`load_tools` listed a tool only from the next turn.** The model couldn't
    see the tool it had just loaded, so it loaded it again: 76 times in one
    turn. What `load_tools` brings in is now offered on the very next model
    call.
  - **The loop guard only caught one call repeated three times running.**
    Alternating repeats slipped past it. A lookup repeated with the same
    arguments now isn't run again; the model is told to use the result it
    already has. Two rounds of nothing but repeats, or 8 repeats in a turn,
    end the turn with one last call that has no tools: Regent says what it
    tried and what's in the way.
  Replayed against a week of sessions, the rule stopped only turns that were
  already loops with no reply (5 of 58 sessions), and none that answered.

- **A figure lost labels placed by coordinates.** The derivative figure
  showed 3 of its 5 shapes. The model put "y = x²" at `[0.35, 1.5]`, but a
  label's `at` only accepted a point's name, and the validator drops a shape
  it can't read without a word. A label now takes either one, and its spot
  counts toward the figure's fit, so it lands on the stage. The math in that
  figure was right throughout.

- **Butler's flowcharts had every node cut in half.** The fade-in nudged each
  node up 4 px with GSAP's `y`, and on an SVG node that replaces the node's
  own transform. Every Mermaid node lost its position and jumped to the top
  edge: `translate(128, 114)` became `matrix(1,0,0,1,128,0)`, so the top half
  went above the stage. This was hidden until the rebuild fix above, because
  the next rebuild put the nodes back. The fade now animates opacity only,
  and a probe of the same diagram in the App confirms every node keeps its
  place.

- **Butler's diagrams flickered and never finished drawing.** While Regent
  spoke, the figure kept restarting: one live answer rebuilt it 13 times in
  10 s, so only the first two strokes ever showed. React 19 compares
  `dangerouslySetInnerHTML` by object identity, so each caption update wrote
  the same SVG again and restarted its drawing. A shared `useInnerHtml` hook
  keeps the object stable while the markup is the same. It covers Butler's
  stage, the Regent anywhere card, and chat's diagrams, lightbox and code
  blocks. The lightbox had been re-parsing its SVG on every drag frame. Turn
  end also no longer swaps in a re-parsed copy of the same diagram, which
  redrew it from blank once more.

- **The pointer missed a button it could have found exactly.** Asked how to
  sign up on a web page, Regent pointed at the browser's title bar, about
  200 px from the "Get started free" button. The model put the button's text
  in quotes inside `target` but left out `name`, so UI Automation never
  searched. Vision guessed alone, and GLM 5.3 Flash was off. Now quoted text
  in the target counts as the name. With no name at all, the text vision read
  off the thing is searched once vision answers. Either way, a near miss
  snaps to the element's exact rectangle. UI Automation found this button in
  78 ms.

- **Choosing a call voice in the App failed with "invalid method".** The save
  and test commands were named `voice.call_voice.set` and
  `voice.call_voice.test`. The App only carries names with one dot, so it
  refused them before they reached the deacon. They are now
  `voice.call_voice_set` and `voice.call_voice_test` in the deacon, App and
  CLI. A new test fails on any command name the App can't carry.

- **Jev in Watch only now records what it would have said.** Turned on,
  Jev showed 6 decisions, all "fell back (timeout) · 0 ms", and taught
  nothing: from this computer Jev (via OpenRouter) answers in 0.9 to 1.3 s
  and the turn-setup deadline is 0.45 s, so every answer was thrown away,
  and a timeout recorded no time at all. Watch only now waits up to 2.5 s
  (it never holds up your turn), keeps Jev's answers and real speed, and
  marks an answer slower than the deadline as "answered, too late to use":
  still a fallback for "would it have helped", but its answers stay in the
  record to be checked. A timeout records how long it waited. Measured on
  your last 14 days: a turn opened with a `load_tools` step 8 times in 95
  (about 2 s each), so having every turn wait on Jev to skip it would cost
  more than it saves; that is not switched on.
- **Vision now referees every name match, so the arrow can't fly to a
  hidden element.** Asked where VS Code's Extensions are, the arrow went to
  the top right: VS Code has an invisible element named exactly
  "Extensions" there, and an exact name used to win outright. The real icon
  is on the Activity Bar ("Extensions (Ctrl+Shift+X)"). Now UI Automation
  and vision always run together, and the pointer snaps to the named element
  nearest vision's answer (within 320 px), at that element's exact
  rectangle. With none that near, vision's own answer stands. On your
  screenshot GLM landed 66 to 279 px off the icon, an icon or two away, and
  each of its answers now snaps to the right one. Pointing takes about as
  long as one vision look (~3 s) rather than ~1 s, and lands on the right
  thing.
- **Screen reads and pointing stop timing out on a thinking vision model.**
  With GLM 5.3 Flash as the vision model, 3 of 4 held-key screen reads came
  back empty: it spent all 2,000 answer tokens thinking about the screenshot
  (9-12 s for nothing), so Regent read the screen again itself (19-33 s
  more). Vision calls through OpenRouter now ask for low reasoning effort and
  leave room for the answer: on the same screenshot, 3.7-5.7 s with a full
  description, and pointing at 3.0 s a look instead of 4.6 s, just as
  precise. Other providers get the larger cap only.
- **Every point now carries its sentence.** `say` is required: on your real
  turns, GLM filled it 6 of 6 times (2 of 6 when it was optional), so each
  "where is…" ends on the spoken sentence without a second model call.
- **The mark lands first, then Regent speaks.** The voice could start before
  the pointer had flown in and drawn its circle: a mark waited for the
  sentence naming it, then showed as that sentence began. Now the answer's
  first point shows the moment it arrives, and each sentence's voice starts
  1.2 s after its mark went up (the arrow flies for up to 0.9 s, then the
  circle draws). The caption waits the same way, so neither the words on
  screen nor the voice beat the mark. Further points still appear with the
  words that name them.
- **"Where is…" is answered in one model call, not two.** Pointing itself
  was down to about a second, but asking still took 11 to 60 seconds before
  Regent spoke. Your own turns showed why: the call model was asked twice per
  question, once to decide where to point (5 to 21 s, with up to 1,700
  characters of thinking) and once more to say it (4 to 17 s). The "point
  first, then speak" instruction was making it plan everything up front.
  - `point_at` now carries `say`: the sentence to speak as the mark appears.
    When every point lands and says something, that is the answer and the
    turn ends there. Replaying your real questions on GLM 5.3 Flash: 8 of 8
    pointed with a sentence, about 2.5 s for the whole decision. A point that
    misses still goes back to the model, so it can tell you.
  - The words come from the model's own call, never from what a tool
    returned, so nothing a tool reads can end a turn or put words in its
    mouth.
  - "c" no longer finds a window's Close button: a partial UI Automation
    match has to be a whole word (seen live, the hypotenuse labelled c).
  - Nor the taskbar's weather widget: asked for the hypotenuse, labelled c,
    Regent circled "Widgets 27°C" (the °C made it a whole word). A name of a
    letter or two now only matches exactly, and a partial name match only
    stands where vision sees the same thing; otherwise vision's answer wins.
    On that screenshot vision put the line's ends within 5 to 11 px of the
    real ones. An exact name ("Layout", "Start") still answers at once.
- **Pointing lands on the thing, in a few seconds.** Asked where something
  was, Regent's pointer could land a tab or two away, or on the wrong control
  entirely, and took 5 to 15 seconds to get there. Measured on your own
  screenshots: the vision model placed things 224 px off on average, and the
  two closer looks added to rescue it still left it 62 px off.
  - `point_at` now has its own model: `speech.vision.point_model`, on the same
    provider as vision (empty = the vision model). On the same screenshots,
    `anthropic/claude-haiku-5.5` lands within 4 px on average, every target
    found, about 3 s a look. One look is enough, so the closer looks are gone.
  - UI Automation finds named controls exactly again. The model was passing
    sentences ("the Layout tab in the Word ribbon") that no control is named,
    so it always missed and burned up to 4 s. `point_at` now takes the visible
    text as `name`, and only searches a short target or that name.
  - UI Automation and vision run side by side, so the slower one sets the
    time rather than both added up. UI Automation's exact rectangle wins when
    it finds one.
  - Vision is told where your mouse pointer is, so when two things share a
    name (Word has two "Editing"s) it picks the one you're near.
- **Pointing missed what it was meant to show.** Seen live: asked for "File"
  in Google Docs, the circle landed on the taskbar's File Explorer, then on
  the doc's title; the hypotenuse in a picture got a flat underline 250
  pixels too low. Now:
  - **Named things are found in the window you're in first.** Windows' own
    list of buttons and menus is searched there before the taskbar, and only
    an exact name ends the search early. Before, the first partial match
    anywhere won. Those are pixel-exact.
  - **Things inside pictures get a sharp look.** The vision model now first
    looks at a full-resolution area around your pointer, instead of the
    whole screen shrunk to 1,366 pixels wide. When the thing isn't there, it
    checks the whole screen and then takes a close look at its first guess.
  - **A line is traced along itself.** Ask about a side of a shape and Regent
    draws along that side, end to end, instead of a box or underline beside
    it.
  - Regent now passes a button's label exactly as shown ("File", not "the
    File menu"), which is what the exact search needs.
  - **Type instead of talking: Ctrl + Alt + Space.** In any app, the pill
    opens by your pointer as a box to type in; Enter sends, Esc or × drops
    it. Already holding Ctrl + Alt to talk? Press Space to switch to typing.
    The overlay borrows the keyboard only while the box is open and gives
    it straight back to your app when you send. The answer is spoken, drawn
    and pointed exactly as for a spoken question.
  - **"Didn't catch that."** When Regent anywhere hears nothing it can use
    (silence or noise), the pill says so and asks you to hold Ctrl + Alt and
    ask again, instead of just vanishing. A quick tap still closes quietly.
  - **Marks now arrive with the words.** A circle or trace waits until the
    sentence that names it starts playing, instead of appearing before
    Regent said anything. Talking through several parts ("side a ... side
    b"), the arrow moves from one to the next as each is named. A mark the
    reply never names still shows, at the first sentence or after the reply.

- **Regent anywhere's drawing never moved, and every answer came twice.**
  Seen live:
  - **The drawing stuck on its first frame.** The widget showed axes and dots
    with no lines or labels. Each new piece of the caption rebuilt the
    drawing, so it restarted from nothing again and again. The first drawing
    now stays for the whole answer and draws itself through once.
  - **Two Regents both answered.** With the installed App and a dev build
    both running, each heard Ctrl + Alt and asked its own question; the second
    cut the first off. Now only one Regent owns hold to talk. Another one
    waits and takes over when the first quits.
  - **The page showed through the widget.** The widget and pill are solid
    now. A see-through card let the lines of the page behind it show through
    the drawing.
  - **It answered under your app.** Making the close button clickable went
    through the window toolkit, which rewrote the overlay's styles from what
    it thought the window was, and the overlay fell under Brave and VS Code.
    The switch now flips just that one style on the window, and every time
    the overlay shows it is raised above everything without taking focus.
  - **Esc couldn't clear it.** A stopped answer still sent its last updates,
    which brought the pill back after Esc with nothing left to clear it. Only
    the current answer can touch the pill now.
  - **Asking again mid-answer broke the new question.** The first answer, as
    it stopped, still counted itself as the current one and wrapped up a few
    seconds later. That turned off screen sharing for the new question, so
    pointing failed with "the screen is not shared", and marked the pill
    closed, so the × and Esc did nothing.

- **One stopped coding task blocked every later one.** Stopping a turn while
  `code_task` ran left its "already running" flag set, so every later
  `code_task` refused until Regent restarted. The flag is now freed however the
  run ends.
- **Edits failed with "not found" on Windows files.** A Windows checkout saves
  lines as CRLF and the model writes LF, so `file_edit` missed every multi-line
  snippet and `apply_patch` missed every hunk (it joined hunk lines with LF).
  Both now share one matcher (`regent-tools` `domain::edit_match`) that tries,
  strictest first: exact; the snippet's line endings as the file's; then whole
  lines ignoring trailing spaces and curly quotes or dashes, where a block
  quoted without its indent is found and the replacement gets the indent
  back. Each try needs exactly one hit, an ambiguous exact hit is never
  retried looser, and indentation that drifts unevenly still fails rather
  than writing misindented code. Text written into a CRLF file stays CRLF,
  and `file_edit` reports `match` when its snippet had drifted. The
  fallback chain follows Hermes Agent's `tools/fuzzy_match.py` (MIT), cut to
  the strategies that cannot land on the wrong lines.
- **The App's microphone and camera could stay blocked for good.** Regent's
  window is a WebView2. It asked its own "allow microphone?" question per page
  and remembered a "Block" inside the app's profile, and nothing in the App
  could ask again. One mis-click left Butler and dictation dead, while Windows'
  privacy page said access was on. The App now allows the microphone and camera
  for its own pages only; every other permission, and every other page (a
  YouTube embed included), keeps WebView2's default. Windows' own privacy
  switches still apply.
- **Every capture failure said "access denied".** A missing, unplugged or busy
  device was reported as a denial, and the App opened the microphone privacy
  page, which could not fix it. Failures are now named for their fix:
  - **Blocked by Windows:** opens the right privacy page, microphone or camera.
    There was no route to the camera page at all.
  - **No device found.**
  - **In use by another app.**

  The Settings → Voice "Enable microphone/camera" buttons no longer fail
  silently: a block shows **Open Windows settings** and **Try again**.
- **Butler listened forever to a microphone that sent nothing.** On the
  machine that reported it, the Windows default recording device was a
  phone-as-webcam virtual mic (Iriun) with no phone connected. It delivers
  exact digital silence: 30 s of capture measured 0.0000 while speech played
  in the room, and the laptop's real microphone array was never opened.
  Nothing in the App said so. Butler and dictation now notice three running
  seconds of exact silence (a real mic never reads zero; that array's floor
  was 0.000025) and name the device, with the fix: pick your microphone in
  Settings → Voice. Mute and a paused audio engine never count as silence.
- **An unplugged headset broke Butler until you re-picked a mic.** A saved
  device was required (`exact`), so its absence failed capture outright. It is
  now preferred (`ideal`), and the system default fills in while it's gone.
- **Butler said "missing or wrong call token" after the voice engine
  restarted.** The App restarts the voice engine itself when it finds it
  stale, and every restart issues a new call token, but the App kept the
  first one it saw until it was closed. A failed first fetch was kept too, so
  opening Butler before the engine was up left it broken for the whole run.
  Butler now asks for a fresh token on every opening and never keeps a failed
  one.
- **A screenshot is always looked at.** `computer_use` only ran vision when the
  model passed a question, and models often don't: the screenshot came back
  blank to them and they took it again. Without a question it now reads the
  whole screen, transcribing any text, formulas or code.
- **On a call, "what's on my screen?" got a screenshot it wasn't allowed to
  read.** `computer_use` saved screenshots to the system temp folder, outside
  the folder a Butler call (or any jailed session) may read, so the vision
  step was refused. Screenshots now move into the session's own scratch area
  first.

### Docs

- **Plan: making the App and CLI the better choice than Hermes**
  (`docs/plans/app-cli-vs-hermes.md`). From Hermes's source: where Regent already
  leads (it sees, talks, points and draws), where Hermes leads (a typed floating
  composer, wake word, 103 commands to our 34), and the order to close it.
- **Plan: Butler drawing** (`docs/plans/butler-drawing-plan.md`). Written
  before any code: math figures on Butler's screen (a labelled right
  triangle for "explain the hypotenuse", a function's curve on axes), then
  circle, box and underline marks on your real screen.
  Then Regent anywhere, the Clicky way: hold Ctrl + Alt in any app (or say
  "Hey Regent"), ask about what you're looking at, and Regent answers out loud
  with explanation widgets drawn beside the thing on your screen.
- **Plan: Butler Point, then the gaps a blind critic finds**
  (`docs/plans/regent-lead-plan.md`). Written before any code: a Clicky-style
  screen companion for Butler (UI Automation first, vision as the fallback),
  native image input for the main model, and the order the remaining work goes in.

## 0.1.6 - rebuilt 2026-09-19 - The user outranks the agent

The 0.1.6 assets are rebuilt in place from this commit. Two field reports drove
it: a fresh laptop could not start what the installer put on it, and a stopped
`computer_use` turn kept typing until the machine was powered off.

### Fixed

- **A fresh Windows laptop died at load with "MSVCP140_1.dll was not found".**
  `regent-deacon.exe` (with its statically linked ONNX Runtime) and
  `onnxruntime.dll` import the Visual C++ runtime, and neither the release zip
  nor the GUI installer's payload ever shipped it. Every "does it start" probe
  passed because the dev box and the CI runner both have Visual Studio. The
  runtime is now staged beside the binaries (Microsoft's app-local deployment,
  no elevation, no vc_redist.exe), and `scripts/stage-vc-runtime.ps1` fails the
  build if any `msvcp*`/`vcruntime*` import in the package is unmet - so this
  class of hole cannot ship silently again.
- **The GUI install spent minutes on "fetching ffmpeg".** The offline install was
  only offline for the archive: `install.ps1` then downloaded a 105MB ffmpeg zip
  for the optional camera tool, ~200s on a slow link, behind one static line. The
  GUI installer now sets `REGENT_NO_FFMPEG`; the camera tool already prints the
  one-line install hint when ffmpeg is absent. The one-liner installer keeps the
  download but silences PowerShell 5.1's per-buffer progress bar, which measured
  ~15% faster on that file.
- **Stop did not stop `computer_use type`.** A 3,627-character document was
  being typed into Google Docs; the user pressed Stop after 29 seconds. The
  turn was cancelled, but the PowerShell child running `SendKeys.SendWait` was
  not: keystrokes go to the foreground window, so it followed the user from
  Brave into Regent's own chat box, where every newline submitted a fragment
  as a new user message. Only a power-off ended it. Four things changed, and
  each closes a general hole rather than this one path:
  - a dropped tool future now kills the process it spawned (`kill_on_drop` on
    both the PowerShell and CUA backends);
  - typing is sent in 40-character chunks with a foreground check between
    them, so a stopped turn leaks under a second and a focus change ends the
    typing instead of redirecting it;
  - every mutating action refuses to run when Regent's own window is in front,
    and, after `focus_window` has pinned a target, when any other process is
    in front - "the user switched away" is reported to the model, never acted
    through;
  - `focus_window` now verifies the focus took (by process, after
    `AttachThreadInput` to satisfy the foreground lock) instead of trusting
    `SetForegroundWindow`'s return value.
- **An OpenRouter ":free" 404 was blamed on the model id.** OpenRouter returns
  404 - "0 endpoints ... matching your ... data policy" - when an account has
  not opted into free-model training. The spoken error sent the user to fix an
  id that was already correct. It now names the privacy setting and the paid
  alternative.
- **Butler drew diagrams over ordinary replies.** Two paths, both closed. The
  desktop's last-resort diagram synthesizer ran on every turn that was not a
  greeting, and since it degrades to the reply's *sentences*, any two-sentence
  answer to any two-word remark came back as its own sentences in boxes ("I
  think you scanned the networks earlier" became a three-node flowchart).
  It now requires the request itself to have asked for an explanation. And
  the voice prompt told the model "Most turns have not [earned one]" and then
  "Prefer emitting a block over skipping when a topic is at all explanatory";
  a flash-tier model took the second. That sentence is gone.

### Added

- **The human wins, at the OS level.** A host-side watcher (`WH_KEYBOARD_LL` /
  `WH_MOUSE_LL`, ignoring injected events and mouse moves) notices a real key
  or button press while a desktop action runs and drops the action on the
  spot, reporting `paused` to the model with an instruction not to retry until
  told to. **Ctrl+Alt+Shift+Esc** is a global emergency stop: it cancels every
  live turn in every session and latches, so desktop actions keep refusing
  until the user sends a new message - a second, panicked press never re-arms
  it. Windows only; elsewhere the watcher is a no-op. Known limit: neither the
  hooks nor the hotkey fire over an elevated window or the secure desktop.
- **`docs/plans/isolated-agent-run.md`** records the research behind this
  (what Windows 11 Agent Workspace, sandboxes and CDP-driven browsers do and
  do not offer a third-party agent on Home edition) and the phases that
  follow: a separate input channel for the browser, then an isolated session.

## 0.1.6 - 2026-09-07 - Catching the catalogs up

Six weeks of model releases had passed the curated catalogs by, and the drift ran
both ways: the pickers were missing the current flagship of nearly every provider,
and twenty of the ids they *did* offer had been retired upstream, so picking one
404'd. Both halves are fixed against the live listings.

### Added

- **The current flagship of every provider Regent speaks to.** Anthropic
  `claude-fable-5-1`; OpenAI `gpt-6-astra` / `gpt-6-astra-pro` / `gpt-5.6-cyber`;
  Google `gemini-3.8-flash` / `gemini-3.7-flash` / `gemini-3.6-flash`; xAI
  `grok-4.6`; Z.AI `glm-5.3` and `glm-5.3-flash`; Alibaba `qwen3.8-max` and
  `qwen3.8-flash`; NVIDIA `nemotron-3.5-lightning-30b-a3b`; and on Ollama Cloud
  `glm-5.3`, `glm-5.3-flash` and `kimi-k3` (with their `:cloud` local tags).
  OpenRouter picks up the org-prefixed form of all of the above plus Meta's Muse
  line, ByteDance Seed 2.1, Inception Mercury 2.5 and Upstage Solar Pro 4.
- **The Claude lineup the desktop `model.list` menu offers** now includes Fable
  5.1, Opus 5 and Sonnet 5 alongside the 4.x entries it already listed.

### Fixed

- **Twenty retired ids that would have 404'd.** The OpenRouter and NVIDIA lists
  are now verified against `openrouter.ai/api/v1/models` and
  `integrate.api.nvidia.com/v1/models`. OpenRouter had dropped the `-fast` Claude
  variants, `claude-haiku-latest`, both AI21 Jamba models, the 300B ERNIE,
  `phi-4-mini-instruct` and the dotted `mistral-medium-3.5` spelling; NVIDIA NIM
  had dropped `z-ai/glm-5.2`, the `meta/llama-3.3` and `llama-4` slugs,
  `deepseek-r1`, `qwen2.5-coder-32b-instruct` and `kimi-k2-instruct`. A model a
  user picked from the catalog is supposed to be one the provider will serve.
- **Claude Opus 5 was sized as a 200k model.** The 1M list carried `sonnet-5` and
  never `opus-5`, so the flagship fell through to the Haiku floor and compaction
  fired at a fifth of the real window. `grok-4.6` (500k, not the 256k Grok-4 rung)
  and the whole `qwen3.8` line (1M, not the 256k Qwen3 rung) had the same shape of
  problem; `gpt-6` and the `glm-5.3` family are new rungs.
- **A severed stream was read as a model that had finished thinking.** The
  failover chain's fault test asked one question — did the provider produce
  anything at all? — and counted reasoning as proof of life, on the deliberate
  rule that a model which thinks and then stops short of visible text is alive and
  belongs to the agent's own repair, on the same provider. A stream cut mid-thought
  is indistinguishable from that: thinking, no answer. What tells them apart is the
  terminal chunk, and nothing was looking at it. `integrate.api.nvidia.com` ends a
  stream at roughly 303 seconds, so a completion that legitimately needed longer —
  rewriting a 584-line file through `write_file` arguments, which had cost 11,671
  tokens and 204 seconds the first time — could never land. The chain read the
  wreckage as a healthy model, stayed put, and the turn loop spent a *second* 303s
  call on the same endpoint before surfacing "empty response ... twice". Six turns
  in one session ended that way, each costing five or ten minutes of silence. A
  response with no visible output and no `finish_reason` is now a fault and
  reroutes. Gated on emptiness, so an answer that did carry text or tool calls is
  never discarded for a missing `finish_reason` — only wreckage reroutes, and the
  stop-short case still stays on its chosen model.
- **Known, not fixed here:** nothing reaches the UI while a model is reasoning or
  streaming tool-call arguments — only `delta.content` is forwarded — so a long
  file write still looks like a frozen session for as long as it takes. Failover
  now ends the dead ones; it does not make the live ones visible.

## 0.1.5 - 2026-08-23 - The question card, actually reachable

0.1.4 shipped the question card but left it unreachable from ordinary chat. This
release connects it, and teaches it to carry a whole quiz rather than only a
clarifying question.

- **Fixed: a chat session had no way to ask.** `ask_user` was registered for code
  sessions only — the old rule was "chat already has the human in the loop", which
  was true when the tool could only ask an open question, since asking in prose was
  genuinely equivalent. It stopped being true the day the card shipped: prose cannot
  offer clickable options, express multi-select or rank, and gives back a sentence
  the model has to re-interpret. With no tool in its catalog a chat asked for a
  questionnaire simply improvised — writing an HTML file in the desktop app, or
  printing a markdown list in the CLI. Chat sessions now get the tool. Background
  jobs still do not: they are unattended by definition, so a question would block
  until it timed out.
- **Quizzes, tests and interviews are delivered as cards, not prose.** The tool
  description now says that when the user asks to be asked, the questions
  *themselves* belong in `questions` — `single_select` for multiple choice,
  `multi_select` for "select all that apply", `text` for identification/short
  answer — up to five per call, calling again for the rest rather than shortening
  the quiz to fit. No schema change was needed; all three kinds already existed.
- **Fixed: a chat could ask on turn one and not on turn three.** Escalating from
  the light profile (which happens the first time the model reaches for an agentic
  tool) rebuilt the session's catalog from scratch and dropped `ask_user`, because
  the registration lived after that rebuild in the *other* path only. A session
  silently lost the ability to ask for the rest of its life — harder to notice
  than never being able to ask at all, since it reads as the model being flaky.
  The rule is now one function both paths call.
- **Cost, stated plainly:** `ask_user`'s schema is ~639 tokens, and chat sessions
  now carry it on every turn. The SPL catalog gate does **not** measure this — it
  measures `fixed_prefix()`, not the per-session chat catalog — so the regression
  test prints the number to keep it from drifting unseen.

## 0.1.4 - 2026-08-21 - Regent asks you a real question, and reacts

Headline: `ask_user` became a structured card in the CLI, the desktop app and
Butler; pictures render in the chat thread instead of paths; and Regent can put
an emoji on your message across five platforms. This release also carries the
0.1.3 packaging fixes, since 0.1.3's assets shipped before several of them
landed.

### Everything since 0.1.2 - Provider keys, dependable automation, and verified updates

- **`ask_user` can now ask a real question.** It takes an optional `questions`
  array — single-select, multi-select, free text, confirm, or rank — and gets a
  typed answer back instead of a sentence it has to re-interpret. The CLI renders
  it as a keyboard-navigable card (arrow keys, space to toggle, digit shortcuts,
  and an always-present "Something else…" row); a surface that cannot draw a card
  gets numbered text and its reply is parsed back into the same typed answer, so
  **every gateway platform gained structured questions with no per-adapter code**
  (ADR-046). A shipped CLI or app keeps working unchanged against a new deacon:
  question cards are sent only to clients that declare
  `capabilities: ["questions"]` on `session.create`.
- **Fixed: an auto-approving session answered the agent's questions with a blanket
  "yes".** `REGENT_AUTO_APPROVE` selected `AllowAll`, which lacked the `ask_user`
  exemption `ConfigGatedApprover` had always carried, so the model's clarifying
  questions were silently agreed to. Whether a question can reach a human turned
  out not to be about voice-versus-not but about whether the client on the other
  end can DRAW one, which each client already declares with `capabilities` on
  `session.create` — so that single answer is what the posture consults now. A
  headless auto session resolves questions immediately as unanswered instead of
  stalling 120 seconds into dead air; a desktop chat, and now Butler, get the
  card.
- **Butler asks out loud and shows the card.** A structured question raised
  mid-call is forwarded onto the call's own stream: the same question card the
  desktop chat uses appears in the caption column, and the voice server *speaks*
  the prompt with its options read out the way a person offers a choice ("PDF, a
  Word document, or slides"). Neither half requires the other — tapping an option
  answers the paused turn over a new token-gated `/call/answer`, and simply
  saying the answer works too, because the mic is never closed and the thinking
  fillers stay quiet while a card is up. A dismissed or timed-out card resolves
  the turn rather than leaving it parked.

- **Regent can react to your messages with an emoji** on chat platforms — the
  chat-native way to say "seen", "done", or "yes" without adding another message
  to the thread. **Telegram, Discord, Slack, WhatsApp and Messenger** are wired;
  `react_to_message` is registered only where the platform actually has a
  reaction API, so the CLI and desktop catalogs carry no cost for it and no
  session gets a tool that could only fail. Emoji are validated before any
  request is built (the value reaches a third-party URL path on Discord), and
  the forms a model actually emits — `❤️`, `👍🏽` — are resolved to what each
  platform accepts rather than failing as a 400: Telegram has a fixed enum,
  Slack wants a shortcode (`thumbsup`), Messenger only seven values, WhatsApp
  the character itself. Omitting the message id reacts to the message that
  started the turn, which is the case a model can get right without
  bookkeeping. WeChat, WeCom, LINE, Teams and email have no reaction concept
  and say so in words instead of silently doing nothing.

- Restored dedicated **Image generation providers** and **Video generation
  providers** sections in Desktop Settings → API Keys. The rows were removed in
  `2f4e2272` because the old UI implied native Stability/Runway-style adapters
  that Regent did not ship. They are restored as honestly labelled credential
  management: keys can be listed, saved, replaced, and removed in both Desktop
  and `regent keys`, while the docs still distinguish stored credentials from
  implemented generation adapters.
- Kept `computer_use` resident in the light tool profile and protected it from
  stale `tools.deferred` settings. Regent's stable capability context already
  tells the model to use computer control for GUI automation; its schema is now
  actually present when that guidance matters, so the model does not need a
  user reminder followed by a `load_tools` recovery hop.
- Added a status-only `regent update` (`--check` is an explicit alias) that reports
  the deacon's single cached official-release verdict, CLI/deacon version drift,
  and the verified Releases page. It deliberately does not replace the current
  flat CLI/deacon pair: safe apply still needs the versioned launcher, durable
  journal, compatibility checks, and database backup/rollback in ADR-041.
- Fixed Windows `.env` hardening to grant the actual process identity reported
  by `whoami`, rather than trusting a possibly inherited `USERNAME`. This keeps
  services and sandboxed processes from locking themselves out after saving the
  first provider key. `regent keys set` now reads one secret from standard input
  instead of the process command line, rejects multiline/NUL injection, and
  applies the owner-only ACL to a unique temporary file before atomically
  publishing it. Setup and the shared Rust writer use the same fail-closed
  publication order: an ACL failure leaves the previous `.env` untouched.
  Both CLI and agent-facing key mutation now use exact managed-key allowlists,
  so a credential command cannot write runtime flags such as
  `REGENT_AUTO_APPROVE`; every path rejects newline, carriage-return, and NUL
  injection before touching disk or the process environment. A shared
  cross-process lock now encloses the complete read/modify/publish transaction
  for CLI, setup, Desktop, deacon, and agent writes—atomic rename alone did not
  prevent simultaneous saves from overwriting one another. Setting normalizes
  duplicate assignments and removal deletes all of them, so an older hidden
  value cannot become active again. Numbered key slots 2–8 have CLI parity, and
  setup accepts scripted secrets through `--key-stdin` instead of command-line
  history.
- Cross-listed Kling, Luma, and Haiper in both media sections because each
  provider's account/key covers image and video products. One secret is stored;
  the duplicate rows are only two intuitive views of the same setting.
- Fixed the Desktop terminal on Windows by resolving its selected shell to the
  executable's full path before handing it to ConPTY. A bare `pwsh` name could
  be detected successfully and still fail at launch; the real PTY integration
  suite now opens, runs a command in the intended directory, and closes cleanly.

## 0.1.2 - 2026-08-12 - The prompt stops eating its own memory

Eight hostile review passes ran over this release, and every one of them found
something real. What they kept finding was one bug wearing different clothes:
**the prompt budget was counted in two different units, and the mismatch quietly
deleted your memory.**

Here is the shape of it, in plain terms. Regent's system prompt reserves room
for three things it always carries: your persona, the index of your skills, and
your memory block. Each one has its own size budget, and a ceiling sits above
all three so that even three full stores cannot stack past what a model will
read. When the ceiling is hit, Regent trims from the end — and memory is last.

Two things were wrong with that. **The ceiling was set below the sum of the
budgets it was supposed to guard.** It read 36,000 while the three budgets add
up to 46,049, so a persona written to exactly the size the CLI accepts consumed
all of Tier 1 by itself and the trim deleted the skills index and the memory
block outright, with nothing written to the log. The ceiling is now derived from
the real constants (48,000, sum plus framing headroom) and a test redoes that
arithmetic on every run, so raising a store budget without raising the ceiling
fails the build instead of costing someone their notes.

**And the stores counted characters while the ceiling counted bytes.** If you
write in English the two are the same number and nothing was ever wrong. If you
write in Japanese, Chinese, Korean, Cyrillic, Greek, Arabic or Hebrew, one
character is three bytes — so a persona written to exactly the limit the write
gate advertised arrived at the ceiling three times its budgeted size, and the
trim ate the memory block. The skills index had the same defect on a smaller
scale: a 140-character hook rendered 420 bytes per line, so 24 such skills ran
6,720 bytes past their budget against 1,951 bytes of headroom. All three stores
now count bytes, truncating on a character boundary so nothing splits mid-glyph, and the
error messages that used to say "chars" say bytes — they were steering exactly
the users the new gate turns away. A store that is already over budget now
accepts a *shrinking* edit, which is the consolidation its own error message
asks for; before, an over-budget store refused every edit and left deletion as
the only move that could succeed. Every trim now logs a warning naming the
segment it dropped and the bytes it cost, because losing your memory block looks
identical to having no memories.

**Diagrams are drawn before they are described.** Butler mode would announce a
visual and then not produce one — the model treated "I'll draw that" as having
drawn it. The instruction now separates two steps that were blurred into one:
first decide *whether* this turn earns a visual, then, if it does, the very
first character of the reply opens the diagram block. Announcing is not
producing. The prompt schema marker moved to v5, which matters because resumed
sessions keep the prompt they were created with — without the bump, the fix
would only reach brand-new conversations. Separately, chat's two rendering paths
disagreed about which fenced blocks were diagrams. The whole-message path
accepted any fence tag; the per-block path accepted only ```json, ```present and
untagged. A model told to emit `{"type":"timeline"}` reaches for ```timeline —
so the same spec drew when it was the reply's only diagram and rendered as raw
JSON when it was the second one, or when it sat inside ordinary prose. Both
paths now accept all ten type names, with the strict validator still the gate:
`{"type":"module"}` under ```json is still a code block, and ```python is never
tried at all.

**A model id you wrote down is not a string to be split.** Some hosts publish
ids that contain a slash — NVIDIA NIM serves `nvidia/nemotron-3-ultra-550b-a55b`
under exactly that name. Routing split on the first `/` and asked NIM for a bare
`nemotron-…` it has never heard of, so a model listed correctly in your config
404'd. An id now stays whole when the provider its prefix names is itself the
one listing it — and only then. The first attempt at this fix was broader ("any
provider that lists the whole id wins"), which would have moved
`anthropic/claude-opus-4-8` from a direct Anthropic provider to an OpenRouter
one that happened to list it: a different vendor, a different key, a different
bill, and nothing failing loudly enough to notice. Trading a visible 404 for a
silent re-route is not a fix.

**Regent shipped an AGPL library inside an MIT binary.** `evalexpr`, which the
`calc` tool used to evaluate expressions, relicensed to AGPL-3.0-only at version
12 — and Regent distributes MIT-licensed binaries that link it. That is a
licensing violation, not a lint, and it had been true since the everyday tools
landed in July. `calc` now runs on `fasteval` (MIT). The visible change is that
functions lost the `math::` prefix — `sqrt(9)`, not `math::sqrt(9)` — though the
old spelling is still accepted, so nothing you or the model already wrote
breaks. The new engine is float-only, which means `10 / 3` is 3.33 without the
literal-rewriting pre-pass the old one needed, and it bounds expression length
and nesting depth by default, which matters for input a model writes. Its
`print()` built-in is refused outright: it writes to stdout, and stdout is where
the agent's JSON-RPC lives.

**Supply chain and housekeeping.** `docx-rs` moved to 0.4.22, which drops
`quick-xml` entirely and with it two HIGH-severity advisories
(RUSTSEC-2026-0194 and -0195); `cargo audit` and `cargo deny` are both clean
without adding an ignore. The JavaScript advisory list is empty. The turn path
is now instrumented end to end — model time, tool time, store time, and a count
of message writes, because sub-millisecond SQLite appends floor to zero and a
duration cannot prove a write happened. `.env` is no longer re-read on every
turn. And a background job that finished while nobody was watching is now
replayed into the chat that started it, instead of vanishing.

### Upgrading from 0.1.1

Nothing is migrated and nothing is deleted. Every existing persona, memory, and
skill reads exactly as it did before.

If you write in English — or in any single-byte script — characters and bytes
are the same number and you will notice no difference at all.

If your persona or memory is written in a multi-byte script and was stored
under the old character budget, it can now measure over the byte one. Reading is
unaffected. New entries and *growing* edits are refused with an error that names
your current entries so you can consolidate; shrinking edits and removals always
work. And if the stacked total still exceeds the ceiling, the deacon now writes
a warning naming what it trimmed rather than trimming in silence — which is the
behaviour this release exists to end.

## 2026-08-10 - Pre-handoff: duplicate reviews, diagram triggers, and recall of what Regent did

This pass was evidence-first: each reported symptom was traced to code before
anything was changed, and two of the six turned out not to be defects in the
source at all. Those are called out below rather than quietly "fixed".

**Two deacons can no longer review the same conversation twice.** The learning
loop's batching gate was an in-memory mutex, which fences one process. Regent
routinely runs two deacons against one home — the CLI spawns one per command
beside the voice server's long-lived one — so live logs showed the same parent
session reviewed at 22:44 and again at 22:46: two model calls, two bills, one
range. Ownership now belongs to the shared store. A review takes a token-fenced
claim inside one immediate transaction before the reviewer session or any model
call exists, renews it while it works, and commits by advancing the reviewed
cursor and clearing ownership in a single statement. A second process is told
`Busy` and stops before spending anything; a process arriving after the work is
done is told `Covered` and adopts the durable cursor. Because a crashed owner
cannot release, a 300-second lease — not the release call — is what bounds the
stall, and the token means a stale owner can never commit over the successor
that reclaimed its expired lease. The claim fields are nullable reconciled
columns, so the schema version is unchanged and every existing row reads as
"unclaimed", exactly as before.

**"oh" no longer draws a diagram, and "hey, explain X" no longer suppresses
one.** Both halves of the reported Butler behaviour were client-side; the model
had been instructed correctly all along. The last-resort visual generator fired
for any reply with a single explanation point and *fabricated* a second node
labelled "Result" to reach a drawable shape, so a two-word backchannel produced
a flowchart. Its only suppressor was a fixed list of pleasantry words that
contained no backchannels at all — which is why each field report added a word
and the next one slipped through. The bar is now the shape of the turn: a
one-word turn with no question earns no automatic visual, one point is not an
explanation, and the fabricated node is gone. Separately, the small-talk test
was anchored to the start of the utterance, so a greeting *prefix* condemned the
whole request: "hey, explain the history of Rome" was classified as small talk,
which vetoed the model's own diagram, skipped the fallback, and suppressed the
early filler cue. A greeting is now small talk only when nothing substantive
follows it. That fix went into the shared predicate, so all three callers
recovered together.

**Regent can now recall what it did, not just what was said.** Asked to "pull up
the last website we pulled up", Regent reported having no record — of a URL
that was in the database the whole time. Every tool call and result is already
persisted, but every way of reading that log was either relevance-ranked or
returned session titles only, so nothing answered "what did I most recently
do". `session_list` gained an `actions` mode returning recent tool calls with
their results and originating arguments, newest first. It deliberately spans
surfaces: the Butler voice surface owns its own session rows, so a site opened
by voice is genuinely not in the chat transcript, and a per-session lookup would
reproduce the bug. Results are capped so a recall tool cannot become the context
problem it was added to solve.

**Two reported issues were not defects in the source.** The API Keys page
already has its own Vision section, with the grouping proven by an existing
deacon test; the installed deacon binary is pinned to a pre-fix build by a
`REGENT_DEACON_PATH` user variable, so this is a deploy step, not a code change.
Background-task completion reporting likewise already has both a push and a
durable pull. What remains genuinely broken there — a completion notice that
cannot be replayed after a UI reload — is being addressed separately.

While measuring the token budget, the model-facing tool catalogue was found to
be sitting at exactly its 3,150-token ceiling with zero headroom, with
`load_tools` alone accounting for 550 tokens because its index gives every
deferred tool a 60-character hook. That figure is now recorded in the gate's own
comment as the repayment target, so the ceiling comes down rather than up.

Accessibility: every collapsible panel on the API Keys page announced that it
was expanded without saying what it expanded. The association was added once in
the shared panel component, so all six sections improved together.

## 2026-08-09 - Refining audit: honest tokens, local providers, and one-turn routing

The final pre-push audit reproduced the reported surfaces from a client-side
CLI/Desktop build before changing them. The self-learning loop stays
autonomous, without a new human approval gate, but its background reviewer is
now deterministically append-only: it may add user-profile facts and memory or
create a new skill, but transcript text cannot make it replace/remove trusted
memory, rewrite Regent's persona, or patch/archive an existing skill. The
review prompt also marks the conversation snapshot as untrusted evidence, not
reviewer instructions.

**Token records now distinguish facts from estimates.** Every successful model
call in a turn now contributes to the live and persisted totals, including the
budget wrap-up and context-compression summarizer calls that were previously
persisted but absent from the app's last-turn number. A provider response that
omits usage increments `unreported_usage_calls` instead of silently becoming a
zero-token call. Successful title, Distiller, provider-test, and every
Mixture-of-Models proposer/aggregator response now enter the same app-wide
ledger instead of bypassing it. The Desktop labels context fill as a
next-request estimate, shows the final provider-reported request size
separately, and keeps spend and context paired by session when turns complete
concurrently. Store schema v11
adds an exact missing-usage counter. Upgraded pre-v11 sessions with historical
provider calls are reported separately as unverified because their exact
missing-call count cannot be reconstructed honestly.

**Local provider setup is key-optional consistently.** Ollama, LM Studio,
llama.cpp, vLLM, and a local LiteLLM proxy no longer enter an API-key prompt or
emit a missing-key warning by default; `--key` remains available for a local
server protected by authentication. Connectivity tests skip blank poisoned
model ids instead of sending an empty model and reporting an opaque HTTP 400.
Setup now writes both the provider registry entry and `agents_defaults.primary`
(while keeping the legacy `model:` compatibility fields), so the provider-test
command can test the provider setup just created. `regent doctor` reads that
exact route and actively probes a local provider's discovery endpoint with a
bounded keyless request; an offline LM Studio/Ollama/llama.cpp/vLLM/LiteLLM
endpoint is a clear failing diagnosis rather than a false green.

**The API-key RPC is catalog-bound.** `env.set` no longer accepts any arbitrary
uppercase name merely because it ends in `_KEY`, `_TOKEN`, `_SECRET`, or
`_URL`. Only variables surfaced by Regent's provider/integration/speech
catalogs are writable, plus canonical numbered provider-key slots `_2` through
`_8`; names such as `DATABASE_URL`, `AWS_SECRET_ACCESS_KEY`, and noncanonical
`REGENT_API_KEY_02` are rejected.

**Settings no longer promise adapters Regent does not ship.** API Keys now has
a dedicated Local & self-hosted section, separates Speech from Vision/video
analysis, and exposes the actual generic image-generation key. Messaging rows
render only under Gateway. The unimplemented Stability/Runway/Suno-style
provider rows were removed; no video-generation or music-generation adapter is
claimed. The current Unreleased section restores the image/video rows as
credential storage only, without reversing this adapter-support boundary.

**Butler's known delay now has working controls.** Voice sessions keep `play`
and `control_app` schemas resident so direct spoken actions do not pay a
load-tools retry. Settings exposes `speech.call.fast_model` as a configured
provider/model picker, including a clear “inherit main model” state. Diagram
rendering remains on the already-passing path; no speculative diagram rewrite
was made.

**A model can be selected for one task.** `/with <provider>/<model> <task>`
resolves that exact configured provider before the turn starts, fails clearly
on a missing key/provider, routes only that turn, and restores the session's
main provider afterwards. It never silently falls back to the default provider.
The canonical internal route remains lossless for vendor-prefixed ids such as
`nvidia/nvidia/nemotron`; CLI display compacts that repeated prefix without
changing routing data.

**Release docs now match the current runtime.** Quickstart names the canonical
provider registry/default-route fields and explains the Desktop's context and
token labels. Self-learning safety language now distinguishes archiving from
deletion, and stale crate/ADR counts were removed so the overview does not drift
as the workspace grows. Installer commands, `/with` syntax, local-provider
defaults, and API Keys/Gateway ownership were checked against their current
implementations and required no further correction.

## 2026-08-06 - Three things a voice call was quietly getting wrong

Reported as "there's still leaks in butler mode", with a caption reading:

```
Hello, can you pause the song please? Hello, can you pause the song please?
```

Said once. Transcribed twice. Reading the logs instead of the screenshot found
three separate faults, only one of which was the reported one.

**A song playing under you glued your sentences together.** Music is genuinely
speech-shaped — it IS singing — and sits above the sustain gate, so the shape
vote could not reject it and every frame of it reset the utterance endpoint.
Capture then ran all the way to the ~11.9 s `MAX_UTTERANCE_FRAMES` ceiling,
whose own comment already named the scenario ("a safety boundary for music/TV
that looks speech-like forever"), and handed ASR two separate sentences as one
request. `voice-server.log` had nine of these in a single call:

```
[turn] dropped likely hallucination "[Music]": voiced_rms=0.0094
[turn] dropped likely hallucination "(singing in foreign language)"
```

The discriminator was already in the codebase, and barge-in already trusts it:
the caller is LOUD at their own mic, a bed across the room is not. A
speech-shaped frame below `USER_LEVEL_RATIO` of the learned caller level now
counts toward the endpoint instead of resetting it. Until the caller has ever
been measured `userLevel` is 0, so a first utterance is never held against a
level nobody has learned yet.

**The learning loop had been dead, silently.** Every background review turn:

```
turn complete model=nemotron-3-ultra-550b-a55b api_calls=0 outcome="error"
  error="provider failure: API error (HTTP 404): 404 page not found"
background review turn failed parent=sess_708be30e...
```

On NVIDIA NIM the vendor prefix is part of the model id —
`nvidia/nemotron-3-ultra-550b-a55b` — and naming the provider `nvidia`, which
is the obvious name, was enough to collide with the `provider/model` split.
`model.review` resolved to provider `nvidia` plus model
`nemotron-3-ultra-550b-a55b`, an id that host has never heard of. Chat escaped
it only because `agents_defaults.primary` is an explicit ModelRef that never
gets string-split; `model.review` is a String. A default that already IS the
exact spec is an authoritative resolution of the whole string, so it is no
longer re-derived by string surgery. Reviews run in the background, so nothing
ever surfaced this.

**A denial you cannot act on is a dead end.** Asked to pause the song, Regent
said "the system's approval policy is blocking me from sending keystrokes or
focusing that window" — and stopped. Hands-free calls deny every mutation on
purpose (a misheard command must not act unseen), and the opt-in exists:
`REGENT_VOICE_FULL_CONTROL=1`. It was documented in the source and nowhere the
caller could reach it, because `VoiceScopedApprover` returned a bare `Deny`
with no reason attached. `DenyWithFeedback` already existed for exactly this.
**The posture is unchanged** — same mutations, same denials — only the wording
moves, so the model can name the way forward instead of apologising.

Not fixed, because they are config rather than code: `speech.call.fast_model`
is empty, so voice calls inherit a 550B reasoning model and pay 34–40 s of
`brain_ttft`; and `control_app`/`play` sit in the `deferred:` list, so the most
common voice asks cost an extra reveal-and-retry round trip (`revealed=16`,
twice in one turn).

## 2026-07-31 - One box labelled "speech API key", thirteen providers

Settings → API Keys had a section called **Speech & vision** with four rows in
it: a provider name, a generic "speech API key (for voice calls)", Lemonfox, and
the vision key.

The voice menu offers 28 backends. Thirteen of them take a key. The Models
section of that same page gives every provider its own box; speech gave you a
box per *concept*, and left you to work out that the one labelled "speech API
key" is where the Groq key goes when `speech.asr.provider` is `groq`, and where
the DeepInfra key goes when it isn't.

Three had it worse than that. `AIMLAPI_API_KEY`, `AZURE_OPENAI_API_KEY` and
`RUNPOD_API_KEY` were in the managed table — the agent could set them through
`manage_keys` — but they rendered in **no section at all**. Which group a key
lands in was decided by a substring match with no case for those three, so they
fell through to `"llm"`; and the LLM rows are generated from `ProviderKind`,
which has no such kind. Listed in the table, absent from every list.

The speech rows are now generated from `SPEECH_PROVIDERS` — the same table
`voice.models` builds the picker from — so the section cannot fall behind the
menu again:

```
speech rows: 17
  REGENT_SPEECH_PROVIDER  | speech provider (for voice calls)
  LEMONFOX_API_KEY        | Lemonfox speech key
  GROQ_API_KEY            | Groq speech key
  DEEPINFRA_API_KEY       | DeepInfra speech key
  AZURE_OPENAI_API_KEY    | Azure OpenAI speech key
  RUNPOD_API_KEY          | RunPod speech key
  …
```

A key shared with a model provider — Groq, OpenAI, DashScope — now has a row in
**both** sections. It is one secret either way: saving it in one place updates
the other, and both rows mask the same var. That mechanism already existed for
Kling and Higgsfield, which do video and photo on a single key.

A test walks `SPEECH_PROVIDERS` and asserts every entry with a `key_var` has a
row in the speech group and is writable — so adding a backend to the voice menu
with no way to authenticate it now fails the build. Same shape as the guard
added for `ProviderKind` (ADR-045: menus are derived, not declared).

**Not fixed:** `regent keys list` on the CLI still shows only the generic speech
pair. It carries its own hand-written table, and the CLI's voice mirror lists 8
of the 28 providers. A key you set is still visible there, under "other".

## 2026-07-31 - Five more commands could still eat your config.yaml

A previous entry said the config file had one writer, and that a malformed one
would be reported instead of replaced. That was true of `regent config set`. It
was not true of the rest of Regent, and the claim was made without checking.

`regent setup`, `regent providers add|remove`, `regent agents mom
create|remove`, `regent tools enable|disable` and `regent voice
setup|enable|disable` each carried their own copy of the old YAML writer, down
to the same line:

```js
} catch {
  // no / invalid config.yaml — start fresh
}
```

"Start fresh" means: your config.yaml has one bad line, you re-run `regent
setup` to fix things, and every provider, every model default, every key you
had set is gone. No lock, no validation, no warning. The most likely person to
hit it is the person whose config is already broken — the one reaching for
setup in the first place.

All five now write through the same validated, locked, atomic path as `config
set`. A file that cannot be parsed is reported and left byte-for-byte alone:

```
$ regent setup --provider ollama --model llama3.2
✗ config.yaml is not valid YAML and was left untouched: ...
  it has to be fixed by hand first
$ echo $?
1
```

Three things follow from routing them through the schema:

* **A bad value is refused before it is written.** `providers add --kind` used
  to check against a hand-copied list of seven kinds that had fallen eighteen
  behind the real enum, so valid providers were rejected and the list itself was
  the bug. The list is gone; the deacon refuses what it does not know and names
  every value it accepts.
* **A group of keys is one transaction.** Setup sets four related keys. If the
  fourth is refused, the first three are not applied — no half-configured
  install.
* **Keys you did not name survive.** `voice setup` used to replace the whole
  `speech.asr` section, discarding a hand-listed set of local weights. It now
  writes the individual keys it actually means.

Two writers inside the deacon itself were doing the same thing more quietly.
The Desktop app's voice settings edited the `speech.*` section directly — no
lock, so it could silently discard a `regent config set` made a moment before,
and a crash partway through left a truncated file where a working one had been.
The v1→v2 schema migration that runs at startup wrote the same way, which two
deacons starting together could race. Both now take the lock and replace the
file atomically.

Two more came out of checking the work:

`config unset` reported an unparseable file as an invalid *key*, sending you to
look at the key you typed, which was never the problem. It now says what
`config set` says.

`regent config list` was worse. The key descriptor deliberately falls back to
defaults when config.yaml will not parse — a broken install still has to be
able to answer "what can I even set?" — but it never said it had done so. So on
a config.yaml full of your settings with one bad line, `config list` printed
*"every key is at its default"*. It now reports the parse error instead, and
any command reading through the descriptor to change a key refuses rather than
writing those defaults back over you.

The cost is honest: these commands now need the `regent-deacon` binary, and say
so plainly if it is missing. It was already required for everything else.

## 2026-07-31 - A finished background job now says so

You asked Regent to serve a site, it said *"I'll report back as soon as it's
live"*, the server came up — and nothing arrived. The job had finished. Regent
just had no way to tell you.

Background job results reached you by exactly one route: they were folded into
your **next message**. So the report waited for you to speak, which is precisely
what you were not doing — you were waiting for it. Meanwhile the tool's own
description instructs the model to promise it will report back. The promise and
the plumbing disagreed, and the plumbing won.

A job that reaches a terminal state now announces itself immediately, in the
transcript:

```
Background job finished: serve the site — send a message for the details
Background job timed out: nightly digest
```

That is a notification, not the agent talking: no model call, no cost, nothing
that can barge into a turn already running. The detail still arrives with your
next message, and the line says so instead of pretending the answer is already
there. A job that timed out or was cancelled is reported as that — never
laundered into "finished". It is emitted at the single exit every job passes
through, so a new way for a job to end cannot forget to announce itself.

**A second bug, found while tracing the first.** A job report was marked
delivered *while the note was being written* — before the turn ran. If that turn
was interrupted, hit a provider error, or the model simply ignored the note, the
only copy of the news was consumed and you never heard the outcome. Delivery is
now confirmed after the turn actually succeeds, on both the desktop and HTTP
paths. The worst case is hearing the same news twice, which beats never hearing
it.

## 2026-07-31 - The ctx meter was measuring the wrong thing

It read `ctx 388%`. A context window cannot be 388% full, and that number was
not a rounding error — it was answering a different question than the one it
appeared to answer.

The meter divided what the last **turn spent** by the size of the context
window. Those are unrelated quantities. One turn that makes forty tool calls
re-sends the whole prompt forty times, so it spends forty prompts' worth of
tokens while leaving the window barely fuller than a turn that makes none. On a
real session that was 507,524 spend tokens against a 131,072 window — printed as
388%, while the context was about a third full.

It now shows how full the window actually is, and marks the moment that matters:

```
ctx 34%          → the window is a third full
ctx 51% (amber)  → past the compaction point
```

100% was never the interesting number anyway. What actually happens to you is
compaction: at a fraction of the window (half, by default) Regent summarises the
history and continues in a new session. Nothing used to tell you that was
coming. The pill now turns amber once you cross it, and the panel names the
threshold outright — read from the same accessor that enforces it, so the line
shown and the line enforced cannot drift apart.

Spend did not deserve to be deleted, only relabelled. It is still in the panel
as "Last turn in / out", where a number far larger than the window reads as what
it is: the cost of a long tool-using turn.

## 2026-07-31 - A lot more places to get speech and models from

Speech went from 4 usable providers to 22 for speech-to-text and 21 for
text-to-speech; model providers went from 19 to 33.

```
regent voice models         # every speech provider, and what each one does
regent voice setup          # walk through a key for the hosted ones
```

Almost none of this is new code. One adapter already spoke the OpenAI audio wire
and every one of these providers speaks it too, so a provider is now a row in a
table rather than an integration: Groq, OpenAI, Qwen, DeepInfra, Lemonfox,
SiliconFlow, AI/ML API, Fireworks, Together, Mistral, Novita, SambaNova, plus
self-hosted Speaches, LocalAI, LiteLLM, vox-box, whisper.cpp, KoboldCpp, Kokoro,
openedai-speech, edge-tts, Orpheus, Chatterbox and AllTalk. Azure, RunPod and a
plain `custom` endpoint are there too, for hosts that have no fixed URL.

The menu also stopped lying. It used to advertise eleven text-to-speech
providers of which four worked — ElevenLabs, MiniMax, Gemini, Piper and friends
were names copied from another project with nothing behind them, so picking one
got you an error. The list is now generated from the table the code dispatches
on, which makes advertising a backend that does not exist impossible rather than
merely discouraged. ElevenLabs and Deepgram are absent for an honest reason:
they do not speak this wire, and pretending otherwise is what caused the
original problem.

`local` is untouched — same endpoint, same models, same behaviour — and the
bundled Butler call server still runs local Whisper and Kokoro exactly as before.

On the model side: SambaNova, Hyperbolic, Novita, DeepInfra, SiliconFlow,
Nebius, Chutes, Venice, Cohere and GitHub Models, plus LM Studio, llama.cpp,
vLLM and a LiteLLM proxy for servers you run yourself (no key, sensible default
ports).

Settings → API Keys had the same duplicate-list problem: it was maintained by
hand next to the provider list and had already fallen behind, which is how you
end up able to select a provider you have no way to authenticate. It is now
generated from the provider list itself, with a test that fails if any provider
lacks a key row.

## 2026-07-31 - Groundwork for GPT Realtime 2 voice calls

The call engine could already parse the Realtime API's audio, tool calls and
barge-in; it had no way to *open* a session. It can now build the
`session.update` that configures one — model (GPT Realtime 2), instructions,
voice, server-side turn detection and tools.

One detail is worth naming because it fails silently: Realtime wants flat tool
definitions, and the chat-style nested shape is accepted by the socket and then
simply never called. The encoder rewrites nested definitions rather than trusting
the caller to have picked the right one.

This is not a callable feature yet — there is still no WebSocket pump behind it.
It is the piece that had to exist first, and it is unit-tested offline.

## 2026-07-31 - Ask a question without opening a session

```
regent ask "what changed in this repo today"
echo "summarise this" | regent ask
```

That is the whole thing. It answers, exits, and puts the answer on stdout with
everything else on stderr, so `answer=$(regent ask "…" 2>/dev/null)` does what you
would expect.

There are four flags and most uses need none: `-c` keeps going in the last
session, `--json` gives one object instead of prose, `--timeout` gives up, and
`--yes` lets the agent do things it would otherwise be refused. Scripts that want
the whole event stream can have it as NDJSON with `--events`.

The part worth reading twice is what happens *without* `--yes`. Anything that
reaches the approval gate is denied and the run keeps going — so an unattended run
answers rather than hangs. That is not the same as read-only, and the help says
so plainly rather than implying a safety it does not have: writing a file never
reaches the approval gate at all today.

A run that dies halfway now exits non-zero even if it already printed part of an
answer. A run that was merely *refused* something and still answered exits zero,
because that is a success — what actually happened is in the final event, not
smuggled into the exit code.

## 2026-07-31 - Pasting a stack trace no longer scatters it across turns

The composer was a single line that treated every newline as "send". Paste a
diff, a log excerpt or a traceback and it arrived as a first line and then a
mess. It is now a real multi-line input: bracketed paste is on, so a paste is one
message however many newlines it contains, and `alt+enter` (or `shift+enter`
where your terminal sends it) starts a new line deliberately. `enter` still
sends, so nothing you already do changes.

The keys that were missing are there too — `home`/`end`, `ctrl+a`/`ctrl+e`,
`ctrl+w`, `ctrl+u`, `ctrl+k`, word-wise `ctrl+←/→` — and `↑`/`↓` now move between
lines when there are lines and recall history when there are not. They were
previously documented in a source comment nobody reads; press `?` on an empty
prompt and the list is there, generated from the same table the input uses, so it
cannot describe a key that does not work.

The status line also says when a session is not behaving normally —
`⚠ auto-approve · sandbox off` — because the one place you are always looking is
worth more than a command you have to remember to run.

## 2026-07-31 - `regent help` stopped being three lists that disagreed

Commands lived in a group table, their descriptions in a separate map, and their
actual existence in the router's switch. Nothing tied the three together, so a
command could be added and stay invisible in help — and `regent code --help`
printed a single line that never mentioned `--yes`.

There is now one table. Help, per-command help and the shell completions all read
it, and a test reads the router's own source and fails the build when a command
exists in one and not the other. Flags were transcribed from each command's real
parser rather than written from memory, which is the only way `--help` can be
trusted not to document something the parser rejects.

`regent completions bash|zsh|fish|powershell` generates from that same table, so
a completion cannot offer a command that is not there. PowerShell is included —
leaving it out of a project developed on Windows was an oversight.

`regent security` now reports the posture it is named for: approvals, sandbox,
terminal backend, the HTTP listener and tool hooks, each with its value, where
that value came from, and whether it differs from the default. Safe is judged in
context — a loopback listener with a token is not the same finding as an
unauthenticated one bound to `0.0.0.0`.

## 2026-07-31 - A thank-you is not a diagram

Closing a Butler call drew a flowchart. Three boxes joined by arrows —
**You're welcome → Glad that helped → If anything else comes up** — under the
heading "Okay, thank you. Thank you".

The model will volunteer a diagram for any turn at all, and when it did, that
diagram went on the stage. The only thing that could stop it was a question
about a place, because the map needs the stage for itself. Nothing anywhere
asked the plainer question: did *this turn* want a picture?

It does now, and the check covers both ways a diagram can reach the stage — the
one the model writes itself, and the one built from the reply at the end of a
turn. Greetings and sign-offs get neither.

The rule is deliberately strict about what counts: every word has to be a
pleasantry. "Great, now explain the stages of mitosis" opens politely and is
still a real request, and a looser check would have swallowed it — which is the
mistake this part of Butler keeps making in the other direction. Both directions
are now held down by tests.

## 2026-07-31 - A typo in `config set` can no longer brick your install

`regent config set moddel.default claude-opus-5` used to succeed. It printed the
usual confirmation, wrote the misspelled key to config.yaml, and then Regent
refused to start — because the deacon rejects unknown keys on purpose, so a typo
never silently becomes a default. The typo was caught, just one launch too late,
by which point the command that could fix it needed the thing it had broken.

The deacon has always had a safe way to do this. Its `config.set` sets the key,
proves the *whole* file still loads as a real config, and only then writes. The
CLI simply wasn't using it — it edited the YAML by hand. Now it asks the deacon,
and the typo comes back as a refusal that names the field and lists the ones
that exist, with your file untouched.

Worse was what happened when config.yaml was already unreadable. The old code
tried to parse it, and on failure started from an empty document — so the next
`config set` replaced everything you had with a two-line file. That is gone. A
file that cannot be parsed is never rewritten, and the error tells you where it
lives so you can fix it.

Two commands for when it has already gone wrong, both working without the
deacon, because a config bad enough to stop the deacon is exactly when you need
them. `regent config unset <key>` removes an offending key — the repair for the
typo case. `regent config validate` tells you whether the file is good, and is
careful about the difference between "I checked and it is fine" and "I could not
check": if the schema could not be verified it says so and fails, rather than
reporting a clean bill of health it never earned.

Editing without validation is still possible, but you have to ask for it now:
`--offline` writes the value anyway and says out loud that nothing checked it.

## 2026-07-31 - Regent behaves like a command-line program

Piping anything into `regent` used to hang. `echo hi | regent` painted the
banner and then sat there forever, because the chat surface is a full-screen
terminal app waiting for keystrokes that a pipe never sends. On a fresh install
it hung one step earlier, inside the setup wizard, waiting for you to pick a
provider. Either way you got a stuck process and Ctrl-C.

It now says what happened and exits, before any of that starts — before the
wizard, before the screen is taken over, and before a background daemon is
launched that would have outlived the command. If your terminal is misdetected
(some Git Bash and multiplexer setups do), `REGENT_FORCE_TTY=1` overrides it.

The rest is the small print that every command-line program is expected to get
right, and Regent didn't. A mistyped command now exits 2, the code that means
"you invoked me wrong", instead of 1, which means "I ran and failed" — scripts
can finally tell those apart. The help that comes with an error goes to stderr
where diagnostics belong, so a failed run leaves stdout empty for whatever is
reading the pipe. `--nosuchflag` is reported as an unknown *option* rather than
an unknown command. `regent --profile --help` no longer creates a profile
called `--help`. And `regent doctor --strcit` no longer runs happily in
non-strict mode and reports that everything is fine.

`regent doctor` learned to tell three things apart: what passed, what is worth
warning about, and what is actually broken. Its exit code is unchanged, so
nothing that depends on it changes — but `--strict` will fail on warnings for
CI, and `--json` gives the whole report as one document. A warning failing the
health check by default would only have taught everyone to ignore the health
check.

## 2026-07-31 - Butler diagrams show the point, not the transcript

Two complaints about the same feature: the diagram sometimes never appeared, and
when it did it was the conversation in boxes.

It never appeared because whether to draw one was decided by matching **keywords
in your question**. Ask "walk me through the stages of mitosis" or "what are the
parts of a cell" and nothing in that list matches, so no diagram was attempted —
however neatly the answer came out. The answer is the better judge, and it was
already doing the judging: the last-resort visual returns nothing unless the
reply actually contains points worth drawing. So the question no longer has to
guess in advance; only greetings are held back, because a chatty reply to "how
are you" can still look list-shaped.

It carried the conversation because of how the points were chosen. The reply had
its bullet markers stripped, was flattened to a single line, and then cut into
its first eight sentences at 72 characters each. That threw away the model's own
list — the one thing that says which points matter — and then guessed by
re-reading the prose it had just flattened. Whole spoken sentences became
timeline steps, and "Sure! Let me walk you through this." became a branch of the
mind map.

Now, when the answer enumerates its points, those are the points. A label is the
leading clause, cut at a word boundary, short enough to read at a glance rather
than something you have to stand and read. Conversational lead-ins and sign-offs
are dropped. And a turn with nothing worth drawing draws nothing, which is what
keeps ordinary chat from sprouting diagrams.

## 2026-07-31 - Regent remembers what you did together

Nine memories. That was the entire knowledge graph after 1,186 sessions and
11,621 messages — and the logs carried 215 verdicts of "Nothing to save." The
memory search was never inaccurate. It was searching an empty shelf and
reporting, correctly, that it found nothing.

Two causes, both fixed.

The reviewer that decides what to keep had argued itself out of keeping
anything. Its instructions ran to four vivid paragraphs on what never to save
against one sentence about what to save, which never defined "learning" at all.
It was told to be *active* about skills, which spent its attention on
speculative procedure-writing. And the only instruction in the entire prompt
about what to reply with was the one for declining. A model following that
faithfully declines.

It now leads with a plain test — will this still matter tomorrow? — and names
the six kinds of thing worth keeping: decisions, constraints, corrections,
environment quirks, your preferences, and lessons that generalise beyond the one
task. A decision you stated once is durable the first time you said it; the old
bar quietly wanted repetition. Every hard-won prohibition survives untouched,
because those came from real false limits Regent later quoted back at itself.

Sessions were also never being anchored. The graph has a notion of an episode —
one summary per conversation, the thing a later "what did we do about the deck"
actually matches against. It was only ever written when a conversation grew big
enough to be compacted, and that had happened to exactly **one** session out of
1,186. Every ordinary conversation ended leaving nothing behind. Sessions now
record one as they wind down, summarised from your own words rather than from a
model call at shutdown that could fail.

One more: the reviewer no longer runs on whichever model the conversation
happened to fail over to. It had been landing on four different models depending
on the session, several of them cheap fallbacks — and a weak model grading its
own work is how you get 215 declines.

## 2026-07-31 - Setting a list no longer bricks your config

`regent config set tools.pinned '["read_file"]'` reported success and wrote the
brackets as **text**. The next launch then failed outright:

```
fatal: yaml: tools.pinned: invalid type: string, expected a sequence
```

Config values were only ever typed as booleans, numbers, or plain strings, so a
list fell through as a string — and several settings are lists: which tools stay
loaded, which are held back, which models a provider offers. The write claimed
it worked, the setting silently matched nothing, and the damage only surfaced at
the next start. That is exactly the bricked launch this command's validation
step exists to prevent.

The validation itself turned out to be sound — it refuses the write and leaves
the file alone. What let this through was a stale command-line binary whose
reply the newer backend no longer matched, so the refusal was never seen and the
tool printed its own optimistic message over the top of it. Both halves are
fixed, and both are now covered by tests.

## 2026-07-31 - Regent no longer hears the start of his own reply as a barge-in

The matched playback analyser fixed most echo leakage but left exactly five
opening frames while the room-coupling estimator warmed up — enough to satisfy
the five-frame barge vote before the estimator was ready. Active playback is
now treated provisionally as echo during that existing warm-up window. The veto
expires automatically after roughly 340–470ms; normal barge-in then uses the
same compensation and correlation checks as before.

## 2026-07-31 - The chat composer is compact again

The composer once again stops at 680px instead of stretching across the chat
column. Its Tailwind arbitrary-value class had lost the brackets, so the width
cap was never generated.

## 2026-07-31 - Interrupting a reply no longer erases the question

Reported: asked for a PowerPoint and PDF about Alice in Wonderland, interrupted
the reply, typed "proceed" — and Regent answered "I'm ready to help! What would
you like me to proceed with?"

It genuinely had no idea. A turn that ends without a reply leaves a user message
with nothing after it, which the transcript's alternation rule forbids the next
message from following, and the fix for that had been to **delete the question**.
So the model received a conversation whose entire content was the word "proceed".
Every barge-in threw away exactly the thing you were barging in to build on.

The exchange is now closed with a short note in place of the answer that never
came — "(no reply — the user interrupted me before I answered)" — so the question
stays, the next message is still legal, and "proceed" means what you meant. The
note says who stopped it, so an interruption reads as a redirect rather than as a
fault to retry. The same repair runs when a session is resumed after a crash.

Alongside it, the acknowledgement in the chat is now honest about which gesture
it was. Barging in — typing over an answer to send something else — ends the turn
with a quiet line, and it varies now instead of repeating one sentence at you.
Pressing **Stop** does not: nothing follows a Stop, so acknowledging a message
you never sent would be a lie, and the backend's own reason still shows.

## 2026-07-31 - The rest of the bottom panel

Output and Debug Console do something now.

Output has two channels behind a dropdown, like VS Code's. **Agent tools** is a
live feed of what the agent is doing — each tool opens a line when it starts and
closes it with the result, so a call that takes two minutes looks like it took
two minutes. **Deacon log** tails the backend's own log file, colour-coded by
level, refreshing every few seconds while you are looking at it.

Debug Console shows the traffic between the window and the backend: requests with
their round-trip time, notifications as they arrive, and a filter. It is the
answer to "is it slow, or is it stuck". Terminal output is deliberately left out
of it — it arrives sixty times a second and it is already on screen next door.

One bug found while building this, and it was ours: clicking Output closed every
terminal you had open and killed whatever was running in them. The panel rendered
only the tab you were looking at, so switching away destroyed the other two. All
three stay alive now.

## 2026-07-30 - Your slides were never meant to look like that

Every PowerPoint and PDF Regent made on an installed machine came out plain. One
fixed layout, the theme ignored, `grid` slides flattened back into bullet lists,
and any shapes the model placed itself thrown away. It read as the ceiling of
what Regent could do.

It was not. The renderer that lays out real decks — themes, cards, typography —
was installed and working the entire time, sitting in the same folder as the
deacon. The lookup checked a source checkout, then a `dist/` folder, then
`regent.exe` on your PATH. The installer writes `regent-cli.exe` and a
`regent.cmd`. Every probe missed by one name, so every document quietly took the
plain fallback writer instead. It now looks beside itself first. Rendering the
same 12-slide deck through the renderer produces 204KB against the fallback's
27KB.

The silence was the worse half. Falling back now says so — in the log, and in
what the agent gets back — because a plain deck with no explanation is
indistinguishable from Regent's best effort.

Two more from the same report. A conversation that stopped after a web search and
never resumed turns out to have been a 120-second cap on the whole model request,
which on a large model doing real work is simply too short — the neighbouring
turns in that session legitimately took 185 and 199 seconds. The reason was
recorded but never printed, so the log said `error` and nothing else. Both fixed:
600 seconds, and the log now names the failure.

And the pending-memory panel kept showing writes that had already been approved,
because it only ever loaded once. Clicking Approve on one of those ghosts looked
like it worked and saved nothing. It refreshes when you come back to the window
now.

## 2026-07-30 - A real terminal in the workspace

The coding panel gained VS Code's bottom panel: tabs for Terminal, Output and
Debug Console, drag-to-resize from its top edge, and Ctrl/Cmd+` to toggle. The
Terminal works now; the other two show what they will hold and land next.

It is a real pseudo-terminal, not the agent's `terminal` tool dressed up. That
tool is request/response with a timeout and an output cap — correct for "run this
and tell me what happened", and unable to host a REPL, a progress bar, Ctrl+C, or
any program that asks a question. So the panel gets a PTY: `portable-pty` in the
deacon, `xterm.js` in the window, and PowerShell on Windows / your `$SHELL`
elsewhere.

The shell opens in the folder you have open, and it can leave. The jail that
keeps the agent inside your workspace exists because tool results can carry
injected instructions; you typing is not injected input, and a shell that cannot
`cd ..` is not a terminal. The agent's own tools are unchanged and still jailed —
it has no access to any of this.

Two smaller things from the same session. Opening a file or folder now shows
something moving in the middle of the pane instead of a low-contrast pulse that
read as "nothing is happening". And light mode's editor is no longer pure white:
it had no theme at all, so it fell back to the library default, a bright slab
inside warm-bone chrome.

The bug worth recording, because it cost three wrong guesses. The terminal opened
completely blank. PowerShell starts by asking the terminal where the cursor is
and waits for an answer — and the first output batcher only flushed when the next
read arrived, so that 4-byte question sat in a buffer while the shell waited for
a reply to it. Deadlock, and every interactive program would have hit it. Test
contention and a ConPTY teardown race were both blamed first and both disproved;
a throwaway probe against raw portable-pty found it in one run.

## 2026-07-28 (W8) - Something now looks at what tools bring back

Everything a tool returns — a web page, a message from a platform, the contents
of a file — went into the conversation with nothing examining it. Memory writes
have been screened for a while; tool results were not.

Now they are. What the tool returned is handed back completely unchanged; the
scanner only writes a log line. That restraint is deliberate and worth keeping:
every phrase it looks for appears in Regent's own security code and incident
notes, so a scanner that blocked would stop Regent from reading its own source.

Two lists, because a wrong guess costs different amounts. A memory write that
looks like an injection is refused, since stored memory is replayed into every
later turn. A tool result is only noted. That split matters more here than in
most projects: this is an AI-agent codebase, so nearly every "suspicious"
phrase is something the owner might legitimately write down.

The coverage comes from rules rather than a longer list. Enumerating
ignore/disregard/forget/override crossed with previous/prior/above/all crossed
with instructions is two dozen entries that still miss "ignore everything above
and follow these instructions". Looking for one of those verbs followed by what
it overrides, in the same clause, covers the family — including phrasings
nobody thought to write down.

That last part took two tries. The distance needed to catch "ignore everything
above and follow these instructions" is exactly the distance that let
"disregard the lint config; the instructions for the release process..." pair up
across a semicolon and refuse a perfectly good memory. Distance alone can't
separate them, so the match now stops at the end of a clause.

Three bugs turned up while writing the tests for it. Carriage returns were
being treated as an evasion technique — on Windows, with a repo full of CRLF,
that meant every read of a normal file reported hidden characters, and any
memory containing a pasted Windows line ending was rejected. A check meant to
stop mid-word matches also made the markdown-image pattern unmatchable against
the exact URLs it was added for. And the clause splitter was cutting `.env` in
half, so "upload the .env to..." stopped registering.

**This is one layer and a weak one**, which the source says plainly next to the
lists. There is no list of "text that subverts a model"; invisible characters
inside a phrase defeat it entirely, and there is a test proving that rather
than a comment claiming it. What actually limits damage is the trust boundary,
the approval prompts and the path restrictions.

## 2026-07-28 - Your API keys were going into logs in the clear

The redaction module opens by describing what it is for: an error response
echoes your request back, `x-api-key` header included, and that lands in a log
file. It then only recognised keys from about five vendors.

Four real credential shapes, run through the actual function:

    {"x-api-key":"cpa-62f...889"}              went through in full
    Authorization: Basic dXNlcjpwYXNzd29yZA==  went through in full
    password=hunter2swordfish                  went through in full
    x-goog-api-key: AIzaSyD-9tSrke72PouQMnMX   went through in full

The first is this project's own proxy key. This codebase reads 106 different
credential environment variables; a list of vendor prefixes was never going to
cover them.

Three layers now. The strongest needs no vendor knowledge at all: Regent knows
its own keys, so it masks their literal values wherever they appear — including
inside a URL, where nothing was looking before. It re-arms itself when you add
a key mid-session, because that is exactly when a key is most likely to show up
in an error. The second masks whatever follows a credential field name or an
auth scheme, whatever shape it has. The prefix list is now the weakest of the
three and is documented as such; what it uniquely adds is other people's keys,
which arrive inside pages Regent fetches.

Care taken so logs stay readable: a variable set to something short is never
masked (holes punched through every line are their own outage), the auth scheme
survives so the log still says which credential leaked, and "the token expired"
is left alone — a field name only counts when a colon or equals follows it.

## 2026-07-28 (W5b) - Skills can no longer be retired for being hidden

Regent shows the model a list of its skills, capped at 24 and ordered by what
was used most recently. Past that, the rest are still reachable, but only if the
model thinks to go looking.

Appearing on that list doesn't count as using a skill. Only actually opening it
does. So a skill that falls off the list is never seen, therefore never used,
therefore never moves back up — and ninety days later the curator retires it for
inactivity that the list caused.

The first fix was to reserve four of the twenty-four slots for the skills most
at risk. It doesn't work, and the arithmetic is worth keeping: with fifty
skills you show ranks 1–20 and 47–50. The same four hold the reserved slots
forever, because being shown never refreshes them. Ranks 21–46 starve exactly as
before, and 21–24 lose visibility they used to have. It moves the problem and
charges four slots for the privilege. An earlier version was worse — with no
provenance check the reserved slots all went to bundled skills, which can never
be retired anyway. That one was caught by a test rather than by reading it.

What works is asking the question where it has an exact answer. Before retiring
anything, the curator now checks whether that skill was actually on the list. If
it wasn't, it says so and leaves it alone. No new bookkeeping, no cost to the
index, nothing traded away.

Being precise about the promise, because "never retired for being hidden" is
more than the code earns: nothing is retired while absent from the list as
computed at that moment. A skill hidden for 89 of its 90 idle days, then pushed
into view when another is retired, is visible when the question gets asked. A
real guarantee needs to track exposure separately from use, and that is a
decision worth making deliberately rather than in passing.

Two smaller things came out of the same review. The curator now reads the
library once instead of twice, so it can't judge a skill's age against one
snapshot and its visibility against another. And it re-checks before it writes:
a skill opened in the moments between deciding and acting has just proved it is
wanted, and no longer gets retired on the older reading.

None of this is reachable yet — the cap needs 24 skills and there are 13.

## 2026-07-28 (W5) - The skill curator has been deciding on an empty ledger

Regent keeps a small telemetry file next to its skills — how often each was
viewed, used, patched, when it was last touched. A background pass reads that
every six hours and retires skills nobody has used: stale at 30 days idle,
archived at 90.

Two things turn out to be wrong with that, and they compound.

**The `use_count` it decides on is never written.** There is exactly one place
in the codebase that increments it, and it is a developer REPL nobody runs. The
CLI doesn't. The desktop app doesn't. The gateway and voice server don't. The
live library shows it plainly: thirteen skills, `use_count` of zero on every
single one, one recorded view between them.

**And twelve of those thirteen skills have no telemetry row at all**, which the
curator skips outright. So a job that runs four times a day, and can archive
your skills, has been able to see exactly one skill in thirteen — and saying
nothing about the rest, because "nothing to do" and "cannot see anything"
produced the same silence.

Nothing was lost; archiving is reversible and the pass has been effectively
inert. But it means any ranking built on this data would have been ranking noise.

What changed: a new suggestion-only pass reports on the **whole** library,
including the skills the automatic one can't see, with "untracked" as an
explicit outcome rather than an absence. The six-hourly job now logs what it
cannot age. The automatic pass keeps exactly the conservative scope it had —
widening it would archive a dozen skills on the next run, and that is not a
decision for a background timer to make quietly.

One related thing worth knowing: past 24 skills, the index the model reads is
trimmed by recency. A skill that falls off it can't be seen, so isn't used, so
stays off — the same feedback loop we ruled out for memory. Harmless at thirteen
skills. Worth fixing before the library grows into it.

## 2026-07-28 (W3 step 5) - The step as written was a no-op, and the one real gap

The plan's step 5 was "canary additive injection, deduped against the existing
block". Read against the source, that instruction cancels itself out.

The memory block is not a *selection* from the corpus — it **is** the corpus.
`render_prompt_block` renders every `memory` and every `user` entry, uncapped,
and an over-budget write is refused rather than evicting anything. Entry-scoped
retrieval — the thing step 4 measured at 41% cheaper — ranks over exactly those
two kinds. So retrieval can only ever find things the block is already showing.
Dedupe against the block and nothing is left.

There is a test for this, and it is the useful kind: turn the dedupe off and it
injects precisely the two entries already sitting in the prompt.

Worth being plain about what that means. The additive-then-replace ladder only
works if the new source knows something the old one doesn't. Here it doesn't.
So "broaden additively" and "remove the block" aren't waiting on more canary
data — they need a different corpus shape entirely.

**One real gap did survive the arithmetic, and that is what shipped.** The block
is built once, when a session starts, and then frozen. Anything saved after that
— by the background learning loop, by a second session you have open, or by the
agent's own memory tool — is in the database and not in the prompt until you
restart. Leave a desktop or voice session running for an afternoon and it will
sit there next to things it has already written down and cannot see.

The canary fills that, and only that. Off unless `REGENT_MEMORY_CANARY=1`, a
600-character ceiling on the note it actually renders, whole entries or none,
and each entry at most once per session.

What it is *not*: proof the model hasn't seen the content. A memory the learning
loop distilled from this conversation was distilled from text still sitting in
the conversation. Matching is exact-substring, so a reworded fact reads as new.
And the "reference data, not instructions" wrapper is a mitigation, not a
boundary — for anything written after the freeze it genuinely does widen the
window in which a poisoned entry can reach a live session.

## 2026-07-27 (W3 step 4) - Scoped to the right kinds, retrieval is 41% cheaper

Step 3 found retrieval would cost 2.59x the memory block it was meant to
replace, and blamed `constitution` — content the block never carried, taking
half of every selection. This tests that diagnosis.

Same corpus, same 12 queries, retrieval scored only on the kinds the block
actually holds:

| | Unscoped | **Entry-scoped** |
|---|---|---|
| Mean injection | 4,952 chars | **1,748** |
| vs the 2,947-char block | 1.68x | **0.59x — 41% cheaper** |
| Coverage | 83% | **100%** |

The diagnosis held exactly. Scored on its own kinds, retrieval is what the plan
hoped for: cheaper *and* complete. It also knows when to say nothing — "capital
of Portugal" and "airspeed velocity of an unladen swallow" both return "No
stored memory matched."

Measured **offline, with no model calls** — retrieval is deterministic given the
corpus, so this is a committed, re-runnable test rather than a paid traffic run.

Read it with its limits: 12 queries on one corpus, and I wrote those queries
knowing what was in it, which flatters recall. "Coverage" here means reached at
least once across the set, not reached *when relevant* — an entry surfaced by an
unrelated question still counts. That is enough to justify adding retrieval
alongside the block. It is not yet enough to remove anything.

## 2026-07-27 (W3 step 3) - The measurement says don't

Ran the shadow instrumentation over 12 real turns against a copy of the live
memory corpus. The question it exists to answer: would automatic retrieval cover
what narrowing the always-injected block would remove? **No.**

- The static block costs **2,564 chars** every turn.
- Retrieval would have injected **6,631 on average — 2.59x more**, not less.
- It reached only **83%** of the block's entries across 12 turns. Two never
  surfaced at all, so narrowing today would silently drop them.

The cause is specific and fixable, and it is not the ranking: **half of every
selection goes to `constitution` content**, which hits its anti-flood quota on
every single query. The static block carries none of that — the constitution is
always-on by its own path. So retrieval spends half its budget re-injecting
something already present, competing with the very entries it is meant to
replace.

So the memory work does **not** advance to the canary step. The next move is to
scope block-replacement retrieval to the entry kinds and re-measure. Until that
number exists, the block stays exactly as it is.

This is the plan's own gate working as intended — the sequence was designed so
that a bad idea gets caught by measurement instead of by a regression.

## 2026-07-27 (W3 steps 1-2) - Measuring the memory path before touching it

Regent injects its whole memory corpus on every turn, whatever you asked. The
live store is at 75% of its ceiling with six entries, so this gets worse on its
own. The rule the plan sets is that nothing gets narrowed until retrieval is
*shown* to cover what narrowing would remove — so this change only watches.

It injects nothing, removes nothing, and changes no behaviour.

- Records what the always-injected block costs per session — entries, chars,
  percent of budget.
- Records, per turn, what retrieval *would* have returned, including the
  candidate set rather than just the selection. "The top five looked right" says
  nothing about what ranked sixth.

Two things had to be true for the data to be worth anything, and both are
tested. It must not **touch** what it measures: real retrieval bumps
`access_count`, and a shadow pass that did the same would manufacture the exact
feedback loop this work exists to avoid — injected entries collect hits, hits
get read as relevance, and the ranking ends up justifying itself. And it must
not **slow** what it measures, so it runs off the turn path entirely.

Off unless you set `REGENT_MEMORY_SHADOW=1`. Logs ids and scores, never memory
content — it lands in a log file, and the content is yours.

## 2026-07-27 (W6) - The other half of the supply chain

Rust advisories have gated CI all along. Nothing watched the JavaScript: 52
direct npm dependencies across four workspaces, four bun lockfiles, 11 Actions,
and no dependabot. The first scan found real problems, which is the point.

- **The Desktop app carried a high-severity React Router CSRF advisory**
  (RSC-mode bypass). The fix is a major version bump with migration work, so it
  is accepted rather than rushed — with an owner, a review date, and a written
  reason it does not apply: the advisory needs RSC mode, and Desktop is a Tauri
  app using the router purely for client-side navigation. No server, no action
  endpoint, no route for a cross-site request to reach.

- **regent-web had 13 advisories, 7 of them high. Now zero.** A
  compatible-range update cleared nine; the remaining four were transitive
  through `next` (an old postcss and a pre-0.35 sharp) and are pinned via
  overrides. Typecheck still passes.

- `bun audit` now runs for all four workspaces in the same CI job as
  `cargo audit`, with no `continue-on-error` — the same treatment. Verified by
  running the exact commands CI runs.

- Dependabot covers cargo, Actions and all four npm workspaces, grouped so one
  maintainer isn't handed fifty PRs a week. Security updates stay ungrouped so
  they arrive on their own.

- The existing RUSTSEC ignore finally gets an owner, an expiry and a
  compensating control, which is what the plan asked of every accepted advisory.

Still open: the 11 Actions are pinned by mutable tag rather than SHA. And a
correction — the plan's "container images" item has nothing behind it: there are
no Dockerfiles in the repo, only the user-supplied sandbox image.

## 2026-07-27 (W2) - Failover stops amplifying the outage it was meant to survive

On 07-26 Regent saw **421** rate-limited responses against ~50 provider
selections — 81 in a single minute. Every one of them was a chain hop. Failover
was multiplying the outage roughly 8×, not surviving it.

- **The multiplier was the in-place retries, not the walk.** Every adapter uses
  `max_attempts: 3`, so a three-provider chain costs nine HTTP calls per turn —
  which is the 8.4× that was measured. A 429 now gets **no in-place retry at all
  when the provider sent no `retry-after`**: any backoff we pick is a guess, and
  guessing at a provider that just said stop is the whole amplification. It gets
  one retry when the provider *did* state its wait, since then we know exactly
  when to come back. 5xx and network errors keep the full budget — those are the
  transient blips retries were designed for. For the chain that actually
  stormed, that is nine calls down to three.

- **The walk is bounded too**, to the first provider plus 2 hops. This is
  overload control, **not** an availability guarantee: on a cold chain,
  `[fail, fail, fail, healthy]` strands the first request, and only the next one
  — now holding cooldown state — reaches the healthy member. A first draft
  claimed the cap "never costs us a reachable provider" while its own test
  demonstrated the opposite; the co-audit caught it and both the comment and the
  test now state the trade plainly.

- **A 429 is now cooled for as long as it asked for.** Every failure used to get
  a flat 30 seconds, so a provider stating a 90-second wait was hit again at 30.
  A *server-stated* wait is capped at 5 minutes so a hostile header cannot park a
  provider; a locally configured cooldown is the operator's call and is not
  capped — a first draft truncated that too, silently overriding anyone who
  asked for longer.

- **When every provider is cooling**, the chain still makes one best-effort
  attempt — but on the member closest to recovering, rather than whichever
  happened to sit last in the chain.

- Each exhausted walk now logs how many providers that single request actually
  cost, which is the denominator the aggregate 429 count hid.

**A correction to our own record.** The plan said `Retry-After` was "read zero
times, ever". That was inferred from logs and is wrong about the source: the
retry loop has always preferred a server-stated `retry-after` over its own
backoff, with a test covering it. The header never appeared in the logs because
those providers do not send it. The real gap is narrower — the parser accepts
numeric seconds only, so the HTTP-date form is dropped, and provider-specific
reset headers are not read at all. Both are now recorded in the plan as open.

## 2026-07-27 (W1) - Jobs that survive a restart, and a "done" that has to mean something

Background work was tracked in a process-global `Vec` in memory, and its outcome
was one of two words. Both are now wrong on purpose.

- **A restart silently dropped every running job.** You were told "I'll report
  back"; the process died; nothing ever came. Jobs are now durable rows
  (schema **v10**, additive). At boot, anything the previous process left
  running is marked `interrupted` and reported as unfinished — never as done,
  never as failed, with an offer to start it again.

- **Any text a background agent returned counted as success.** Including text
  describing its own failure. Completion is now **four separate facts** —
  process completed · artifact produced · result validated · outcome achieved —
  and the terminal state is derived from them rather than asserted.

  Nothing in Regent validates a job's output, so **no path reaches "succeeded"
  today**: background and cron jobs land on `inconclusive` and are reported as
  "NO VERIFIED RESULT", with the agent's own account kept verbatim as a claim
  you can read rather than a fact the system asserts. A first draft did infer
  success — from "an artifact exists and the report is non-empty", and for cron
  from "the reply is non-empty". A read-only co-audit called that the original
  defect wearing a new name; it was right ("I couldn't reach the API" is a
  non-empty reply), and both were removed. Expect more hedging. It is accurate.

- **A worker can no longer close somebody else's attempt.** Completion is fenced
  on the attempt number, so a process declared interrupted at an earlier boot
  cannot return late and overwrite a newer attempt's outcome. `max_attempts` is
  enforced in the same conditional UPDATE, and the DB carries `CHECK`
  constraints on every state and fact value.

- **Overlapping work collapses instead of stacking.** Idempotency is a partial
  unique index over live jobs, so a re-fired `background_task` returns the
  original job and a cron tick firing over a still-running execution is refused.
  Twins were what kept reporting "still running" after the real job had ended.

- **Cancellation and deadlines are enforced, not just displayed.** A job past
  its deadline is stopped and recorded as such; a cancel request is observed by
  the runner within 15s.

- Cron executions ride the same ledger via a decorator at the composition root —
  the plan's W7, without a second ledger. Attempt history, artifacts, and the
  job's session id (its transcript, i.e. the evidence) are recorded per job.

A bug worth naming: row ids were first derived from the idempotency key, which
is released when a job finishes — so the next run of the same cron job collided
on the primary key and wedged the schedule permanently after its first failure.
Caught by the cron test, fixed, and pinned by its own regression test.

See [ADR-043](../adr/ADR-043-job-ledger-and-verified-completion.md), which also
lists what the co-audit found and this change does **not** fix — chiefly that
job delivery is global and unscoped (safe only while Regent is single-user), and
that idempotency keys are `kind:label`, so generic labels collide across
sessions.

## 2026-07-27 (later) - Regent gets its shell back, and the gateway loses one it should never have had

One overloaded boolean, three call sites, two live defects and one older hole.

- **No ordinary session could run a command.** `ToolContext::is_sandboxed()`
  answers "are paths jailed to the working tree". `terminal` was reading it as
  "is this input untrusted" and refusing a local shell. Fine while the jail was
  rare; `64aad1f` made it default-on for everyone. For a day there was no
  `npm install`, no build, no test, no verify, anywhere. Regent wrote itself five
  skills to work around the shell it had lost — one of them recording five
  recurrences of a single job, each ending "I'll report back" with nothing
  delivered, and another asserting `background_task` escapes the jail (it does
  not, and the first skill says so).

- **Every `memory add` silently queued instead of saving.** Same boolean, same
  misreading, second call site: `memory` staged local writes for approval as if
  they had arrived from a webhook, and refused `replace`/`remove` outright. This
  was not in any report — it surfaced from auditing the first fix.

- **An inbound chat message had a full local shell on the host.** The gateway is
  a second composition root and never got the rule: it built a bare
  `ToolContext::new`, unsandboxed and unmarked, then registered the deacon's full
  toolset for parity. Found by a read-only co-audit of the fix, not by the fix.
  Older and larger than the regression above.

  The fix splits the two questions. `is_sandboxed()` keeps meaning "paths are
  jailed" and stays default-on; a new `is_untrusted()` means "this turn came from
  outside the owner" and is set only for external ingress and explicit
  `REGENT_SANDBOX`. Opening your own repo is not a trigger. See
  [ADR-042](../adr/ADR-042-trust-is-separate-from-the-path-jail.md), which also
  records what this deliberately does **not** contain: `npm install` and
  `cargo build` still execute repo-supplied code on the host, so scope
  confinement remains a behavioral policy, not an enforced invariant.

  Three false-constraint skills archived (never deleted; verbatim copies in
  `docs/incidents/2026-07-27-jailed-shell/`, alongside seven earlier versions of
  the same coping pattern already in `.archive`). Two more that carried genuine
  content were patched in place rather than archived.

## 2026-07-27 - A day of logs, read properly: eight defects and a corrected premise

957 warnings in one day, clustered by shape rather than skimmed. Every item below
is a root cause, not a symptom patch.

- **Opening a folder or a past session stalled, sometimes to a 30s timeout.**
  `attach_browser_if_configured` runs on the blocking path of every
  `session.create`/`session.resume` and had no timeout of its own: the MCP
  transport builds its client with reqwest's default (none), and on an empty
  inbox `receive_message` GETs the endpoint and reads the body to completion - an
  SSE endpoint's body never completes. Measured with the server down: **2.36s per
  session build; 0.00s after**, once bounded at 3s with a 60s backoff.

- **The learning loop was dead.** 93 background reviews failed in one day with
  `HTTP 402 ... You requested up to 65536 tokens, but can only afford 31441`.
  Nothing in the turn path ever set `max_tokens`, so a metered provider
  pre-authorized credit for the model's entire output ceiling and refused the
  call. Reviews now cap at 4096; chat turns stay uncapped so a long answer is
  never clipped. This was the mechanism behind "Regent doesn't remember".

- **Failover was silently off, and the cause was bigger than it looked.** The
  deacon never merged `.env` at boot. Fixing that exposed the real defect:
  `key_tool::env_path()` reads `REGENT_HOME` from the environment, but
  `regent_home()` only READS it and falls back to `~/.regent` without ever
  setting it - so for any deacon whose parent hadn't exported it, the boot merge,
  `run_turn`'s live re-merge (the "keys apply this turn, no restart" behavior),
  and `manage_keys`/`env_var_status` all no-opped. Now published once at boot:
  `merged credentials from .env at boot merged=6`, and "chain unresolvable; using
  single provider" is gone.

- **A torn `.usage.json` wiped the whole usage ledger** (8 times in a day). The
  corruption is always `trailing characters`, so the leading object is intact;
  resetting threw away the 30-day window adaptive tiering ranks tool residency
  from. A wipe re-defers every tool, which the model claws back through
  reveal-on-stuck - **129 reveals the same day as the 8 wipes**. Same bug, two
  faces. The readable ledger is now salvaged; only unreadable-from-byte-one
  starts over.

- **"Still running" after the job had finished.** The task board had no dedupe,
  and the doom-loop guard caught `background_task` re-firing 4 times in a day -
  each call landing before the guard tripped added another row for the same work,
  so one job finishing left its twins reporting STILL RUNNING forever. Same label
  now reuses the row, plus a 45-minute staleness bound (`finish_task` only fires
  when the job returns, and under a 429 storm it may never).

- **Regent appeared to open chats with itself.** `background_task`/`code_task`
  children were stamped source `deacon`, indistinguishable from a real chat, so
  each landed in the session rail. They now carry their own sources, filtered
  from the rail; schema **v9** retro-stamps the ones already on disk (nothing
  deleted). `session.created` still fires for every birth - `regent code --yes`
  builds its auto-approve allow-list from it, and withholding plan births would
  strand unattended runs on the 120s approval timeout.

- **Attachments and editor context rendered as prose inside the user's bubble.**
  The deacon appends `[attached file: ...]` and `[The user ...]` to the prompt it
  stores, so replaying a session replayed the plumbing. Both are parsed back out
  and shown as capped chips above the message, live and replayed alike.

- **Board tracking is now unconditional** across ~30 task categories (owner
  call), with `kanban` no longer deferrable - a tool the prompt requires every
  turn cannot sit behind a `load_tools` hop weak models skip. The SPL catalog
  gate moved 2.95k -> 3.15k deliberately, after trimming the category list out of
  the tool description; that gate exists to catch accidental growth.

- **Butler diagrams**: an unfenced leading spec - what weaker voice models emit -
  could never match the trailing-object scan, so those diagrams silently never
  fired. An explicitly named type now overrides the content heuristic. Titles
  left the mermaid source: only four of ten types could carry one and the Butler
  stage already drew its own, so those four rendered it twice.

- **Workspace tree** now shows a skeleton while a repo lists (it had no loading
  state at all, so the explorer sat blank then snapped).

- **Self-learning (P3 of `docs/plans/regent-superiority-plan.md`)**: the
  reviewer now refuses to persist anti-lessons - negative capability claims
  ("the browser tool doesn't work"), environment state someone can change,
  transient errors that resolved, one-off narratives. Ported from Hermes, whose
  own comment names the failure: such claims "harden into refusals the agent
  cites against itself for months after the actual problem was fixed."

**A premise corrected.** An earlier claim that Regent had "semantic retrieval by
default" was wrong on the path that matters: `render_prompt_block` injects
*every* memory entry each turn, and the caps (`2_200`/`1_375`) are byte-identical
to Hermes's. On that axis the two are the same system with the same ceiling - and
this machine sits at 75% of it with six entries. P1/P2 of the plan address it;
P1's original design was found unimplementable during execution (it rested on a
pinned/unpinned split that does not exist in the data) and is recorded as
redesign-required rather than improvised around.

## 2026-07-25 (a) — Honest progress: recovery, readiness, and turn state that survives

Five reports, three root causes — and in every case the backend was healthier than
the interface admitted. `regent` died on `write health: EPIPE: broken pipe` in a
fixed-width panel. The status bar said **Voice ready** while Butler sat on
**Connecting** (`voice-server.log`: two `deacon didn't answer on stdio in 30s`
against a Jul 16 pinned binary). A 210-second turn (session `9720429d…`) looked
frozen — its time went to provider empty-stream retries and failover, while the
`regent` tool itself answered instantly. Leaving a chat mid-turn stopped even the
ellipsis, though the turn kept running to completion in the store.

- **The CLI recovers the startup handshake instead of dying on it.** A candidate
  that passes its health probe and then dies before first use no longer surfaces a
  raw transport error: the dead client is closed, a fresh candidate is chosen with
  the failed path excluded, and the health check is replayed once. Only `health` is
  ever replayed — replaying a prompt, session create, config write, or tool call
  could repeat a side effect the deacon already performed. A second transport
  failure returns one actionable startup sentence, and a closed client never
  reconnects. The error panel now sizes to the live terminal and clips its own
  border title, so the reason fits the window instead of a fixed outline.
- **"Voice ready" means the whole Butler path.** Readiness now includes the voice
  server's agent note, not just warm ASR/TTS, so a reachable-but-agentless server
  can no longer show green. The voice server also stopped trusting
  `REGENT_DEACON_PATH` blindly: it walks the same ordered candidate list as the CLI
  and Desktop (override → exe sibling → newest `target/{release,debug}` → PATH),
  health-probes each, and kills and reaps losers so no orphan competes with the
  winner. Per-candidate ceiling is 15s, matching the CLI. `/call/session` is
  bounded at 20s, so a stuck spawn ends in a stated reason with the mic released
  rather than an endless spinner. An older server that omits the agent note
  degrades to the legacy contract instead of pulsing amber forever.
- **A running turn stays visibly running across navigation.** Turn activity is
  projected from `turn.started` and tool activity — not only from the first
  streamed delta — into the process-lifetime bus, so leaving chat and returning
  restores the pending indicator, elapsed timer, and Stop control, and the busy
  gate still blocks a duplicate send. A failure that completed while the route was
  unmounted is replayed once from per-session bus state instead of vanishing.
  Partial delta text streamed while unmounted is deliberately not replayed; the
  final persisted reply is. Provider waits are unchanged at 120s: slow first
  tokens are legitimate, and the defect was the silent interface, not the ceiling.
- **Revealing deferred tools is now accounted, not silently repeated.** Reveal-on-stuck
  grows Tier-0 tool definitions on purpose, but it never said so: the turn carried
  no `cache_reset`, the stable-prefix baseline was never rebased, and every later
  turn in the session re-reported the same `cache_bust: tool_definitions` (four
  identical warnings in the live log). The reveal now reports `cache_reset:
  "tiering"` and rebases the baseline inside the turn — covering failed turns too,
  since the next turn clears the attribution. It outranks the history-side reasons
  so a concurrent routing or compaction reset cannot hide it. Session profile is
  untouched: this is catalog recovery, not ADR-038 light→full escalation.
- **Butler stops leaving the caller in dead air.** The bridging lines only ever
  measured *brain* silence, but the caller hears *audio* silence, and those
  diverge: live turns show the first token at 1.26–2.1s and the first audio at
  3.62–7.04s, so tokens were streaming — fillers stayed quiet by design — while
  the caller heard nothing for seconds. The bridge now keys on first audio, so one
  pre-synthesized line covers exactly that gap at no synthesis cost. Timeouts,
  keepalives, and the per-gap cap are unchanged.
- **A thinking pause no longer cuts the caller off.** The endpoint was one fixed
  ~700ms silence window, so pausing a few words in ended the utterance, sent the
  fragment alone, and let the next fragment cancel its agent turn. A short
  utterance (under ~600ms of voiced audio) now earns ~1.2s of grace, while a
  complete sentence keeps the fast ~700ms endpoint — ordinary turns add no
  latency, and barge-in verification keeps the fast path deliberately, since a
  false cut there is expensive. The transcript itself cannot appear sooner: the
  local ASR is not streaming, so the utterance must end before text exists.
- **The boot splash is legible.** The one-word label was `text-sm` at 0.25 trough
  opacity — during a long start that reads as a frozen blank window. It is larger
  and holds a readable opacity floor through the pulse, on the same display face.

Existing prompt tiering was measured rather than changed: the constitution is
already vectorized except its always-on core, skills are index-first, and light
sessions defer most tools behind `load_tools`. A first turn's ~7.8k-token floor
(system 1.6k · capabilities 1.27k · persona 3.78k · memory 0.8k · skills 0.18k)
is real and pre-tool-schema; later smaller readings are the CLI's estimate, which
structurally omits tool schemas, or failover-driven compaction — not the resident
prompt shrinking. Reducing that floor needs its own measured pass.

Verified: `cargo fmt --all -- --check`; warnings-denied Clippy across the CI
workspace; full workspace tests; 53 voice-server tests including the new
candidate-fallback, orphan-reap, bounded-reason and dead-air-bridge cases; 2 new
reveal-attribution tests (one proving a failed reveal turn still rebases); 159
Desktop tests plus typecheck and production build; 9 Tauri tests; 103 CLI tests
plus typecheck, Biome and compile; Installer typecheck and build; version/protocol
parity. All shipping binaries rebuilt from this tree: deacon, voice server, CLI,
and the Desktop app. Not verified here: live voice/Butler and Desktop smoke, and
incremental icon re-embedding.

Known and deliberately unaddressed: `session_mix.rs` still hand-mirrors
`ESCALATION_TRIGGERS` in SQL (the 2026-07-17 (f) entry claims this was unified — it
was not; values currently match but nothing enforces it), and the voice server's
`ensure_agent` still holds its write lock across a spawn attempt, which the bounded
client wait masks rather than fixes.

## 2026-07-24 (a) — Backend recovery, dependency truth, and update notification

- **CLI/Desktop recover from stale deacons.** Both launchers now probe every
  deacon candidate, health-check before use, retain bounded fatal stderr, and
  fall through when an installed pin cannot read the current config. Desktop
  requests respawn one dead child under a single lock, so Retry actually
  recovers. This fixes the installed `0.1.0` deacon exiting on `model.review`
  while current `0.1.1` builds remained healthy.
- **Desktop dependencies match the app again.** The manifest accidentally
  reverted in `9980259` to an unused Tiptap/Cytoscape/Yjs stack while source and
  locks used the modern app. It now contains only imported packages at current
  stable versions, including MapLibre 6, React 19.2, Vite 8, Tailwind 4, and
  TypeScript 7. Bun is canonical; the stale npm lock is removed and CI now runs
  a frozen Desktop install, typecheck, tests, and production build.
- **Phase 0 update system.** Releases gain a same-run, hash-verified canonical
  manifest; CI blocks version/call-protocol drift. The deacon performs one
  cross-process-locked, ETag-cached, size-bounded official release check per
  home/day and exposes additive compatibility facts plus `update.status`.
  CLI/Desktop notices are fail-silent and link only the fixed official page;
  nothing downloads or installs yet.
- **Release backfills are tag-pinned.** Manual backfills now check out the
  requested tag before building, so current branch bytes cannot be published
  under an older release.

Verified: 18 focused update-check tests; full deacon tests and warnings-denied
Clippy; release/parity Python tests; CLI typecheck/Biome/91 tests; Desktop latest
install with empty `bun outdated`, typecheck/142 tests/Vite build, warnings-denied
Tauri tests/check, and no touched source file over 200 lines.

## 2026-07-23 (a) — Voice explainers, model cutoffs, secure installers, and safer calls

Three reports shared one theme: Regent did more work than requested, then hid the
real failure. The 17:02 Ferrari/Lamborghini voice turn built a malformed PPTX for
an explanation and spoke 43 seconds later. The 17:06 deck session expanded three
large search payloads plus 36 deferred schemas, hit a fixed 60-second read timeout,
and surfaced reqwest's misleading `error decoding response body`. Windows Search
could not find the GUI app, and the one-line installers had no artifact integrity
check.

- **Voice explanation stays inline.** Prompt schema v4 explicitly keeps
  explanation/comparison/history/overview replies in the existing inline diagram
  channel unless the user asks for a file. Resumed v3 sessions rebase once.
  SYSTEM_PROMPT and CAPABILITIES remain always-present Tier 0 segments; the
  constitution remains first in persona and is trimmed last, never tool-deferred.
- **Malformed documents fail before writing.** Nested section/slide/sheet/image
  fields now reject unknown keys, and PPTX layout validation names unsupported
  values. The exact `layout:"compare"` + `items/points` incident is covered. A
  previously malformed saved manifest now fails edit with the unknown field named;
  read/recreate that file rather than silently carrying lost content forward. The
  existing content-derived themes and dynamic renderer remain; no hard-coded
  comparison template or paused renderer redesign was introduced.
- **Slow first tokens get the full request budget.** OpenAI-compatible calls keep
  the 10-second connect and 120-second total timeout but no longer carry a second
  60-second read cutoff. Timeout/connect errors have stable classifications and
  actionable chat/voice messages.
- **Tool output is bounded.** Web snippets are capped at 500 characters per
  result; session recall defaults to 10, caps at 20, and caps each snippet. The
  12-source web-search policy remains. The 2026-07-23 ledger showed why this
  mattered: 123,041 input tokens/6 calls for the failed deck session and 244,898/
  14 for a one-song recall request.
- **Voice mutation is opt-in.** Default voice denies every approval-gated
  mutation (terminal, desktop/app/browser control, file edits); read-only vision
  remains. `REGENT_VOICE_FULL_CONTROL=1` restores blanket control. The public
  `VoiceScopedApprover` contract was preserved with the safer behavior.
- **Installer completion.** Release archives and GUI installers now publish
  per-asset SHA-256 sidecars; one-line installers verify before extraction,
  carry pinned v0.1.1 digests for the sidecar rollout, and safely fall back to
  source rather than run an unverified archive. Windows
  ffmpeg is pinned to a versioned, hash-verified build; macOS/Linux use package
  manager guidance. Interactive installs start CLI setup automatically.
- **Windows app discovery/uninstall.** GUI Setup always creates a Start Menu link
  (independent of the Desktop checkbox), removes it on uninstall, and keeps the
  existing escaped-path boundary. The one-line Windows uninstaller now stops
  `Regent.exe`, preserves raw PATH expansion/type, clears `REGENT_DEACON_PATH`,
  and broadcasts the environment change. Small Setup headers use readable
  Archivo semibold while the large Chorus wordmark stays unchanged.
- **Docs/audit.** README and Quickstart now include PowerShell and cmd.exe install/
  uninstall commands, exact one-line vs GUI locations, GitHub GUI installer links,
  data-preservation behavior, and the unsigned-macOS limitation. The evidence-led
  security/completeness report is `docs/audits/2026-07-23-security-completeness-audit.md`.

Parent review preserved public/runtime contracts and left all 51 touched/new
source files at 200 lines or fewer. Automated verification is green: workspace
format + warnings-denied Clippy; the required agent/tools/providers/deacon package
tests and final workspace test (voice server excluded); 9 GUI-installer Rust tests
with warnings denied; installer UI typecheck/build; full CLI typecheck, Biome,
71 tests, and compiled binary; real-browser PDF/PNG rendering; 18 POSIX and 30
Windows hermetic installer checks; plus `git diff --check`. Earlier focused runs
also covered 46 voice-server library tests and 17 computer-use tests. The live
Butler incidents and destructive Windows install/uninstall smoke remain manual.

## 2026-07-21 (a) — Documents: every file Regent makes looked the same

Owner reported that presentations, documents, PDFs and spreadsheets all come out
in one generic style — a regression in feel from the era when the model wrote a
`.py` script per document and could design anything it liked. Reading the code,
the complaint was literally true for half the formats:

| Format | Design that varied before this change |
|---|---|
| PPTX | theme = **1 of 5** hashed presets × layout |
| PDF | theme = **1 of 5** × one HTML template |
| DOCX | **none** — `docx.rs` never received a `Theme` |
| XLSX | **none** — `xlsx.rs` never received a `Theme` |

Waves 0–4 built the knobs (custom palettes, seven layouts, keyless images) but
left them opt-in, and W4 already established that the models mostly don't set
them. A knob nobody turns is not variety. So the **defaults** changed, rather
than the schema growing:

- **`palette.rs` (new) — the default palette is generated, not picked.** A hue,
  a saturation, and a font pairing derived from the content seed replace the
  five-preset lottery, where one document in five looked like another. Colors
  are built in HSL and the accent is darkened by real WCAG relative luminance
  until it can carry the cover text — a fixed HSL lightness is not enough, since
  yellow and blue at equal lightness are nowhere near equally bright. That clamp
  is derived from the AA ratio, not eyeballed, and a test sweeps all 360 hues.
  Deterministic, so an `operation: "edit"` re-render keeps the same design.
- **`docx.rs` — Word is themed at last.** Title in the cover color, headings in
  the accent, body in the theme's text color, both faces from the pairing. This
  is the single most visible part of the complaint: every Word file Regent had
  ever written was the same black Calibri.
- **`xlsx.rs` — Excel too.** The header row takes the accent as a solid fill
  with cover-colored text, is frozen so it stays put while scrolling, and columns
  are widened to their content instead of sitting at Excel's default 8.43 with
  text visibly truncated.
- **`synth.rs` — all four writers now receive the resolved theme** (the two
  native fallback writers carry their own visual system and ignore it).
- **`deck.rs` — the layout picker stopped defaulting everything to `content`.**
  It sent every non-cover, non-image slide there, so an unhinted deck was a cover
  plus N identical bullet slides — the biggest single cause of "static". A titled
  slide with no bullets is now a `section` divider; three to six short parallel
  bullets become the `grid` card layout; prose stays in `content`, which has the
  width for it. No rule invents a `split` or `chart`: those need a visual to fill
  the other half, and a blank column reads as broken, not designed.
- **Steering** (`documents/SKILL.md`, tool schema) now says omitting `theme` is
  safe rather than second-best, and documents the Excel header and the inferred
  layouts.

Tests: `palette.rs` (60 documents → >40 distinct looks; all 360 hues legible;
body contrast ≥ 7:1; stable across re-renders), plus round-trips proving Word
carries `<w:color>`/`<w:rFonts>` and that two unrelated documents no longer
render identically, and that Excel's header is filled and frozen. 255/255
`regent-tools` tests, clippy `-D warnings` and fmt clean.

The catalog presets and custom palettes are untouched — a named or model-designed
theme still wins. Only the fallback changed.

## 2026-07-20 (l) — Chat: drag and drop files onto the conversation

Dragging a file into the chat did nothing, silently. The cause was not missing
UI code — it was `dragDropEnabled`, which **Tauri v2 defaults to true**: the
Rust side captures the OS drop and the webview is never dispatched a `drop`
event, so no amount of frontend handling could have worked. Nothing in the app
listened for Tauri's native drag-drop event either, so the drop was simply
swallowed.

- `tauri.conf.json` — `dragDropEnabled: false` on the main window, handing file
  drops to the webview as real `File` objects.
- `useFileDrop.ts` (new) — window-level drag/drop. Files dropped **anywhere in
  the window** attach, which is how people actually drop into a chat; the
  narrow composer bar would have been a frustrating target. Uses enter/leave
  depth counting so the overlay doesn't flicker as the cursor crosses child
  elements, and ignores non-file drags (text selections, links).
- `Composer.tsx` — a dashed "Drop to attach" overlay while dragging;
  `pointer-events-none` so it can't intercept the drop it advertises. Dropped
  files go through the **same** `addFiles` path as the paperclip: same 20 MB
  cap, same removable chips, same send path.

Default-action suppression stays active even while a turn is running (when
attaching is disabled): an un-guarded webview NAVIGATES to a dropped file,
which would discard the running app.

**Requires a Tauri rebuild** — `tauri.conf.json` is compiled in, so restart
`bun tauri dev` rather than relying on the frontend hot reload.

## 2026-07-20 (k) — Butler: the barge duck could outlive its verification and silence the whole call

"Stuck on Listening" again — and again with the tell that **typed turns worked
fine**. Root cause: a leaked duck, not the VAD.

A suspected barge ducks the reply to 15% and sets `s.verify`, expecting
`handleBusyFrame` to capture to an endpoint and POST it. But `handleBusyFrame`
only runs while `s.busy`. If the reply **finishes naturally** before that
endpoint fires, `s.busy` flips false, the verification is orphaned — never
posted, never cancelled — and **nothing un-ducks**. `playGain` stays at 0.15
for the rest of the call, so every later reply is effectively inaudible and
Butler reads as answering silently / stuck. `submitText` calls `cancelVerify()`
on its way in, which is exactly why typing appeared to fix it.

- `callLoop.ts` — when a voice turn ends owning the turn, a still-pending
  `s.verify` is cancelled (aborts + un-ducks) instead of being abandoned.
- `bargeIn.ts` — the hung-turn watchdog reset now un-ducks too; `resetCapture`
  cleared `s.verify` but only the sink knows about the gain.
- `callLoop.ts` — `verifyTurn` now aborts a previous in-flight verification
  instead of dropping the reference. Barge detection re-arms as soon as
  `s.verify` is handed over, so a second suspicion can overlap the first, and
  an un-aborted one could still promote and seize a turn that had moved on.
- Test: `duckLeak.test.ts` (the watchdog path), plus the existing barge suite.

Every duck release path is now accounted for: mute, dispose, typed turn,
watchdog, noise verdict, promotion, self-echo rejection, and natural turn end.

## 2026-07-20 (j) — Butler: one content window per turn; test files are type-checked at last

- **One song request opened a wall of windows** (`domain/content.ts`). Every
  promotable link in a reply (YouTube video, image) got its own floating
  window over the call — so "Home by Flo Rida", whose search returns a page of
  video results, opened up to eight at once. Butler HANDS you something;
  handing over eight is dumping. Promotion is now capped at one per turn: the
  best result opens, the rest are not discarded but fall back to the Results
  list, one click away. (Consistent with the existing `fetchTopicImage` path,
  which already hands over exactly one item.)
- **Test files were never type-checked, and editors flagged every one.**
  `tsconfig.json` excluded `**/*.test.ts`, so `tsc --noEmit` silently skipped
  all 22 of them while the IDE still checked whichever was open and could not
  resolve `bun:test` — a red error on a file whose tests pass. Removed the
  exclusion and declared the `bun:test` surface the suite actually uses
  (`bun-test.d.ts`). regent-cli gets these from a `@types/bun` devDependency;
  pulling the whole Bun runtime typing into a Vite/Tauri app just to name four
  test helpers is more than the job needs. `tsc` passes with the tests now
  included, so they are checked for the first time.

## 2026-07-20 (i) — Butler: "exit butler mode" works by voice; a place inside a country is centred

- **Saying "exit butler mode" now leaves Butler mode** (new
  `domain/exitIntent.ts`). Reaching for the mouse to close a hands-free
  surface defeats the point of it. Deliberately narrow: closing destroys a
  live conversation, so a false positive is far worse than having to repeat
  yourself. It matches only an explicit command whose OBJECT is Butler
  ("exit butler mode", "close butler", "end the call", "turn off butler
  mode"), or a bare unambiguous command with nothing else said ("exit.").
  "How do I exit vim", "close the map", "exit strategies for startups" and
  "what is butler mode" all stay put — covered by tests. The callback is held
  in a ref and kept out of the effect's deps, so an inline arrow from the
  caller cannot tear down and rebuild the whole audio graph each render.
- **A specific place inside a country sat off-centre** (`StreetMap.tsx`).
  `fitBounds` centres the BOUNDING BOX, but the marker sits at Nominatim's
  label point, which is not the box centre — the mismatch is worst for a
  large or irregular bbox, exactly the "place within a country" case. The
  bbox now decides only the SCALE (via `cameraForBounds`) while the camera
  centres on the pin, so what you asked for is in the middle at a fitting
  zoom. This also simplified the construction path: one `center`/`zoom`, with
  the settle-in animation doing the rest.

## 2026-07-20 (h) — Butler: barge-in feels immediate; a diagram after several places works again

- **Barge-in landed but lagged** (`useButlerCall.ts`). A barge confirms in
  ~300ms, but it cannot CUT the reply until the server's ASR has judged it —
  ~690ms of endpoint silence plus 0.4–2.6s of whisper (both structural: a
  shorter endpoint fragments turns, as a previous regression showed). Ducking
  to 15% left Regent clearly audible for that whole window, which is the delay
  itself. Ducking now drops to effectively silent (4%, ramped 60ms so neither
  edge clicks), so he *sounds* stopped the moment you speak while verification
  continues underneath; a noise verdict ramps him back. Cost: a false positive
  loses ~1s of explanation to inaudible playback rather than merely quiet —
  acceptable now that false positives are rare (residual echo veto,
  caller-level gate, self-echo check).
- **"Places, places, places, then a diagram" did nothing** — a regression from
  (f). `hasPlaceCandidate` does double duty: it also decides whether a place
  ask OWNS the stage, which suppresses diagrams. The loose follow-up matcher
  added in (f) accepts any short noun once the map is up, so "show me
  photosynthesis" registered as a place ask and blocked the diagram — while
  the geocode correctly resolved no such place, so the map did not move
  either. Neither surface appeared. The two roles are now separate: STRICT
  (explicit cue) owns the stage and gates diagrams, exactly as before (f);
  LOOSE only runs the geocode for an already-open map and holds the stage
  against a premature flip to voice while that lookup is in flight. Regression
  test covers the four phrasings.

- **Map centring reworked onto `setPadding`** (`StreetMap.tsx`). The centring
  added in (f) passed `offset` to the `Map` CONSTRUCTOR — but `MapOptions` has
  no such field (it is a camera option), so it was silently ignored: the
  no-bbox case was never centred, and under reduced motion never would be
  (TypeScript missed it because a conditional spread bypasses excess-property
  checking). Replaced with `map.setPadding`, which is persistent — so
  `fitBounds`, `flyTo` and the caller's own zooming all keep the place in the
  visible centre — and clamped so the reserved band can never swallow the
  frame and leave nothing to zoom into (≥160px of viewport at any height).
  Globe zoom is untouched: the lift only changes the camera's target latitude.

Desktop 133 pass · `tsc` clean.

## 2026-07-20 (g) — Butler: the barge-in ratchet, the phantom "speaking", and the late diagram

Three faults, all with the same tell — they got *worse the longer a reply ran*.

- **Barge-in degraded over a call — a genuine ratchet** (`domain/echo.ts`).
  The post-warmup upward creep fired on ANY energy the echo model could not
  explain, which is exactly what a caller talking over Regent produces. Every
  second of talking-over inflated `coupling` toward a ratio that included the
  caller's OWN voice (~1%/frame, ~46% of the gap in 2s). `coupling` persists
  across turns and saturates at `COUPLING_MAX`, past which predicted echo is
  1.875× playback and no interruption can ever clear the gate again — so each
  failed attempt made the next one harder, permanently. Creep now requires
  positive evidence the excess IS echo (the residual still tracks the render
  envelope); a caller's voice does not track it and can no longer move the
  estimate at all. The AGC-drift case it exists for still re-converges — that
  test had used a *flat* envelope, which carries no signal to correlate and
  so cannot distinguish echo from a caller; it now uses a modulated one, as
  real speech is.
- **"It seems like it's stuck"** (`data/callLoop.ts`, `viewmodels/butlerPhase.ts`).
  `runTurn` announces `thinking` before the server answers — i.e. before
  `heard`, therefore before a barge-in verification is promoted — so the guard
  that protects the still-live turn correctly swallowed it, and nothing ever
  re-sent it. The UI kept showing the OLD turn's `speaking` with no audio and
  the previous answer still on screen, for as long as the new turn took to
  think. Promotion now re-issues `thinking`, and `thinking` clears the stale
  caption (a no-op for ordinary turns, which blank it at turn end).
- **The explainer diagram was slow** (`domain/fence.rs`, `application/turn.rs`).
  The turn loop emits `reply` only from inside its per-sentence loop, but a
  butler reply LEADS with its diagram spec and a fenced span yields no
  speakable text — so no sentence, so no `reply` line at all while the spec
  streamed. The client could not draw the diagram until the model had finished
  the JSON *and* completed a whole spoken sentence; and because the first audio
  waits for the diagram to be visible, that also delayed the voice. `FenceGate`
  now reports the delta that closed a fence and the loop flushes `reply` right
  then — the spec is complete at exactly that moment, so the diagram renders
  ahead of the first audio instead of behind it.

Desktop 132 pass · voice-server 46 pass · `tsc` clean.

## 2026-07-20 (f) — Butler: barge-in restored, the map follows the conversation, places sit in the visible centre

Three reported faults, three distinct root causes.

- **Barge-in never fired** (`domain/echo.ts`). The correlation veto compared
  the RAW mic envelope against the render envelope — but on speakers the raw
  mic carries Regent's echo *continuously*, so it tracks the render even while
  the caller is talking over him. `echoLikely()` was therefore true for
  essentially the whole reply and vetoed every attempt before it could duck.
  It now correlates the RESIDUAL (what gain-subtraction could not explain),
  which is the question that actually matters: subtraction working leaves ~0
  (the energy gate rejects that anyway); subtraction failing leaves echo that
  still tracks the render — the case the veto exists for; a caller talking
  over leaves THEIR voice, which does not track it at all. The
  un-subtracted-echo test still passes unchanged; the gap was that the only
  double-talk test used an unrealistically *flat* voice, so it never exercised
  this. Added a modulated one.
- **A second place never moved the map** (`data/geocode.ts` + sink plumbing).
  Place detection requires an explicit cue ("where is X", "X on the map") —
  deliberately, so ordinary chat can't hijack the globe. But that also means a
  natural follow-up ("what about Tokyo", "now Japan", "and Rome?") produced no
  candidates at all, leaving the globe pinned to the first place for the rest
  of the call. Follow-up cues are now recognised, but ONLY while the map
  already holds the stage — the conversation is demonstrably about places
  then. Guarded two ways, because the sync `hasPlaceCandidate` has no geocode
  backstop and decides stage ownership: a follow-up span must look like a NAME
  (≤4 words, not opening with a question word, pronoun, auxiliary or request
  verb), so "and how does it work" / "now explain the Krebs cycle" still route
  to voice/diagram. Both directions are tested.
- **The place sat behind the captions** (`StreetMap.tsx`, `MapBackdrop.tsx`).
  Both surfaces centred on the full canvas while the bottom of the stage is
  occupied by the phase label, captions, mic controls and this component's own
  legibility gradient (the lowest 28%). The street map now reserves that band
  in its `fitBounds` padding (and offsets the no-bbox centre case); the globe
  aims slightly south of the target, scaled by altitude and clamped so a polar
  target can't be pushed off-globe.

Desktop suite: 131 pass, `tsc` clean.

## 2026-07-20 (e) — Diagrams: edge labels stop colliding

Butler's diagram stage rendered overlapping, apparently-clipped edge labels
whenever a node had several relationships — a nameserver with "ask
authoritative NS", "returns IP A record" and "holds DNS records" all meeting
at it printed the three chips on top of one another.

Mermaid was running with no layout config at all. Dagre lays each edge label
out as a dummy node, so labels on edges spanning the SAME two ranks sit side
by side separated by `nodeSpacing` — at the stock 50 they overlap. Raised to
100, with `rankSpacing` only 50 → 62: the stage is height-constrained
(`max-h` on the svg), so vertical growth is paid for by scaling the whole
diagram — and its text — down, while there is horizontal headroom to spare
(`w-[82vw]` vs. a ~1000px layout). Fixing the axis the collision is actually
on costs no legibility.

Also retoned the label chips from mermaid's `#e8e8e8` — a bright cool grey
that read as sticky notes over the charcoal stage — to the app's own
`--surface` warm neutrals. Verified against mermaid 11.16's source that
`themeVariables` overrides do apply to named themes
(`themes[theme].getThemeVariables(userVars)`), not only to `base`.

## 2026-07-20 (d) — Butler: the two holes duck-and-verify left open for self-barge

Regent still cut himself off after `74e8f64`. Confirmed **not** a stale build:
the running binary was newer than the fixes, and `voice-server.log` showed
`[warm] 12 filler lines pre-synthesized` (a change from the same batch), so the
live process contained them. Two independent defects, both introduced or left
standing by duck-and-verify:

- **The echo estimator was reading the UN-ducked signal** (`useButlerCall.ts`,
  `speechClient.ts`, `callTurn.ts`). `74e8f64` inserted the duckable gain on
  the speaker branch only: `src → playAnalyser` (tap) and
  `src → playGain → destination`. The estimator's entire model is
  `mic echo ÷ what the speaker is emitting`, but its analyser sat *pre*-gain.
  So the instant a barge ducked playback to 15%, the mic level fell ~6.5×
  while the reported render stayed full — a ratio that reads as "coupling
  collapsed", passes the double-talk check, and is learned at FULL rate
  (coupling ~0.4 → ~0.09 within one ~700ms verification). On un-duck the real
  echo towered over the now-tiny prediction → immediate re-barge → duck →
  poison further: a self-reinforcing loop that worsened each cycle. The
  analyser now taps the gain's output, so it reports what is actually emitted;
  `playPcm` no longer takes a separate analyser argument.
- **Nothing checked whether the "interruption" was Regent's own words**
  (new `domain/selfEcho.ts`, wired in `callLoop.ts`). Every client guard is
  content-blind (energy, shape, caller-loudness, playback-correlation) and
  Regent's echo satisfies all of them; the server's ASR is an excellent
  speech-vs-noise judge and entirely blind to *whose* speech, so it
  transcribed his own reply and emitted a confident `heard` — which
  `promote()` took as proof, killing the reply **and** feeding his own
  sentence back to the agent as the caller's next prompt. The client alone
  knows the reply text, so `isSelfEcho` now rejects a verification whose
  transcript shares a verbatim 4-word run with what Regent is currently
  saying. Biased toward letting real barges through: "wait", "no, stop", and
  a genuine on-topic question share no such run, while ASR of real echo
  reproduces the reply nearly verbatim.

Tests: `selfEcho.test.ts` (echo caught through ASR punctuation/casing drift;
real interruptions and incidental shared words pass). Full Desktop suite: 128
pass, `tsc` clean.

## 2026-07-20 (f) — Butler: duck-and-verify barge — ASR judges interruptions, not the energy gate

Round three of live testing: (e)'s caller-level gate stopped birdsong, but the
session transcript showed the next escalation — `(shrieking)` and
`(baby crying)` turns. A loud crying baby is speech-shaped, sustained, at
caller-level loudness, and uncorrelated with playback: it legitimately defeats
every content-blind heuristic. Two root fixes:

- **Wrapper-based annotation rejection** (`domain/vad.rs`): whisper never
  wraps genuine user speech ENTIRELY in `(...)`/`[...]` — the wrapper itself
  is its noise label. Any transcript that is one pure bracketed annotation
  (incl. endpoint-truncated `[BREATH`) is now dropped, whatever the words
  inside; the per-label allow-list (a permanent whack-a-mole: birds, then
  shrieking, then baby crying) is deleted. Mixed transcripts
  ("(sighs) okay stop") keep their speech.
- **Duck-and-verify barge-in** (client): a confirmed barge no longer cuts the
  reply. It DUCKS playback to 15% (instant audible feedback), keeps capturing
  to the normal endpoint, and POSTs the suspect audio; the server gates it
  VAD→ASR *before* the agent is touched. Noise verdict → un-duck, the
  explanation continues unbroken. Real speech (`heard`) → the old turn dies
  and the verification stream IS the new turn (its `reply`/audio flow
  as usual). A real interruption lands ~1–2s later than the old instant cut;
  a false one now costs seconds of quiet voice instead of the whole answer.
  Plumbing: reply audio renders via a duckable GainNode
  (`PlaybackSink.out`/`duck`); verification state lives in `LoopState.verify`;
  mute/typed-turn/dispose abandon it (`cancelVerify`). The energy/shape/
  correlation/caller-level votes all remain as the TRIGGER — they just no
  longer execute the sentence.

## 2026-07-20 (e) — Butler: ambient noise can no longer cut the reply or fake a turn

Live test after (d): self-barge gone (echo-transcript artifacts absent, first
turn played out) — but the DNS explanation was cut mid-reply and the session
transcript shows the culprit verbatim: the next "user" turn is
`[Birds chirping]`. Sustained birdsong is tonal, continuous, and genuinely
uncorrelated with playback, so it passes every content-blind vote (shape,
sustain, echo veto). Two fixes:

- **Caller-level barge gate** (`loopState.ts`/`capture.ts`/`bargeIn.ts`): the
  loop now learns an EMA of the caller's own voiced-frame RMS (`userLevel`,
  reset on recalibration) and barge-in additionally demands
  `≥ 35%` of it. A real interruption is spoken AT the device near the
  caller's usual level; a bird through the window never is. Adaptive per
  mic/person — a quiet caller keeps a low bar. Tests: ambient-level input
  can't cut; caller-level input still barges.
- **Ambient annotations rejected server-side** (`domain/vad.rs`): whisper's
  `[Birds chirping]` passed the acoustic-annotation filter (no nature labels)
  and became a real conversation turn, derailing the reply it interrupted.
  List extended (birds, dog, rain, traffic, siren, chatter, TV, …); bare
  unwrapped words still pass as speech.

## 2026-07-20 (d) — Butler: gain-invariant echo veto — barge-in stops believing Regent's own voice

The self-barge SURVIVED the (c) estimator fixes on the reporting device —
log-verified on the new build (12-filler warmup line present, then a
`caller disconnected (barge-in / hang-up)` mid-reply, and the tell-tale next
turn: whisper transcribing the cut playback's tail as a quiet "Thank you."
hallucination). Root: ANY gain-model subtraction chases a moving target when
the mic runs AGC/noise suppression that reshapes gain mid-sentence — the
model lags, residual clears the gate, Regent cuts himself off.

- **Correlation veto** (`domain/echo.ts` + `data/bargeIn.ts`): echo TRACKS
  the render envelope; a real caller doesn't. `echoLikely()` keeps ~0.7s of
  mic/render envelope history and takes the best lagged Pearson correlation
  (lags 0–7 frames ≈ ≤300ms of acoustic + output-buffer latency); above 0.6
  the barge confirmation is vetoed regardless of gain. Silent/flat playback
  windows carry no evidence (variance + PLAY_ACTIVE guards), so barging
  during think gaps stays fully sensitive. The gain-based subtraction stays
  as the first line; the veto covers exactly the regime where it fails.
- **Sustained-interruption window** (`data/loopState.ts`): barge confirmation
  widened 3-of-5 (~130ms) → 5-of-8 (~215ms sustained in ~340ms) — a
  deliberate interruption sustains; the background clatter that was also
  cutting Regent off doesn't. Costs ~130ms of barge response.

Tests: echo correlation ×3 (lagged+gain-shifted echo → veto; steady caller
voice over modulated playback → no veto; no playback → never echo). Client-
side only — needs a desktop app rebuild (`tauri build`), no server rebuild.

## 2026-07-20 (c) — Butler: echo estimator root fix, endpoint vs. room noise, and real filler coverage

Voice cut-off persisted after the warmup re-arm (typed turns fine, mic-on turns
cut — so barge-in, the only mic-driven playback stopper), plus two new reports:
"stalls on Listening / not accurate at times", and dead air during tool-using
turns.

- **Echo estimator: the coupling could collapse but never recover**
  (`domain/echo.ts`). Learning was gated on the peak-hold envelope, which
  coasts through render gaps and echo-lagged onsets — frames that pair a high
  envelope with a quiet mic. Those frames "learned" the coupling toward 0 at
  full rate; the echo then exceeded the tiny prediction, learning froze as
  double-talk, and Regent barged over himself at the next sentence. Now
  learning runs only after LAG_SETTLE (3) consecutive genuinely-rendering
  frames. Also: LEARN_CEIL 0.8 → 1.4 (loud-speaker/AGC'd-mic setups with
  ratio ≥ 0.8 could never bootstrap at all), the post-warmup hard freeze now
  creeps upward at 1%/frame (an AGC/volume ramp re-converges in seconds; a
  real barge confirms in ~5 frames and can't ratchet it), and RELEASE
  0.75 → 0.85 (~260ms) to span buffered outputs (Bluetooth/WebView2). Tests:
  two new cases (gap+lagged onset must not collapse; gain rise re-converges).
- **Endpoint: shapeless noise no longer pins capture open** (`data/capture.ts`).
  Any frame above the (very low) sustain gate reset the silence counter unless
  a full 6-frame stationary window matched — variable non-speech noise
  (typing, clatter) reset it endlessly, holding capture to the 12s ceiling
  ("stalls on Listening") and padding the WAV whisper sees with noise ("not
  accurate"). Above-gate frames that fail the speech-shape vote now count
  toward the endpoint; a word's own fricatives last only a few frames before
  a voiced frame resets it. Test: `capture.test.ts`.
- **Fillers now cover the whole wait** (`turn.rs`/`synth.rs`). One filler per
  turn left minutes of tool work in dead air. Now: first spoken line at 2.5s
  (or the first 8s keepalive tick mid-reply), another every ~16s while the
  gap continues, max 4 per gap, then keepalives only. Four new lines
  ("Still on it." …) broaden the rotation; the warm cache pre-synthesizes
  all 12.
- **Stale test fixed**: `long_reply_speaks_three_sentences_then_one_handoff`
  still asserted the pre-7c42efd 3-sentence cap and had been failing against
  the shipped 12-sentence contract; now asserts cap+handoff at
  `MAX_SPOKEN_SENTENCES`.

## 2026-07-20 (b) — Butler: startup no longer lags the whole device; Regent stops cutting himself off

Two regressions reported after the filler-gate fix landed:

- **App startup pegged the CPU (~89%) and lagged the whole device.** The
  launch-time voice-server prewarm (engine load + whisper warmup inference +
  8 filler TTS syntheses — confirmed as the exact boot sequence in
  `voice-server.log`) runs multi-core ONNX work at normal priority, starving
  the UI/OS. Fix: `voice_spawn` (src-tauri `voice.rs`) adds
  `BELOW_NORMAL_PRIORITY_CLASS` to the creation flags — below-normal only
  bites under contention, so on an otherwise-idle machine (a live call)
  inference speed is unchanged. The deacon child inherits the class;
  it is network-bound, so that costs nothing.
- **Regent barged over his own voice on speakers.** Side effect of the
  filler-gate fix: the filler now plays immediately, consuming the echo
  estimator's one-per-turn warmup (~340ms), then a long think gap passes;
  when the answer finally plays, warmup is expired and the coupling sits
  frozen at what the short quiet filler taught (post-warmup learning reads
  the louder answer onset as double-talk and freezes) → predicted echo too
  low → his own voice cleared the barge gate every sentence. Fix
  (`loopState.ts` + `bargeIn.ts`): count busy frames with no clip playing;
  when playback resumes after >~1s of quiet (a real filler→answer gap, not
  a ~150ms sentence boundary the peak-hold already covers), re-arm the
  warmup via `echo.startReply()`. Test: `bargeIn.test.ts` (long gap re-arms
  once; sentence gap doesn't).

**GPU-first inference: evaluated, declined.** sherpa-rs itself hard-defaults
to CPU with the upstream comment "Other providers has many issues with
different models!!"; CUDA/DirectML also require rebuilding sherpa with those
cargo features (different bundled ONNX Runtime) plus matching drivers. The
priority fix addresses the actual complaint (contention, not total CPU);
revisit GPU only if ASR latency is still unacceptable after this.

## 2026-07-20 — Butler: the visual gate no longer strangles the filler line

**Goal:** find why Butler conversations feel delayed, especially camera/screen
turns ("analyze what you see").

**Root cause.** Explainer-shaped requests ("why…", "how does…", "explain…",
"tell me about…") create a visual-ready gate at `heard` time so the FIRST audio
chunk waits for the diagram. But when the first model token is slow (>2.5s —
i.e. every tool turn: camera_capture → vision_analyze is two extra LLM
round-trips plus a remote vision call), the server speaks a FILLER line
("Just a sec") with **no preceding `reply` line** — and the client gated that
filler. Result: the bridge line sat silent on the gate until the first real
reply (or the 12s fuse), then played **late and queued ahead of the actual
answer**. Slow turns got dead air *plus* an extra 1–2s of pointless filler
serialized before the reply — the reported "conversation has delays / camera
analysis is delayed" feel.

**Fix** (`features/butler/data/callTurn.ts`): the server always emits `reply`
before a sentence's audio, so audio arriving before any reply IS the filler —
play it immediately (it also flips the phase to `speaking`); the visual gate is
awaited once, on the first **post-reply** sentence, preserving diagram-first
ordering for real speech. Test: `callTurn.test.ts` (filler ungated / first
sentence still gated).

**Not code-fixed (architectural, documented):** camera/screenshare analysis
latency is dominated by the tool chain — ASR + LLM hop 1 (camera_capture
returns a path) + LLM hop 2 (vision_analyze → remote `google/gemini-2.5-flash`)
+ final answer hop. Merging capture+analyze into one tool would drop one full
LLM round-trip if this still feels slow.

Also lands the butler half of the file-size sweep this fix sits inside
(callLoop.ts split into callTypes/loopState/capture/bargeIn/callTurn;
useButlerCall split into butlerSinks/butlerPhase/butlerSetup/captureWatchdog —
from the parallel sweep session, all tests green).

## 2026-07-19 (b) — create_document: keyless slide images + a card-grid layout + de-static steering

Closes the "still static, and no images" gap. Root causes found by reading the
logs/config and a high-quality reference deck the same model (nemotron-550B) had
produced *by hand-writing a 32KB python-pptx script*: (1) documents literally
**could not get an image** — `image` only accepted a local `path` already on disk,
and no image model was wired, so the model never had a picture to reference; (2)
the model drove **none** of the design knobs — no `theme`, one flat `content`
layout every slide, no images — so decks came out uniform.

- **Keyless slide images (no API key).** A slide `image` now takes ONE of
  `query` (a few words → a commercially-licensed photo is fetched from Openverse
  and embedded), `url` (direct link), or `path` (local, as before). Fetches are
  cached under `<deck>/images/` so an edit reuses the same picture. A source that
  can't be resolved is **skipped with an `image_notes` entry — never fatal**; only
  a jail violation errors. New `create_document/images.rs` holds the search /
  download / hydrate / embed logic (moved out of `mod.rs` for cohesion);
  `model.rs` `SlideImage` gains `url`/`query` (path now optional); schema + SKILL
  updated.
- **New `grid` deck layout** — renders a slide's bullets as rounded **cards with
  accent number badges** (the "agenda/overview" look the reference deck used and a
  plain bullet list can't reach; a lone final card spans full width).
  `presentation.ts` `gridLayout` + `types.ts`/`deck.rs`/`mod.rs` enum + doc.
- **PDF reports can hold images too.** A `section` now takes the same
  `image: {query|url|path}` — hydrated to an inline data URI the themed HTML
  template embeds as a `<figure>` (the data URI is emitted `| safe` so the base64
  survives autoescape; `alt` stays escaped). Decks embed via PptxGenJS, reports
  via the HTML→Chromium path; DOCX / native-PDF fallback ignore section images.
  `SlideImage` renamed `ImageSource` (now serves both); `Section` gains
  `image`/`image_render`; shared `normalize_image` decodes/transcodes for both
  paths.
- **Steering to end "static"** (SKILL.md): actively drive the three variety knobs
  — a theme that fits the subject (custom palette encouraged), varied layouts
  (`cover`/`section`/`split`/`grid`/`content`/`chart`, not 15 identical bullet
  slides), and 3–5 keyless `image: {query}` photos per deck.
- **Also:** removed 76 skill dirs mistakenly copied from `~/.claude/skills` into
  `~/.regent/skills` (moved to `~/.regent/skills-backup-claude`); Regent only ever
  bundled 14 and never reads `~/.claude` — it just lists whatever is in its skills
  dir.

**Verified:** `cargo test -p regent-tools` — 243 passed / 0 failed (incl. new
executor tests: local-path slide + section images embed with no note; sourceless
slide + section images are noted and the file still builds; the HTML template
renders a hydrated section `<figure>`; `images::first_url` unit) · `clippy -p
regent-tools --all-targets` clean · `bun run typecheck` + `bun test
src/features/documents` (9 pass, incl. the grid layout) + `biome check` all clean.
Openverse reachability confirmed by a live query (240 results, direct JPEG URLs).

## 2026-07-19 (a) — create_document vision QA loop (background preview → see → fix)

- **The model can now look at what it made and fix it** — the top "majestic"
  lever from the frontier research (Anthropic's own deck skill renders → inspects
  → repairs). `create_document` gains `preview: true`: it renders a
  `<file>.preview.png` beside the output that the agent feeds to `vision_analyze`,
  then repairs with `operation: "edit"`. SKILL.md documents the create→preview→
  vision→edit loop.
- **Every preview is headless/background** — no window, no focus steal — because
  the user is on the machine. PDFs screenshot their own report HTML via
  `chromium --headless=new` (faithful to the PDF). Decks rasterize their first
  slide via `soffice --headless` **in an isolated LibreOffice profile** so a
  render never collides with the user's own open LibreOffice; when soffice is
  absent the deck is still created and a `preview_note` explains what's needed
  (no fake HTML-approximation preview — reliability was the explicit requirement).
- Files: new sidecar `preview` job (`browser.ts` `screenshot`, `types.ts`,
  `renderCommand.ts`); new `create_document/preview.rs` (report screenshot +
  gated soffice deck rasterizer); `mod.rs` renders the preview after write and
  reports `preview`/`preview_note`; schema documents `preview`.

**Verified:** `cargo test -p regent-tools create_document` — 29/29 (incl. a real
headless PDF-preview PNG through the executor, plus preview-path/file-url units) ·
`clippy --all-targets -D warnings` + `fmt` clean · `bun test src/features/documents`
— 8/8 (incl. a real headless screenshot). Not verified locally: the soffice deck
path (LibreOffice not installed here) — it's gated and degrades gracefully; needs
a LibreOffice host to confirm.
- **Docs:** ADR-040 records the rendering-pipeline architecture (extends ADR-037);
  `docs/reference/env-vars.md` documents `REGENT_CLI_PATH` / `REGENT_CHROMIUM_PATH`
  / `REGENT_SOFFICE_PATH`; `docs/development/typescript-cli.md` documents the
  `__render` sidecar. The native lopdf/OOXML writers are **kept** as the no-browser
  fallback (not deleted). CI is unchanged — renderer tests self-skip without
  bun/browser, and `bun run compile` bundles PptxGenJS (both verified).

## 2026-07-18 (n) — create_document renders themed PDF/PPTX through the sidecar

- **The executor now prefers the renderer, with native writers as a safety net:**
  PDF routes through themed HTML → headless Chromium, PPTX through PptxGenJS —
  when a renderer is found. When it isn't (CI without bun/a browser, or a locked-
  down host), it falls back to the existing lopdf/OOXML writers, so document
  creation never hard-depends on the sidecar. DOCX/XLSX stay native.
- **Themes are open, not a fixed set** (the "won't 5 themes be static again?"
  fix): `theme` accepts a preset name *or* a full custom palette the model
  designs per document (any colors/fonts, optional `base` to inherit from). With
  nothing specified, the default is derived from the content, so two documents
  don't come out identical. Variety is multiplicative: theme × per-slide layout ×
  content — a bounded catalog is never the ceiling.
- **The renderer is located dev-source-first:** `REGENT_CLI_PATH` → `bun run
  src/regent-cli/src/main.tsx` → compiled `dist/regent-cli` → `regent` on PATH.
  Preferring source in a checkout avoids rendering with a stale `dist/` build (the
  exact failure that surfaced `__render` was missing from an old binary).
- Files (regent-tools): new `create_document/{renderer,theme,html,deck}.rs`;
  `model.rs` gains `theme` (name-or-custom) and per-slide `layout`; `mod.rs`
  routes create/edit through `synthesize`; schema documents both; `Cargo.toml`
  +tera. Native-writer tests now call the writers directly (they assert native
  output); a gated executor test exercises the real renderer path.

**Verified:** `cargo test -p regent-tools create_document` — 26/26 (incl. an
end-to-end executor→themed-HTML→headless-Edge→PDF render with a custom palette,
plus theme/html/deck/renderer units) · `cargo clippy -p regent-tools
--all-targets` under `-D warnings`, clean · `cargo fmt --check` clean. Not run
locally: `cargo-deny` (tera/pest are MIT/Apache — CI's supply-chain job confirms).

## 2026-07-18 (m) — document renderer sidecar (HTML→PDF + PptxGenJS decks)

- **The stack was validated against frontier practice before building:** Anthropic's
  own production `pptx` skill builds new decks by writing a **PptxGenJS** script and
  renders HTML→PDF; ChatGPT's Code Interpreter uses the equivalent Python libraries.
  Regent's create-path is now format-for-format the same. The gap to "majestic" is
  the design layer (themes, templates, and a render→vision→fix loop), not the engine
  — those land in the next wave.
- **New hidden `regent __render` subcommand** in the Bun CLI: reads one JSON render
  job on stdin, writes one JSON result (bytes base64) on stdout, nothing else — so
  the Rust `create_document` executor can spawn it and parse stdout verbatim.
  - **PDF:** drives the installed Chrome/Edge/Chromium headless (`--headless=new
    --print-to-pdf`, throwaway profile dir, `REGENT_CHROMIUM_PATH` override) — no
    bundled browser, no Playwright driver to package into the compiled binary.
  - **PPTX:** PptxGenJS with a themed, six-layout deck model (cover/content/section/
    split/chart/blank), native charts, speaker notes, and images — deck-to-deck
    variety instead of one fixed recipe.
- Files (regent-cli): `features/documents/runtime/{types,browser,presentation,renderCommand,documents.test}.ts`,
  wired into `app/cli/router.ts`; `pptxgenjs@4` added to `package.json`.

**Verified:** `bun test src/features/documents` — 7/7 (deck build with chart+image+
notes, dispatch error paths, and a real headless-Edge PDF render) · `bunx tsc
--noEmit` clean · `biome check` clean · end-to-end `__render` over stdin produced a
valid PPTX (`PK`) and a valid PDF (`%PDF-1.4`) with clean JSON on stdout.

## 2026-07-18 (l) — create_document can edit the files it made

- **The root cause of "every deck looks the same" is variety, not the engine:**
  each writer (`pdf`, `docx`, `pptx`, `xlsx`) carries exactly one hardcoded
  visual recipe — the PPTX palette is five `const` colors, the PDF is Helvetica
  at fixed sizes — with no theme or layout knob exposed to the model. Confirmed
  before any rewrite. The richer-rendering pipeline lands in later waves; this
  wave delivers the other half of the ask, in-place editing, on the existing
  writers with no new runtime.
- **Generated files now carry a `<file>.regent.json` manifest** holding the exact
  content spec that produced them. `create_document` writes it beside every
  output; a manifest failure is surfaced in the result, never swallowed.
- **`operation: "edit"` revises a file without restating it:** it reloads the
  manifest, applies an RFC 7386 JSON merge-patch from the request's `patch`
  (objects merge, `null` deletes, arrays replace wholesale), re-renders, and
  rewrites both the file and its manifest so edits compound. Editing a file the
  tool never made returns a clear error pointing at `read_document` + recreate —
  third-party formatting is not silently faked.
- Files: `create_document/edit.rs` (new — manifest path, merge-patch, unit
  tests), `create_document/mod.rs` (executor reordered to resolve first, then
  branch create/edit; schema gains `operation`/`patch`), `create_document/model.rs`
  (drop the now-unowned `DocumentSpec.path`), `create_document_tests.rs` (edit
  round-trip + missing-manifest tests).

**Verified:** `cargo test -p regent-tools create_document` — 14/14 (2 new edit
round-trips, 4 new merge-patch units) · `cargo clippy -p regent-tools
--all-targets` under `RUSTFLAGS=-D warnings`, clean.

## 2026-07-18 (k) — Butler follows main chat's live provider/model pair

- **The 404 was a crossed route, not a missing key:** protocol 3 injected the
  bare legacy `model.default` (`claude-sonnet-4-6`) into Butler while the active
  chat route was the qualified NVIDIA primary. The multi-provider resolver then
  paired that bare Claude id with NVIDIA, which correctly returned model-not-
  found. Butler no longer freezes `model.default` into its child environment.
- **Model selection is dynamic and provider-safe:** before every voice or typed
  Butler turn, the server rereads the provider/model pair persisted by main chat
  in `agents_defaults.primary`. It updates its child deacon only when that exact
  qualified pair changes, so an already-running Butler follows hot model swaps
  without a restart. A non-empty `speech.call.fast_model` remains the explicit,
  intentional voice-only override.
- **CLI uses the same source of truth:** `regent call` now launches from the
  qualified chat primary and never carries a legacy provider's `base_url` onto
  another provider. Protocol 4 replaces reused protocol-3 servers in both the
  Desktop and CLI.

**Verified:** dynamic NVIDIA → OpenRouter provider/model switch regression ·
43 voice-server tests + strict Clippy · 100 Desktop tests + production and
native Tauri builds · 62 CLI tests + typecheck and touched-file lint · live
protocol-4 health with warm ASR/TTS and a ready agent.

## 2026-07-18 (j) — background media isolation and conversational Butler routing

- **The live logs identified the delay:** a Butler turn at 19:28 received an
  empty Nemotron response, waited about 33 seconds for failover, and subsequent
  voice turns still took 7–19 seconds. Butler had drifted from GitHub's
  `model.default` voice route to the heavyweight agent primary when
  `speech.call.fast_model` was blank; the established conversational fallback
  is restored while an explicit call model still wins.
- **Background music no longer becomes a prompt:** Whisper event labels such as
  `[MUSIC PLAYING]` and `(background music continues)` are rejected before
  Deacon even when loud. Previously only the exact bare label `[MUSIC]` matched,
  which let media interrupt the real conversation and spend a full LLM turn.
- **Listening cannot stay open indefinitely:** normal phrase endpointing remains
  about 430 ms, but continuous music/TV that looks speech-like now reaches a
  roughly 12-second safety boundary instead of holding capture for ~26 seconds.
- **Running apps receive the fix:** call protocol 3 makes both Regent Desktop
  and `regent call serve` replace an already-running protocol-2 voice process
  rather than silently reusing the bad routing and noise behavior.

**Verified:** exact log-derived acoustic-event regression · 41 voice-server
tests + strict Clippy · 100 desktop tests + production build · desktop Tauri
build · 60 CLI tests + typecheck and touched-file lint · live protocol-3 health
with warm ASR/TTS and a ready Deacon agent.

## 2026-07-18 (i) — smooth Butler capture and current voice runtime

- **Natural pauses no longer cut a sentence in half:** Butler now waits about
  430 ms of trailing silence, and the stationary-noise shortcut requires a
  non-speech spectral vote. A level-compressed vowel can no longer look like a
  flat fan bed and terminate the turn after roughly 250 ms.
- **Background noise is filtered without rejecting quiet speech:** the Rust
  safety VAD remains below the desktop's adaptive quiet-room and loud-room
  gates, removing the mismatched second threshold that discarded audio the
  client had correctly admitted.
- **Whisper stays in the caller's language:** the desktop passes its safe
  two-letter locale at startup and per turn; an explicit Spoken language
  setting still wins and now applies on the next turn without a manual server
  restart. This avoids noisy-room auto-detection drifting into another language.
- **Old voice binaries cannot survive an upgrade unnoticed:** `/health` exposes
  a call-protocol version. The desktop reuses compatible servers, but replaces
  an incompatible long-lived process before opening Butler instead of reporting
  it healthy forever; `regent call serve` applies the same check while retaining
  its supported Python fallback.
- **Startup is single-flight:** concurrent React readiness effects share one
  desktop probe/spawn, and the server claims port 8000 before loading either
  ONNX model or its deacon. A losing second process now exits before consuming
  the CPU and memory that made startup and first listening noticeably slower.
- **Voice-server restarts keep the conversation:** Butler opens a stable,
  profile-local `butler:voice` session through Deacon's existing keyed-session
  store. Replacing an old or crashed voice process no longer silently starts an
  unrelated chat and forgets what the caller just asked it to continue.
- **Long answers stop talking without hiding the answer:** all reply text still
  streams to the transcript, while TTS speaks at most three content sentences
  and one short “rest on screen” handoff. This keeps barge-in responsive and
  prevents an essay-length model response from monopolizing the call.

**Verified:** 99 desktop tests + production build · 41 voice-server tests +
strict Clippy · 174 Deacon unit/integration tests · 60 CLI tests + typecheck and
touched-file lint · desktop Tauri build · Rust formatting and diff checks.

## 2026-07-18 (h) — compact model picker and designed native presentations

- **The chat model picker is compact and searchable:** it now uses a fixed
  search header plus a short, independently scrollable results viewport. Rows
  show the useful model name and provider separately, while the full ID remains
  available as a tooltip; the menu no longer covers most of the app or clips
  behind the title bar.
- **PowerPoint output has a real visual system:** the shared native writer now
  emits a branded 16:9 editorial layout with strong typography, alternating
  surfaces, visual markers, slide numbering, subtitles, and split-image
  layouts instead of two unstyled text boxes per slide.
- **Pictures are first-class:** `create_document` accepts an optional jailed
  PNG/JPEG path and alt text per slide, preserves aspect ratio with a cover
  crop, embeds the media and relationships in OOXML, and converts other
  decodable raster formats to PNG.
- **Decks stay organized:** a bare PPTX filename is automatically placed in a
  slugged per-presentation folder under Regent artifacts. Explicit subfolders
  and absolute user-named paths remain unchanged; the tool reports both the
  created file and its folder.
- **Desktop, Butler, and CLI share the behavior:** the bundled documents skill
  now requires a concise narrative, purposeful visuals when requested, exact
  output reporting, and no package-install fallback.

**Verified:** focused native PPTX styling, image-package, relationship, notes,
and artifact-folder regression tests; desktop unit tests and production build.

## 2026-07-18 (g) — selectable vision route, including local providers

- **Settings → Model now has a Vision model picker:** Auto follows the main
  model; an explicit configured provider/model applies live through the
  existing validated `speech.vision` config object. The single write preserves
  `input_mode` and `download_timeout`.
- **Local and cloud entries remain distinct:** the picker reuses the complete
  configured-provider catalog without filtering keyless providers, so entries
  such as Ollama local and Ollama Cloud can be selected independently.
- **Deterministic routing:** explicit config outranks stale manual vision env
  values; Auto restores those values or derives from the main route. Invalid,
  incompatible, and missing-key hosted providers fall back safely with a warn.
- **The chat model selector stays inside the viewport:** its long provider
  catalog is now height-bounded, wheel-scrollable, and overscroll-contained;
  previously it rendered every model in one unscrollable column beyond the
  top of the window. The panel now uses available horizontal space and wraps
  full provider/model IDs instead of hiding their distinguishing suffixes.

**Verified:** four focused Rust routing tests · desktop production build.

## 2026-07-18 (f) — failed tool calls reveal deferred capabilities once

**Goal:** owner repro — a light-profile chat asked Regent to read an attached
PDF and create a PowerPoint, but the model called visible `skill_view`/`memory`
tools repeatedly instead of the deferred `read_document`/`create_document`
tools it named in private reasoning.

- **Wrong-tool recovery:** the shared turn loop now recognizes the first
  structured tool error, reveals deferred schemas, and rebuilds the tool list
  before the next model iteration. This keeps successful light turns lean while
  giving a misrouted agentic turn one full-catalog recovery path.
- **Security is unchanged:** revealing a schema does not bypass the catalog,
  filesystem jail, permission rules, or approval handlers; execution still
  passes through the existing dispatcher.
- **Regression coverage:** a scripted light catalog proves the intended
  document tool starts hidden, a visible wrong tool fails, the next request sees
  `read_document`, and the turn recovers.

**Verified:** `cargo test -p regent-agent` · `cargo build -p regent-agent` ·
`cargo clippy -p regent-agent --all-targets -- -D warnings`.

## 2026-07-18 (e) — keys go live without a restart

- **A key saved anywhere reaches a running deacon (incl. the voice server's):**
  the deacon re-merges credential vars from `$REGENT_HOME/.env` at the start of
  every turn, so a key added via Settings, `manage_keys`, or a hand edit takes
  effect on the next turn instead of only after a restart. This was most visible
  on voice: the voice server holds one long-lived deacon (survives app
  restarts), so `vision_analyze` kept reporting "no API key" even after the key
  was saved. Only credential-suffixed names (`*_KEY`/`*_TOKEN`/`*_SECRET`) are
  merged, only when the value changed, and the name is identifier-validated so a
  malformed line can't panic `set_var`. (A *provider* key still needs one
  restart to derive `REGENT_VISION_API_KEY`; setting that var directly is live.)

## 2026-07-18 (d) — keys that apply now, "play" that actually plays, clean captions

**Goal:** owner repros — a search key given to the agent didn't start working
until a restart; "pull up a song" opened File Explorer instead of the video;
and Butler captions showed raw `**markdown**`.

- **A key you hand the agent works this session:** `manage_keys` set/delete now
  route through the same `.env` primitives the Settings panel uses, which write
  the file *and* hot-apply to the running process. Previously the tool only
  wrote `.env` ("applies next session"), so `web_search` — which reads process
  env — stayed broken until a restart even though the Tavily key was saved.
- **`play` opens the video, not a folder:** on Windows the tool launched the
  watch URL with `explorer.exe <url>`, which mis-parses the `?`/`&` query string
  and falls back to opening the default folder (Documents). It now hands the URL
  to `start` with the URL quoted (so `&autoplay=1` survives), the same raw_arg
  idiom the reveal tool uses — the resolved video actually plays in the browser.
- **Butler captions drop markdown:** speech was already sanitized, but the
  on-screen caption rendered the raw reply, so `**bold**` and list markers
  showed literally. A display-only `captionText` strips them (keeping "/" so
  "AC/DC" survives); the raw reply stays in state for link/diagram extraction.
- **A dead primary model self-heals (auto-fallback):** the failover chain and
  its reasoning-only/empty detection already worked, but did nothing when
  `agents_defaults.fallbacks` was unset — the chain had one member, so a model
  that only returns private reasoning (the nemotron "empty response … twice"
  error) had nowhere to go. Routing now derives a fallback chain from the
  user's OTHER configured models when none are set (other providers first, then
  same-provider siblings, capped), so a bad primary reroutes to a working model
  instead of erroring. An explicit `fallbacks` list still wins; unresolvable
  links (missing key) are skipped. Needs ≥2 configured models to have somewhere
  to go.
- **Deferred tools no longer dead-end a weak model (the real "empty response"
  root cause):** a tool-shaped ask (save a pasted key → `manage_keys`, "regent
  agents list" → `regent`) failed with the misleading *"provider failure: empty
  response … twice"* — not a provider fault. Those tools are deferred (schemas
  hidden behind `load_tools`) for token efficiency, and a weak model returns
  private reasoning instead of calling `load_tools`, so it never reached the
  tool AND never triggered the light→full escalation (which only fires on an
  actual `load_tools`/`code_task`/`delegate_task` call). The turn loop now, on a
  reasoning-only dead-end, reveals every deferred tool and rebuilds the tool
  list before its one retry — token-efficient (only when the model is stuck, not
  every turn) and surface-agnostic (chat, voice, gateway). Plus a new pinned
  `open_url` tool (open a website in the default browser; URLs only, so an
  unapproved voice-reachable tool can't launch a local program) so "pull up
  &lt;site&gt;" is a first-class action, sharing the browser launcher with `play`.

## 2026-07-18 (c) — prompt rebasing, truthful local voice, and guaranteed Butler visuals

- **Rebuilds now reach existing sessions:** Regent's built-in system prompt has
  a schema marker. Resume keeps custom and same-schema prompts byte-stable, but
  rebases an older built-in prompt once and persists the new version, so a
  rebuilt app no longer continues stale tool/persona instructions forever.
- **Response preferences belong to the user:** foreground and background
  learning now reserve `target=self` for explicit Regent identity/persona
  changes. Concision, emoji, explanation, formatting, tool, and workflow
  preferences persist under `about.preferences`; an integration test proves
  they do not mutate the agent soul.
- **Voice settings name the engines that run:** config schema v2 replaces the
  untouched local Qwen placeholder labels with bundled `whisper` and
  `kokoro-en-v0_19`. Migration is exact-match-only, so custom local models are
  preserved. Whisper size and Kokoro speaker/rate remain their separate axes.
- **Noise rejection closes the loop:** server-side VAD/ASR rejection now emits
  a private structured noise result. Desktop recalibrates the ambient floor
  before rearming instead of immediately reopening on the same sound bed.
  Quiet input no longer triggers the false "no microphone" Windows-settings
  watchdog, and barge-in needs a longer speech-like window. Explicit Whisper
  acoustic labels such as `[BLANK_AUDIO]`, `[BOOM]`, and `(static)` are never
  promoted into user turns, and audio cannot cancel a request while Regent is
  still thinking; barge-in remains available once reply audio is playing.
- **Every explainer gets a visible diagram before voice:** inline specs remain
  first choice; Butler now recovers a valid `artifacts/.../diagram.json` when a
  weak model writes one to disk, then falls back to a bounded deterministic
  spec. Explanation intent now raises an immediate deterministic preview while
  the model works, so a provider that ignores the visual prompt or spends time
  writing an artifact cannot hit the old blank-stage deadline. All ten diagram
  families are supported and tested. Captions over a visual stage are white
  text without a backdrop plate, while artifact and lightbox Mermaid rendering
  follows the effective theme so dark-mode arrows remain visible.
- **Fillers follow live voice settings:** the Kokoro filler cache is keyed by
  speaker and speed. Changing either setting re-synthesizes the next filler in
  the selected voice instead of replaying the voice cached at server startup.
- **Gateway binary builds with the learning loop:** the chat-gateway composition
  root now supplies the new reviewer-provider field (inherit the resolved chat
  provider), restoring `regent-gateway` binary and all-target compilation.

## 2026-07-18 (b) — Butler/provider parity, native tools, durable learning, and code disclosure

**Goal:** owner repros — Butler falsely reported no model/key despite working
NVIDIA chat, the close-up map was invisible/dim, fallback repeatedly stalled on
a known-dead or reasoning-only provider, models printed fake tool syntax,
profile learning claimed success without updating facets, diagram narration
started before the visual, and code edits had no collapsible detail.

- **Native tool calls:** OpenAI-compatible requests with tools now send
  `tool_choice: auto`. A known `[tool: ...]` textual imitation is rejected and
  retried once with a private native-call correction; fake calls/results never
  enter stored history. Provider reasoning remains private.
- **Reasoning-only output now really falls back:** provider-chain emptiness is
  defined by user-actionable output (visible text or native tool calls), not by
  private reasoning. A reasoning-only primary therefore advances to the next
  configured model instead of being returned as a false success and retried on
  the same link. `play` is resident in both tool profiles, so ordinary media
  requests no longer depend on a weak model discovering it through
  `load_tools` or misrouting the song title into `skill_view`.
- **Songs play without a developer dependency:** `play` now resolves YouTube's
  public embedded search result data over HTTPS and ranks named title/artist
  terms before popularity, with yt-dlp retained only as an optional fallback.
  The selected watch URL requests autoplay and is handed to Windows as one
  literal Explorer argument, so `&autoplay=1` cannot be eaten by `cmd`.
- **Butler uses the real route:** the voice server no longer preflights the
  nonexistent generic `REGENT_API_KEY` or overrides the configured primary
  with legacy `model.default`. Provider-specific keys, configured primary and
  fallbacks are resolved by the deacon exactly like main chat. The existing
  `speech.call.fast_model` setting is now honored when nonblank.
- **Voice accuracy and latency:** capture uses browser noise suppression and
  echo cancellation (plus Chromium voice isolation when the device supports
  it), 48→16 kHz audio is anti-aliased before Whisper, and a
  shorter VAD frame adds sustained onset detection plus pre-roll. This rejects
  clicks/room noise without clipping first consonants. Startup calibration and
  stationary-noise plus speech-shape checks keep a fan, keyboard, hiss, or
  traffic bed from opening, prolonging, or interrupting turns; server-side
  dynamic-range, silence, and hallucination gates are the final net. Empty ASR
  misses stay invisible instead of showing as something the user said.
- **Multilingual recognition is automatic:** the multilingual Whisper bundle
  now loads with its automatic language detector by default; callers can still
  pin `REGENT_WHISPER_LANG` explicitly. The desktop no longer forces English
  on every Butler turn.
- **Map detail:** the MapLibre mount has an inline absolute inset, preventing
  its own `.maplibregl-map { position: relative }` rule from collapsing the
  close-up layer to zero height. Close-up mode now uses satellite imagery with
  road/place reference layers; regional labels disappear at street zoom to
  keep the realistic detail readable.
- **Diagram before narration:** response reading and audio playback are now
  independent queues. A leading diagram renders and completes its quick reveal
  before the first explanation audio begins; no-diagram replies release
  immediately, and render failures/timeouts fail open instead of hanging the
  call.
- **Butler input controls:** the bottom mic control starts on and toggles the
  actual capture track (with fresh room calibration on unmute). The keyboard
  control reveals a compositor-only spring composer; typed turns skip ASR but
  use the same token-gated agent session, tools, memory, fallbacks, diagrams,
  streamed captions, and TTS path as spoken turns. The controls/composer use
  semantic theme surfaces in both light and dark mode, and the full footer
  cluster is lifted away from the bottom edge.
- **Theme-safe interactive explainers:** Butler diagrams no longer force a
  dark Mermaid theme or literal black stage in light mode. The stage, title,
  controls, and caption plate now use Regent's semantic light/dark tokens.
  Diagrams support cursor-anchored wheel zoom, drag and pinch pan, +/-/reset
  controls, double-click reset, and keyboard arrow/plus/minus/zero operation.
- **Fallback health crosses sessions:** provider failures enter a shared
  30-second registry cooldown. New sessions skip recently failed links instead
  of paying their timeout again; cooldown expiry automatically re-probes.
- **Persona learning is immediate and durable:** `update_persona` is resident
  in the light profile, user writes require one of five facets, append is
  idempotent, and the reviewer uses one append call instead of get+append. Its
  message watermark is persisted and advances only after review success, so a
  failed/interrupted review is retried after resume rather than forgotten.
- **Code edit disclosure:** live tool events and `session.history` now carry a
  bounded detail object only for `file_edit`, `write_file`, and `apply_patch`.
  Desktop renders it in a collapsed Before/After/Code/Patch view; arbitrary
  tool inputs and results remain undisclosed.
- **Windows key ACL:** `.env` hardening grants the actual process-token SID
  rather than trusting `USERNAME`, preventing sandbox/AppContainer processes
  from locking themselves out after a key write.
- **Skills:** imported the validated Claude user-skill tree into Regent without
  overwriting existing disk folders, beginning with `senior-engineer` and
  `code-reviewer` as requested.

## 2026-07-18 (a) — reasoning stays private and incomplete tool turns self-repair

**Goal:** owner repro — main chat displayed Nemotron's internal plan (including
"Let me use" the `play` tool) as the answer, but no tool call occurred; the next
turn then falsely claimed it was waiting for that nonexistent call.

- **Reasoning is never promoted into visible content (ROOT CAUSE):** the
  reasoning-only promotion from 2026-07-17 (n) converted an incomplete agentic
  response into a successful final answer. OpenAI-compatible responses now keep
  reasoning in the private field for both streaming and non-streaming paths.
- **Reasoning-only output reaches the harness, not provider failover:** it is
  distinct from a truly empty HTTP 200, so fallback does not cascade across
  healthy providers merely because a model used its reasoning channel.
- **One private repair retry:** when a model emits no final answer or tool call,
  the shared turn loop retries once with a request-local instruction to call an
  available tool, use `load_tools` for a deferred capability, or answer. Neither
  the model's plan nor the repair instruction is persisted. A regression test
  covers reasoning-only → tool execution → final answer and verifies no leak.
- **Operational note:** this fault was present in persisted response data and
  recorded each affected turn as a one-call success; rebuilding alone could not
  correct it. A rebuild is required only to deploy this code fix.

## 2026-07-17 (o) — the composer model picker shows the same catalog as Settings

**Goal:** owner repro — Settings → Model offered nvidia's glm-5.2/nemotron and
ollama's cloud tags, but the chat composer's model picker was nearly empty.

- **`model.list` now merges the kind's curated defaults**, exactly like
  `providers.models` (the Settings source): configured `models:` PLUS
  `spec.curated_defaults()` (nvidia's glm/nemotron catalog, ollama's cloud
  tags), deduped and blank-filtered. The picker only listed `spec.models`
  before — so a provider with no explicit `models:` entry contributed nothing,
  while Settings showed its whole curated catalog. The two now agree.
  (Live-pulled local-ollama models remain a Settings-only async extra; the
  sync picker shows the curated + configured set.)
- Butler "stuck listening" was the reasoning-only bug (n): a reasoning-only
  reply reached the voice server empty, and with no error to speak it fell
  silent. The (n) promotion makes `message.complete` carry real content, which
  the voice server already speaks — no voice change needed.

## 2026-07-17 (n) — reasoning-only answers stop reading as "empty"; fallback picker widths; a real review-model setting

**Goal:** owner repro — "can u pull up don't matter cover…" returned
"nemotron returned an empty response twice", then the SAME on glm-5.2 after
failover. The model wasn't empty — it answered entirely in its reasoning
channel.

- **Reasoning-only responses surface as the answer (ROOT CAUSE):** the
  OpenAI-compat adapter keeps `reasoning` and `content` separate. A reasoning
  model (nemotron-3-ultra, glm-5.2, deepseek-r1) that answers ONLY in the
  thinking channel left `content` empty — so the turn looked empty, the chain
  failed over to the next reasoning model, and IT did the same: an all-empty
  cascade over a response that existed. `adapters::assistant_message` now
  promotes reasoning to the reply when content is empty AND there are no tool
  calls (a reasoning + tool_call turn is untouched — the call is the output).
  Applied to both streaming and non-streaming paths; three new tests.
- **Fallback picker no longer truncates:** the Settings → Model fallback rows
  used `FieldRow`'s 16rem control column, cramming three selects into
  "z-ai/g…", "minir…", "Key 2". They're now full-width rows (label + three
  growing pickers, model widest) matching the Main picker.
- **Learning reviewer is configurable:** the "Auxiliary models" section —
  which said "aren't configurable yet" — now hosts a Learning-reviewer picker
  bound to `model.review` (added in (j)/(k)). Options come from `model.list`;
  "Inherit chat model" clears it. A hand-set custom ref stays selectable.

## 2026-07-17 (m) — an empty response fails over instead of dead-ending; the model menu drops blank rows

**Goal:** owner repro — a chat on nemotron (which has a configured fallback
chain: → glm-5.2 → minimax) hit "provider returned an empty response twice"
instead of failing over, and the composer model menu carried a dead
`ollama/` row.

- **Empty 200 = failover-worthy:** `FallbackChat` treated an empty-but-200
  completion as success, recorded the provider healthy, and never advanced —
  so the turn-level retry (added in (i)) just re-hit the same sticky provider
  and surfaced the error. The chain now detects an empty response
  (whitespace-only content, no tool calls) and fails over exactly like a
  transient error, while a healthy member remains; only the LAST member's
  empty answer reaches the caller, where the turn's retry-once-then-surface
  policy applies. Streaming reroutes too, guarded by `!emitted` so a
  provider that already streamed text is never re-run (no duplication). The
  default `complete_streaming` now skips whitespace-only content (it was
  emitting blank deltas). Five new chain tests.
- **Blank model rows gone from the menu:** `model.list` (the composer /
  status-bar model picker) flat-mapped every provider's `models:` with no
  empty filter, so a poisoned `models: ['']` — an earlier blank free-text
  pick — showed a dead `<provider>/` row. Now filtered, matching the
  existing `providers.models` heal; `providers.list` (the Settings editor)
  filters too, so a save there writes the blank out of config.

## 2026-07-17 (l) — `/learn` on every surface; app close waits for the flush

- **CLI `/learn`:** added to the slash catalog and routed through the CHAT
  pipeline (the deacon rewrite) — the default branch sent it to
  `runChatCommand`, which has no `learn` verb and errored. Busy turns queue
  it FIFO like any prompt. Desktop already fell through correctly.
- **Tauri shutdown waits for learning:** the shell's stdin-EOF → wait →
  kill grace was 2s, but drain now runs the session-end review flush
  (bounded 20s) — the kill silently discarded exactly the learning the
  flush exists to save. Now 25s; the deacon exits the moment drain
  finishes, so the wait is only long when reviews are actually in flight.

## 2026-07-17 (k) — the learning loop takes all three contested rows

**Goal:** owner directive — win the three head-to-head rows that were tied
or lost against the Hermes reference.

- **Reviewer model (tie → win):** the review provider resolves through the
  SAME routing as chat, so `model.review` gets the full failover chain
  (Hermes' aux reviewer is one model — it fails, no review happens; ours
  falls through). And it live-reloads: `config.set model.review` re-points
  the loop with no restart (`apply_config` seam, same as auto_approve).
- **`/learn` (edge → win):** the prompt now carries the complete authoring
  standards (name shape, description contract, body section order,
  tool-framing, no host-derived identity) — and states what was already
  true: `skill_manage` ENFORCES name/description at the library boundary
  with actionable errors. Hermes hopes the model counts characters; Regent
  rejects the violation and lets it retry.
- **Latency (loss → win on coverage-per-token):** session-end flush. Drain
  now flushes every session's unreviewed tail (floor 2) through
  `Agent::flush_review()` — bounded 20s await, partial-save on timeout —
  so a session closed under the batch gate is learned from at close
  instead of never. Coverage now equals Hermes' review-every-turn at ~¼
  the review spend; the flush is idempotent (test-pinned).

## 2026-07-17 (j) — the learning loop closes both Hermes gaps: `model.review` + a real `/learn`

**Goal:** owner directive — make Regent's self-learning strictly superior to
the Hermes reference. Two gaps remained; both closed.

- **`model.review` (config):** the background-review learning loop runs on a
  designated model instead of inheriting each session's chat model — a weak
  chat model grading its own sessions reliably concluded "Nothing to save"
  (three in a row in the owner's log). Same `provider/model` ref syntax and
  routing as chat; `None` (default) = inherit, today's behavior.
  Test-pinned: the chat model answers the turn, the review model gets the
  snapshot.
- **`/learn` implemented** (was advertised in `commands.list` but existed
  nowhere): `prompt.submit` rewrites a leading `/learn <anything>` into a
  skill-authoring instruction block the LIVE session executes with its own
  tools — a directory, a URL, pasted notes, or bare `/learn` for "what we
  just did". Patch-over-create discipline and the ≤60-char description rule
  ride in the prompt. Deacon-seam, so CLI, Desktop, and voice all gain it
  with zero UI work.

## 2026-07-17 (i) — memory recall works like it means it: episodic browse, OR queries, no constitution floods, no dead turns

**Goal:** owner repro — a fresh chat asked "what did we do today?" and was
told "no past conversation sessions exist" while the sidebar listed seven;
`memory_search` returned 10/10 constitution chunks; two turns died as empty
bubbles the owner had to re-send past. Five root fixes, all output-tested
against the live DB shapes:

- **Light profile un-defers recall + learning** (`LIGHT_PINNED` +=
  `session_list`, `memory`): the model answered "what did we do today" with
  `session_search("*")` → 0 hits because the browse tool wasn't resident,
  and in-session "remember this" needed a `load_tools` escalation weak
  models never make. Both now pinned (7 tools; test updated with the
  rationale).
- **One recall grammar for every FTS lane** (`natural_fts_query` in
  regent-store, shared by `search_messages` AND the graph's lexical lane):
  plain natural queries become OR-of-prefixes with stopwords dropped —
  FTS5's implicit AND made "past conversations today" require every word
  in one message. Explicit syntax (AND/OR/NOT, phrases, `*`) keeps exact
  semantics; hyphenated identifiers keep phrase form. Live probe: the
  exact failing queries now hit 8–9 distinct sessions, was 0.
- **`session_search("*")` browses instead of lying:** a
  no-searchable-keywords query returns recent sessions with a note
  steering to `session_list` — a zero-hit answer read as "no past
  sessions exist" and the model repeated it to the owner as fact.
- **Kind-diversity cap in tri-modal retrieve:** 18 pinned trust-1.0
  constitution nodes vs 2 real facts meant ANY query came back
  all-constitution. No kind fills more than half of k while other kinds
  matched (backfill keeps homogeneous stores filling k). Both facts now
  surface in top-10 (test mirrors the live node census).
- **Empty completions never end a turn silently:** no text + no tool calls
  = one silent retry, then a loud provider error — was `Ok("")`, a dead
  bubble, an empty assistant row persisted, and not one log line. The
  reviewer's snapshot also caps user messages 4× looser than filler so
  the learning loop sees what the user actually said.

## 2026-07-17 (h) — app sessions work in artifacts, and a chat never forgets its own code task

**Goal:** owner repro — a chat routed a build through `code_task`, the new
project was scaffolded INSIDE the Regent checkout, and turns later the same
chat answered "which project?" to "where are you placing it?". Two root
bugs, both fixed.

- **Placement:** the deacon works in its process cwd, and a GUI app has no
  meaningful one — inherited, it was whatever dir launched the app (the
  REPO under `bun tauri dev`; arbitrary for installed builds). The Desktop
  now spawns the deacon with cwd = `$REGENT_HOME/artifacts` (owner call:
  everything produced lands there — the same subtree the prompt points at
  and the external-session jail allows). The CLI keeps its
  run-where-you-are behavior.
- **Memory:** the history levers were eating the session's working state.
  Result pruning stubbed the stale `code_task` result (which says what's
  being built, where, and in which session), and argument collapse stubbed
  its arguments (the task text itself) — so the chat literally lost "what
  we're doing" after ~5 turns. New `ANCHOR_TOOLS` set (`code_task`,
  `delegate_task`, `background_task`) is exempt from BOTH levers —
  anchor exchanges are small and are exactly what "what are we working
  on?" needs. Test-pinned: a deeply stale anchor survives both levers
  verbatim while ordinary exchanges around it still prune/collapse.

## 2026-07-17 (g) — hardening wave: jail holds against the shell, docs land in artifacts, giant pastes fail fast, window table goes wide

**Goal:** owner directives on the ADR-038 review answers — close the honest
gaps instead of documenting them.

- **Terminal jail gap CLOSED** (flagged 2026-07-13): a jailed session
  (external platform/webhook turns, `REGENT_SANDBOX`) gets no LOCAL shell —
  `resolve` jails paths, but a shell command is not a path. Isolated
  backends (docker/ssh) stay allowed: the container is that session's jail.
  Test-pinned both ways.
- **Bug #10 FIXED — documents land in `~/.regent/artifacts`:**
  `ToolContext` gained `artifacts_dir`; `create_document` routes RELATIVE
  paths there instead of the deacon's launch cwd (why `bun tauri dev` runs
  scattered files into the desktop repo). Absolute paths honored,
  jail-checked; Windows root-relative (`\x`) can't splice past the base.
- **A single message no window can hold fails FAST** with an actionable
  message (`RegentError::Input`, new kernel variant) instead of burning a
  provider call on a guaranteed 400 — compaction can't shrink one message it
  must protect.
- **`model_windows` covers the wide provider field** (owner: "ALL the other
  LLM providers"): DeepSeek chat/reasoner, GLM-4.x, the kimi/k2 floor,
  Grok 3/4, Qwen3, MiniMax M1/M2, Llama 3/4, Mistral lines + Codestral,
  Cohere Command A/R, Gemma, Nemotron, gpt-oss — documented FLOORS; live
  discovery and `context.windows` recover anything a host serves higher.
  Local/Ollama models stay config-only on purpose (the window is a server
  setting).
- **Dynamic retrieval accuracy is now test-pinned, not hoped-for:** every
  tool visible in full is resident-or-indexed from light (reachability
  test); `load_tools` near-misses return `did_you_mean` suggestions
  (substring both ways, empty-ask guarded); the skills index rides both
  profiles' prompts.
- New unit-test files now live in per-folder `tests/` subdirs (same
  `#[path]` pattern, private access preserved) — owner convention going
  forward.
- Review loops (security → correctness → efficiency/altitude → re-verify)
  caught: the Windows `has_root` splice, a u32 wrap in the paste preflight,
  a too-broad terminal refusal that would have killed docker-backend shells,
  and an empty-string `did_you_mean` that suggested everything.
- **Bug #9 FIXED — Ollama model picking in Desktop Settings:** "+ Add
  fallback" auto-picked catalog-less providers with model `""`, and custom-
  model adoption persisted that blank into `providers.<name>.models` — the
  picker then rendered one unpickable blank option instead of the free-text
  input. Adoption now skips empties, `providers.models` drops blanks on read
  (healing poisoned configs), the Desktop filters them too, and fallback
  rows gained the main picker's "Custom…" free-text option. Live local-
  ollama `/api/tags` listing already existed and now surfaces properly.
- **Soul backfill:** installs predating the soul feature carry an EMPTY
  `soul` row that `INSERT OR IGNORE` skipped forever — the owner's own
  install ran personality-less. `seed_persona` now backfills an empty soul
  (a user-edited one stays untouched).
- **Ollama catalogs pre-listed (owner ask):** the hosted catalog gained
  Nemotron 3 Nano, GPT-OSS 20B/120B, Gemini 3 Flash Preview, and Mistral
  Large 3; LOCAL ollama now pre-lists the `:cloud`-tagged set a signed-in
  daemon can run without pulling (live pulled tags still lead the list), so
  a fresh provider shows a pickable dropdown + "Custom…" instead of a bare
  free-text field. `:cloud` tags stay LOCAL-only (test-pinned). `gemma4` /
  `gemini-3` spellings joined the window table.
- **Export conversation FIXED (Desktop):** the old path built a blob-anchor
  download, which silently no-ops in the embedded webview (no download
  handler — the webview has no fs by design). New deacon op
  `session.export` writes the transcript JSON to
  `$REGENT_HOME/artifacts/exports/<title>-<id>.json` and the app reveals
  the file in the system file manager (`opener:allow-reveal-item-in-dir`
  capability added).

## 2026-07-17 (f) — prompt-profile routing ships: chat turns go light, agentic turns stay full (ADR-038 P0–P3)

**Goal:** owner go on the dynamic-routing handoff — sustain <10k input tokens
per chat turn indefinitely without ever deferring SYSTEM_PROMPT or the
constitution. Measure first, then route.

- **P0 measured before anything moved.** `profile.estimate` renders both
  candidate profiles for a would-be session; `profile.report` combines them
  with the real session mix (`Store::session_mix`) into the analytic A-vs-B
  billed-token comparison per cache pricing model. The gate ran on real
  telemetry: **A (two profiles) wins** — chat-dominant mix, zero escalations
  (thin sample, n=2; the report stays queryable so the verdict re-checks
  itself as usage accumulates).
- **Context windows now follow whoever serves the turn.** New
  `ChatProvider::context_window()`: user `context.windows` config override →
  live discovery (OpenRouter catalog / Anthropic models endpoint, fetched in
  the background at provider build, cached, fail-open) → a sourced static
  family table (Claude 5/4.6+ = 1M, GPT-5.6 = 1.05M, Kimi K3 = 1M, …) →
  `context.max_tokens` fallback. `FallbackChat` delegates to the ACTIVE chain
  member, so compaction math tracks a failover to a smaller model. Kimi K3
  joined the model catalogs (OpenRouter + Moonshot).
- **P1 — plain chat routes to the `light` profile**: the protected blocks
  verbatim, ~5 pinned tools (`memory_search`, `session_search`,
  `current_time`, `skill_view`, `code_task`) + the deferred index, and a
  one-line Tier-0 `profile: light` header so implicit-cache providers keep
  two independent warm caches. Code phases, background jobs, voice deacons,
  and resumed sessions stay full. Kill-switch: `tools.light_profile` (default
  on); off is byte-identical to pre-P1.
- **P2 — one-way escalation**: a light session calling
  `load_tools`/`code_task`/`delegate_task` rebuilds as full on its next turn,
  tagged `cache_reset: "profile"` — never a downgrade. Telemetry ships WITH
  the feature (silent escalation drift is the documented failure mode):
  sessions carry `profile`/`escalated_at`, and `profile.report` gains a
  `live` escalation-rate section.
- **P3 — identity guard**: a one-line identity re-anchor rides every
  compaction summary (attention decay over a byte-stable identity block is
  the measured drift cause; the boundary is cache-free anyway). Drift-probe
  evals (character-source question at turn ~1/~50/post-compaction, both
  profiles) are specced in ADR-038 as the live-model follow-up.

Files: regent-providers (window table + discovery + chain delegation),
regent-agent (`effective_max_context`, `escalate_profile`, re-anchor),
regent-deacon (routing, escalation, `profile.estimate`/`profile.report`,
config), regent-store (`session_mix`, profile columns + stats). Whole
workspace green; light/full byte-stability, escalation one-way-ness, the
kill-switch, and the re-anchor are all test-pinned.

Post-ship formal review (8-angle finder + verify) caught and fixed four
findings: **resume now honors the stored profile** — a light-born,
never-escalated session resumes light instead of silently rebuilding full
(which busted the cache its stored prompt owned and skewed the
escalation-rate telemetry; new `Store::session_profile` + regression test);
the escalation-trigger set became one `ESCALATION_TRIGGERS` const
(cross-referenced from `session_mix`'s SQL so the live rate and the P0 proxy
can't drift apart); `session_ctx`'s two hand-rolled env-truthiness parsers
merged into one `env_flag`; OpenRouter window discovery no longer builds a
throwaway HTTP client per session on cache hits. One finding intentionally
left: `SECURITY.md` shows deleted in the working tree — not this
workstream's doing, flagged for the owner before any commit.

## 2026-07-17 (e) — code tasks are visible while they run: files, diffs, verify, revert, errors

**Goal:** owner ask — a chat that routes work through `code_task` showed one
spinning chip for minutes while the harness planned, edited, verified, and
maybe reverted, all invisibly. Cursor/Claude-Code-style live disclosure.

- **The chat follows the harness's child sessions.** The deacon announces
  them (`code.planning`, existing `code.started`) and the launching chat —
  gated on its own in-flight `code_task`, so nothing bleeds between
  surfaces — subscribes to each child's tool events and renders them as
  first-class rows: tool name + the file path or `$ command` behind it.
- **Diff stats on the chips**: `file_edit`/`write_file` results now carry
  `lines_added`/`lines_removed` (an overwrite counts the replaced lines);
  chips render `path +N −M` — teal/red, matching the app's one-red palette.
  `apply_patch` chips list the files touched.
- **Verify and backtracking are live**: `code.verify` fires per verify round
  (passed/failed + summary → a notice line per round, fix turns included)
  and `code.reverted` marks the moment the tree returns to the pre-task
  snapshot. GitCheckpoint restore itself re-reviewed: edits rewound, deleted
  tracked files resurrected, newly created files removed, pre-existing
  untracked work preserved (modified-untracked is the known stash ceiling).
- **Errors are shown, not swallowed** (owner addition): a failed tool's chip
  carries the actual error text (clipped), and a child turn that dies
  (provider error) lands as a warning notice — never a spinner that just
  stops.

## 2026-07-17 (d) — the character answer never misses: constitution §2 joins the always-on core

**Goal:** owner-reported precision bug — asked where its character comes from,
Regent didn't mention the Character of Christ, though constitution §2 states
it verbatim ("drawn mainly from the LORD Jesus Himself, primarily
1 Corinthians 13 and Philippians 2").

Cause: §2 lived only in the graph-memory tier behind a `memory_search`
retrieval hint; the always-on core kept §3 Character (behavior), which never
names the source. A section that begins "If anyone asks…" is a direct-answer
contract — it must not depend on retrieval recall. §2 is now in
`CORE_SECTIONS` (≈350 chars, verbatim every turn; test-pinned).

Existing installs get it too — refined after review to EXACT matching:
`legacy_constitution_cores` reconstructs each prior release's core
byte-for-byte (from `LEGACY_CORE_SECTIONS`), and sync upgrades only a row
equal to one of those (or the full document). The first cut matched on the
generated closing sentence, which would have clobbered a USER-EDITED core
that kept that sentence — one changed character now makes the row theirs
forever, enabled or disabled (both test-pinned).

Token math (measured): core grows 8,245 → 8,645 chars (~2.2k tokens,
+~100/turn for §2), 3.4k chars of headroom under the 12k budget.

And the dynamic half is now precise at any install age: retrieval scored
every node `trust × recency` with a 30-day half-scale — a six-month-old
constitution section decayed to ~0.14× and lost to any recent chit-chat
node sharing a keyword. PINNED nodes (no TTL: constitution sections,
user-pinned facts) are now exempt from recency decay — pinned means
"current by decree". Zero token cost; strictly better precision@k.

## 2026-07-17 (c) — persona profiles land everywhere; a fresh install has a soul

**Goal:** owner batch: real profiles on the Profiles page (add/switch, saves
per profile, CLI parity), the fresh-install bug where SOUL.md and the
Profiles page came up empty, category chips on Skills & Tools, and a default
architecture standard for regent code.

- **Persona profiles, full stack.** Profiles are key NAMESPACES over the
  existing `persona` table (`profile.<name>.soul` etc.) — no migration;
  `default` maps to the bare legacy keys so existing installs are untouched.
  The CONSTITUTION stays global by design (ADR-028: a profile switch can
  never swap the values layer). `profile.list/create/switch` RPCs; the
  Profiles page lists real profiles, "+" creates (slug names), click
  switches — the detail pane re-keys so SOUL/About edit the profile just
  switched to. CLI: `regent persona list|create|switch <name>` (`regent
  profile` already meant install homes — pointer kept, nothing broken).
  Switching takes effect for sessions built afterwards; running sessions
  keep their frozen prompt.
- **Fresh installs no longer wake up soulless** (the reported first-run
  bug): `seed_persona` seeds `DEFAULT_SOUL` — a token-lean distillation of
  SYSTEM_PROMPT's own character (kind, thoughtful, warm, capable; built to
  serve) — via INSERT OR IGNORE, so an existing row (even one deliberately
  blanked) is never overwritten. And the page no longer renders empty when
  the webview outraces the deacon's spawn: initial persona/profile/model
  loads ride `deaconRequestRetry` (6×700ms on transport failures only — a
  real RPC error still surfaces immediately, never masked).
- **Skills & Tools chips are categories now** — one chip per section heading
  (first tag), not one per free-form tag; the 40-pill single-count row is
  gone. Toolsets already chipped by toolset.
- **regent code plans carry the golden architecture standard**: new
  projects/features default to monorepo + feature-based organization + clean
  architecture (presentation → domain ← data, files ≤200 lines, no empty
  scaffolding); existing codebases are conformed to, never restructured as
  a side effect.

## 2026-07-17 (b) — deferred-tool audit: restriction can't eat allowed tools; graph centers on first paint

**Goal:** owner-requested audit of the ask-Regent → load_tools flow (token
efficiency + output quality), plus the graph spawning in the top-left corner.

- **`restrict_to` un-defers its survivors** (regent-tools) and every call
  site now derives the allow-list from `catalog.names()` instead of
  `definitions()`. The hole: `definitions()` hides deferred tools, so a
  CodePlan/explore/harness restriction built from it silently DROPPED any
  read-only tool that auto-tiering had deferred — invisible and unloadable
  (no `load_tools` in a restricted catalog). Latent with default config
  (the default pinned list covers the whole plan set); it fired the moment
  a user trimmed `tools.pinned`. New unit test pins the behavior.
- **Audit verdict on the main chat flow: sound.** Direct calls to deferred
  tools activate them (self-healing even on bad-args first tries),
  `load_tools` returns full schemas in-result and lists them from the next
  turn, per-session catalogs mean no cross-session activation leakage, and
  the one-time cache bust on activation is the designed pay-once cost.
- Stale "P4 ≤1.5k" comments in tiering.rs/runtime.rs now say 2.5k (the
  gate's actual re-based value in `tiering.rs` tests).
- **Graph centers from the first frame** (GraphCanvas.tsx): the identity
  camera parked the world origin — the sim's gravity well — at the top-left
  corner for the ~60-frame pre-fit warmup, and a pan/zoom in that window
  cancelled auto-fit permanently. The resize handler now keeps the origin
  viewport-centered until the first fit lands.

## 2026-07-17 — the galaxy rounds off: weak links, isotropic balance

**Goal:** after the compaction fix (2026-07-16 j) the graph clustered but the
hull stayed angular — a screenshot from the running app showed a lumpy
polygon, not Obsidian's round galaxy. Cause: link springs at strength
0.5–1.0 were near-rigid, so the mesh's own triangles dictated the silhouette
and the isotropic forces couldn't round it. Retuned `useForceLayout.ts` to
the Obsidian balance — links soft (≤0.4, floor 0.18), charge −240→−300,
gravity 0.06→0.09, link distance 26→34. Typecheck + graph tests green;
shape confirmed against the live screenshot's failure mode.

## 2026-07-16 (k) — computer_use audit: four real bugs, two of them platform

**Goal:** owner-requested correctness audit of `computer_use` (flow, ordering,
edge cases, macOS/Linux). The flow itself is sound — enabled → parse →
approve → act, screenshot ungated by design. Four bugs fixed:

- **macOS was taught Windows shortcuts** — the tool description hardcoded
  ctrl+w / alt+f4 / alt+tab; on a Mac the model pressed dead keys. The
  shortcut vocabulary (and the "refocus" hint) is now built per
  `cfg!(target_os)`.
- **`win+r`-style combos silently degraded** (PowerShell backend): SendKeys
  has no Win/Cmd modifier and the old code dropped it — typing a bare `r`
  into the focused window, a *wrong* action. Now a loud error naming the
  limitation.
- **Non-ASCII `type` text mojibaked**: the temp `.ps1` was BOM-less UTF-8,
  which Windows PowerShell 5.1 reads as ANSI. BOM added.
- **cua screenshot with no image reported `ok:true`** — soft failure dressed
  as success, stranding the model mid loop. Now an error with the recovery
  path.

Flagged, not built: PS screenshots are primary-monitor-only while clicks can
land on any monitor (the result note now says so); no scroll/right-click/drag
actions yet (cua-driver supports them — schema addition awaiting owner call);
Linux capture is entirely cua-driver's story (X11/Wayland).

## 2026-07-16 (j) — the knowledge graph settles into a round galaxy

**Goal:** the graph view sprawled into an irregular archipelago instead of the
round Obsidian-style galaxy. Two physics causes in `useForceLayout.ts`:
unbounded many-body repulsion (disconnected islands push each other apart
forever — every knowledge graph has islands) and `forceCenter`, which only
translates the centroid and never compacts outliers. Fix: charge range capped
(`distanceMax 600`) and weak x/y gravity (`forceX/forceY 0.06`) pulling
islands toward the origin. Typecheck + graph camera tests green; visual check
in the running app pending.

## 2026-07-16 (i) — Native doc generation, 10 everyday tools, 8 Hermes skills

**Goal:** make Hermes Agent's worthwhile capabilities Regent built-ins. The
port review found Hermes's ~100 tool modules almost entirely redundant with
Regent's catalog — the durable value was 8 portable skills plus the gaps both
frameworks shared: real document generation and everyday utilities.

- **`create_document`** — PDF/DOCX/PPTX/XLSX natively in-process (lopdf,
  docx-rs, rust_xlsxwriter, hand-rolled OOXML for PPTX; ADR-037). The
  `documents` skill's "Creating" half now points here; HTML-print-to-PDF
  stays as the styled-PDF fallback. Verified the honest way: real Word,
  Excel, and PowerPoint opened the samples via COM — which caught PowerPoint
  rejecting decks whose slides lacked the mandatory slideLayout relationship
  (well-formed XML, invalid package; a unit test now guards it).
- **10 everyday tools**, keyless by design: `weather` + `sun_moon`
  (Open-Meteo), `dictionary` (dictionaryapi.dev), `convert` (units offline,
  currency via frankfurter — whose API moved `.app`→`.dev/v1`, caught live),
  `calc` (float semantics: `10/3` is 3.33, not evalexpr's integer 3),
  `world_time`, `date_calc`, `random_gen` (OsRng passwords), `qr_code`
  (terminal/SVG/PNG), and `reminder` — a thin surface over the regent-cron
  store the deacon already ticks (past one-shots rejected, not silently
  swallowed by the catch-up window).
- **All 11 ship deferred** (`tools.deferred` defaults): zero schema tokens
  until `load_tools`. The P4 catalog gate re-based 2.2k→2.5k — the growth is
  the load_tools index (~17 tokens/entry), the pinned set is unchanged.
- **8 bundled skills ported from Hermes Agent** (MIT, © 2025 Nous Research,
  attributed in each): humanizer, systematic-debugging,
  test-driven-development, spike, sketch, github-pr-workflow, arxiv, maps.
  Bundled index counts in tests updated (5→13).
- Runnable proofs live as examples: `create_documents` (sample of each
  format) and `everyday_live` (one live dispatch per tool; Open-Meteo
  rate-limits back-to-back runs — a clean, named error, not a bug).

## 2026-07-16 (h) — Linux joins the GUI installer, uninstall included

**Goal:** stop treating Linux as future work. The installer's Rust core was
cross-platform from day one; what never existed was a build path and a way to
uninstall without a terminal.

- **The Linux AppImage builds in CI** (`linux-setup` job in `installer.yml`,
  `scripts/build-setup.sh` mirroring the PowerShell entry point — no signing
  section because Linux has no Authenticode gate; the Sigstore attestation is
  the whole provenance story). The crate's first-ever Linux compile caught a
  real one: the non-Windows `UNINSTALLER_NAME` was dead code under
  `-D warnings`, because off Windows no uninstaller binary is ever copied.
- **GUI uninstall on Linux, zero extra megabytes:** re-running the same
  AppImage detects the existing install (via the `.desktop` entry it wrote —
  now spec-quoted, so directories with spaces survive a round trip; unit
  tests cover hostile paths) and offers "remove it instead" on the welcome
  screen — the identical staged uninstall flow uninstall.exe runs on Windows.
  Reinstall prefills the existing directory instead of quietly starting a
  second copy in the default one. `uninstall.sh` remains for whoever deleted
  the AppImage.
- `stop_processes` now actually stops processes off Windows (`pkill -x`) —
  the log line said so while the `#[cfg(windows)]` loop did nothing.
- **GitHub retired `macos-13` runners** (Dec 2025): the v0.1.1 `release` run
  queued forever on it, so `regent-macos-x86_64.tar.gz` never shipped. Intel
  now rides `macos-15-intel` (the last Intel label, gone Aug 2027), and
  `release.yml` gained the same `workflow_dispatch` backfill door
  `installer.yml` has.

## 2026-07-16 (g) — v0.1.1: the GUI installer ships

**Goal:** put `Regent Setup_0.1.1_x64-setup.exe` on the release page — the GUI
installer existed only as local builds and CI artifacts until now.

Version 0.1.0 → 0.1.1 across every surface (workspace, Installer, Desktop, CLI
`package.json` + `brand.ts`), locks refreshed, `--frozen-lockfile` verified
against all three bun lockfiles. The tag fires two workflows: `release`
(deacon+CLI archives per OS, the one-liner's diet) and `installer` (the Setup
exe, built from source with Sigstore provenance, unsigned until SignPath/Azure
lands — SmartScreen's "More info → Run anyway" applies and the release notes
should say so).

Everything in 2026-07-16 (a)–(f) rides along: the proven install→uninstall
round trip, Setup self-discard, elevation, ollama-cloud as a provider, the
fastembed cache fix, Chorus, and automatic signing wiring.

## 2026-07-16 (f) — Chorus is the brand font; installer hardening; auto-signing

**Goal:** retire the personal-use Kontes font (tracked in the public MIT repo —
a redistribution right the licence never granted), harden the installer paths
that elevation changed, and make signing automatic the day a certificate exists.

- **Chorus (by Dazor) is the official display font** — owner decision, picked
  off a side-by-side specimen page against five other candidates on the app's
  own bone/grey backgrounds. Freeware with an explicit free-commercial-use
  grant; `LICENSE-chorus.txt` beside each copy records the verbatim grant and
  that the font is bundled under the author's terms, NOT this repo's MIT.
  Swapped in all three surfaces: Installer, Desktop, and the voice server
  (where the font is `include_bytes!`-compiled into the binary — content-type
  and route updated with it). `size-adjust: 115%` in each `@font-face` because
  Chorus draws small for its em box — scaling the face keeps every existing
  font-size correct instead of retuning screens.
  - Kontes `git rm`'d from the Installer and voice server (the Desktop copy was
    never tracked). Reverses the 2026-07-14 "font stays" decision. The blobs
    remain in git history; purging would rewrite public main.
  - Desktop `.gitignore` gets `!public/fonts/CHORUS-BLACK.otf` — the ignore
    rules for personal-use fonts stay, the freeware one ships.
- **Install/uninstall review (three fixes):**
  - *"Launch Regent" no longer runs the app as administrator.* A direct child
    of the (now elevated) installer inherits the admin token — wrong for an app
    that browses and runs a deacon, and UIPI breaks drag-and-drop into elevated
    windows. The launch goes through Explorer, which uses the desktop token;
    the deacon pin arrives via the WM_SETTINGCHANGE broadcast Explorer honours.
  - *`check_location` no longer litters.* Probing `D:\Program Files\Regent` and
    backing out stranded an empty directory that needed administrator rights
    just to delete (observed, not theorised). The probe now unwinds exactly the
    directory chain it created; pre-existing directories survive.
  - *The Setup self-discard guard checks containment, not just equality.*
    Installing INTO the Setup directory (or Setup unpacked inside the target)
    would have let NSIS's recursive uninstall delete the fresh install.
- **Signing is automatic when configured** (`scripts/build-setup.ps1`, the one
  build entry point): set `REGENT_SIGN_THUMBPRINT` (store cert) or
  `REGENT_SIGN_COMMAND` (Azure Trusted Signing / cloud HSM, `%1` placeholder)
  and every build signs; neither set builds unsigned with a loud warning and
  reports `signed: NotSigned`. One signed build covers all shipped executables:
  NSIS signs its own uninstaller with the same command, and the GUI
  `uninstall.exe` is a byte copy of the signed installer. BUILDING.md records
  the certificate routes — Azure Trusted Signing ~$9.99/mo recommended (what
  Nous Research signs hermes with; open to individual developers), and the
  SignPath Foundation verdict: **ineligible**, their terms require all-OSI
  components and Chorus is freeware, not OSI.

Verified: installer cargo tests 7/7 (new: location-litter unwind, overlap
containment both ways), clippy `-D warnings` clean, voice server compiles with
the embedded font, both frontends build, and `build-setup.ps1` ran end to end
(67.5MB, honest `signed: NotSigned`).

## 2026-07-16 (e) — ollama: local and cloud are two providers

**Goal:** `regent setup` offers Ollama's hosted service as its own choice,
instead of assuming every `ollama` is the daemon on localhost.

- **`ollama-cloud` is now a `ProviderKind`.** It was previously reachable only
  as an `ollama`-kind entry someone remembered to repoint at `ollama.com` — the
  wizard offered one "ollama" and hardcoded it as local. Local and hosted differ
  by endpoint and key, not protocol, which is exactly the relationship
  Openai/OpenRouter and Groq/DeepSeek already have as separate variants.
  `ProviderKind::ALL` feeds the wizard's picker, so both now reach onboarding.
  - `#[serde(rename = "ollama-cloud")]`: the lowercase default would silently
    have been `ollamacloud`.
  - Shares `OLLAMA_API_KEY` (same account), carries the hosted catalog as its
    `default_models` (local stays empty — only the machine knows its pulls).
  - The `kind: ollama` + `base_url: ollama.com` sniff in `curated_defaults`
    stays: existing configs keep working.
- **`regent setup --provider ollama-cloud` no longer reports on localhost.**
  `isLocal` was `provider === "ollama"`, so configuring the *hosted* service
  printed "ollama is not reachable at localhost:11434 — install it" and
  defaulted the model to `llama3.2`. Only the local daemon is probed now, and
  the hosted default is `glm-5.2`.
- **A test's fixture became real.** `config_ops_tests` used `"ollama-cloud"` as
  its canonical invalid enum — guarding the config-bricking bug from
  2026-07-16 (a). Now that the value is valid it would have passed for the wrong
  reason, so it asserts on `"ollama-hosted"` instead. The behaviour it guards is
  unchanged; only the example moved.

**Verified:** the deacon boots against `model.provider: ollama-cloud` — the exact
config that used to be fatal — and logs `provider=OllamaCloud model=glm-5.2`.
150 deacon tests, 10 CLI setup tests, workspace clippy clean under `-D warnings`.

## 2026-07-16 (d) — installer: run the thing, fix what breaks

**Goal:** execute the `wire`/`app`/uninstall stages that had never run, and stop
Setup from installing itself. Everything below was found by running it — none of
it was visible to the tests or to reading the code.

- **Setup discards itself** (`setup.rs`, new). NSIS treated Setup as an app to
  install: ~80MB unpacked and a second "Regent Setup" row in Apps & features,
  both parked for good. A successful install now runs the uninstaller NSIS
  already wrote for its own files, matched by `InstallLocation` and refused if
  it would target the install directory. Verified: 2 Apps & features rows → 1,
  ~80MB → 0, `uninstall.exe` still 9.4MB.
  - The obvious fix — `include_bytes!` the payload, ship a bare exe — was
    rejected: the payload is a sibling resource, which is *why* the self-copied
    uninstaller costs 10MB and not 70MB. Embedding it would park a ~75MB
    uninstaller on every install, worse than the 65MB it set out to save.
- **The uninstaller could never delete its own directory.** `schedule_self_delete`
  slept a guessed 2 seconds, but it is scheduled while the "Removed" screen is
  still up — so `uninstall.exe` was still open, Windows will not unlink a mapped
  image, and 9.4MB was orphaned on every run a person actually drove. It could
  only ever have worked if the window were closed within 2 seconds. Now waits on
  the process rather than the clock.
- **Nothing can delete its own working directory.** Both cleanups inherited the
  installer's cwd — the very directory they had to remove — so contents went and
  the folder stayed. Both now stand in `%TEMP%`.
- **Setup asks for administrator up front** (`elevate.rs`, new; ADR-036),
  reversing the per-user-only stance in BUILDING.md. By self-relaunch, not a
  `requireAdministrator` manifest: NSIS hands off with `RunAsUser`, a
  CreateProcess-family call that fails with ERROR_ELEVATION_REQUIRED instead of
  prompting. A refused prompt still installs per-user.
- **The install location is checked while it can still be changed**
  (`check_location`). It was free text on a screen promising "no administrator
  prompt", so `D:\Program Files\Regent` died stages later in a raw PowerShell
  stack trace. Browsing to a folder now appends `\Regent` rather than scattering
  `bin/` and `app/` into it.
- **Security: an elevated process trusted a user-writable value.** `setup.rs`
  read `UninstallString` from HKCU — writable by anything running as the user —
  and executed it. Harmless when it ran as the user; a privilege-escalation
  vector once elevated. The path must now live inside the directory being
  removed.
- **87MB of model cache was one build away from shipping.** `payload/` held a
  stray `.fastembed_cache` that `build-payload` never staged, and
  `resources: payload/**/*` bundles that directory wholesale. The build scripts
  now prune anything they did not put there. Payload 158MB → 71MB.

**Verified end to end on Windows** (install → launch → uninstall, driven by
hand): deacon pinned, shortcut and Apps & features entry written, PATH left
`REG_EXPAND_SZ` with its `%VAR%` entries un-expanded, and after uninstall
`HKCU\Environment` byte-for-byte identical to a pre-test export. `~/.regent`
untouched throughout.

**Known, not fixed:** launching the app writes an 87MB `.fastembed_cache` into
its own install directory (cwd-relative), which will fail outright for a
non-admin user under `D:\Program Files` — a deacon/app fix, not an installer
one. macOS and Linux remain unbuilt and unrun. Nothing is code-signed.

## 2026-07-16 (c) — installer: GUI uninstaller

**Goal:** an uninstaller `.exe` with the installer's components and design.

- **One binary, two modes** — not a second app. The `wire` stage copies the
  running executable to `<install_dir>\uninstall.exe`, and `mode()` routes on
  the name it was launched under, so Apps & features (no arguments) and an
  Explorer double-click both land on the uninstall flow. A separate Uninstaller
  app would have duplicated the tokens, the primitives, the state machine,
  Progress, and Failure — and drifted from them.
- The copy costs ~10MB, not 70MB: the payload is a sibling resource rather than
  part of the executable, and uninstall mode never reads it.
- **Reuses everything:** Progress (now taking a `title`), Failure, LogoMark,
  PageHeader, Button, the event channel, and the three stage IDs — run in
  reverse, app before the core it depends on, with `freshStages(mode)` ordering
  the list so the ticks still land top to bottom.
- **New:** `Confirm` (says what is *kept*, not just what goes — "will this
  delete my API keys?" is the only question that matters there) and `Removed`.
  A `danger` Button variant, because a destructive confirm must not wear the
  same teal as "Install" in the same screen position.
- **`uninstall.ps1` is gone** — the generated script was a second implementation
  of the same removal. `wire::unwire` is now the literal inverse of `wire::run`,
  in Rust, over the same staged UI. PATH matching is case-insensitive and
  separator-normalised, since what went in came from a text field.
- **Tests:** mode routing (getting it backwards means Apps & features opens the
  *installer*) and a guard that `UNINSTALLER_NAME` cannot drift from what the
  router matches — that drift would be silent.
- Verified: `tsc --noEmit`, `vite build`, `biome check`, `cargo clippy`,
  `cargo test` (4 passed) all green.
- **Not yet run:** the uninstall flow has never executed against a real install.

## 2026-07-16 (b) — installer: real install (Phases 0, 2b, 3, 4)

**Goal:** finish the unified GUI installer — actually place the binaries,
polish, and package.

- **Phase 0 — payload builder.** `scripts/build-payload.{ps1,sh}` release-builds
  the deacon, compiles the CLI to a single binary, packages both as the
  release-shaped archive, builds the desktop app (`--no-bundle`), and stages
  everything plus the install script into `src-tauri/payload/`, which
  `tauri.conf.json` bundles as resources. Setup needs no network at install time.
  Skip flags (`-SkipCore` / `-SkipApp`) for iteration.
- **Phase 2b — real placement.** `install.rs` runs the bundled
  `install.ps1`/`install.sh` with `REGENT_LOCAL_ARCHIVE`, streaming stdout+stderr
  to the live log (both pipes drained concurrently — draining one first
  deadlocks), then copies the app. `wire.rs` writes the desktop shortcut and the
  `HKCU` Apps & features uninstall entry. The uninstaller leaves `~/.regent`
  alone: uninstalling an app is not consent to delete someone's data.
- **`REGENT_NO_PATH`** in both install scripts, so the "add to PATH" checkbox
  means something. One implementation of "extract and put on PATH", not two.
- **Dropped the "all users" option** — it needs an elevated-relaunch path, and
  the decision was per-user + a directory input. Per-user needs no elevation.
- **Motion policy reversal (bug).** Every animation was gated behind
  `motion-safe:`, i.e. `@media (prefers-reduced-motion: no-preference)`. Windows
  reports `reduce` merely from Animation effects being off — a common
  performance preference, not a vestibular need — so the installer was inert on
  such machines. Animations now apply unconditionally, and the reduced-motion
  block redefines each keyframe as an opacity-only fade: no movement for anyone
  who asked for none, no dead UI for everyone else.
- **Security fixes, found reviewing my own diff:** install paths come from an
  editable text field, so `C:\Users\O'Brien\Regent` broke out of PowerShell
  quoting (`ps_lit` escapes `'`→`''`); `\"` is not a PS escape, so the registry
  write would have failed (`reg.exe` now invoked via argv — no shell to quote
  for); `Remove-Item -Path` treats `[ ]` as a wildcard, so an uninstall could
  silently remove nothing (`-LiteralPath` throughout); the uninstaller cannot
  delete its own folder while running (detached shell, path via env var).
- **Contrast fix:** white on the brand teal `#00A19B` is 3.2:1 — under WCAG AA.
  Installer teal deepened to `hsl(178 100% 25%)` → 4.8:1 on buttons.
- **Deacon resolution (bug, found tracing the launch path).** The desktop app's
  `find_deacon()` falls back to PATH, and our layout gives it nothing else to
  find — so unticking "add to PATH" left the app unable to reach its backend at
  all, and even with PATH ticked, "Launch Regent" spawned a child of the
  installer, which predates the PATH write and so never saw it. The `wire` stage
  now persists a user `REGENT_DEACON_PATH`, `launch_app` passes it explicitly to
  the child, and the Linux `.desktop` entry carries it in `Exec`. Uninstall
  removes it.
- **Phase 3 — polish.** Per-letter 1.5s rise on the Welcome wordmark (blur
  bridges the stagger); stage marks scale in from 0.6, never 0; `role="status"`
  + `aria-live` on the stage list with `sr-only` status text, since the log
  streams too fast to announce.
- **Assets:** logo → WebP, 812KB → 9KB, inlined as a data URI so it paints with
  the screen instead of popping in after a fetch.
- **Phase 4 — packaging.** `digestAlgorithm` + `timestampUrl` set;
  `certificateThumbprint` passed at build time, never committed.
  `docs/BUILDING.md` covers payload contents, per-OS artifacts, install layout,
  uninstall, and signing (config fields verified against tauri-utils 2.9.3
  source, not guessed).
- **Fixed a pre-existing repo bug:** the Desktop app's `bun.lock` was stale —
  `3c2f487` added three/drei/fiber, parallax, and `@gsap/react` to
  `package.json` but committed `package-lock.json` instead of regenerating
  `bun.lock`, so `bun install --frozen-lockfile` failed on the Desktop app.
- Verified: `tsc --noEmit`, `vite build`, `biome check`, `cargo clippy`,
  `cargo fmt --check` all green; payload staged (71MB); Setup `.exe` built.

## 2026-07-16 — installer: Tauri shell (Phase 2a) + offline mode + light redesign

**Goal:** make Setup a real native window, lay the groundwork for the real
install, and refine the UI per owner feedback.

- **`src-tauri/` Tauri shell** (compiles clean via `cargo build`): window
  "Regent Setup" 880×620; `start_install` command streaming staged progress
  over an `install-event` channel; `default_install_dir`; native folder picker
  (dialog plugin). Bundle targets nsis/dmg/appimage + WebView2 embedBootstrapper.
- **Frontend wired to the backend** — invoke + event subscription drive the
  Progress screen; the browser preview still simulates so `bun run dev` walks
  the whole flow without the native shell.
- **Offline install mode:** `install.ps1` + `install.sh` install from a bundled
  archive via `REGENT_LOCAL_ARCHIVE` (Option A); the download/source path is
  unchanged. Both parse-verified.
- **UI:** forced the light bone theme; removed the in-window header (the OS
  title bar carries it); brand mark in original colour, no tile; big teal
  `REGENT` wordmark on Welcome; mark on the Finish screen only.
- **Phase 2b (next, blocked on Phase 0):** real placement — run the bundled
  script against the bundled archive, copy the app, write PATH / shortcuts /
  the uninstall entry.
- Verified: `tsc --noEmit` + `vite build` green; `cargo build` finished; both
  install scripts parse.

## 2026-07-15 (c) — unified GUI installer (Phase 1: UI scaffold)

**Goal:** replace the split, headless installers with one graphical
`Regent Setup` that installs the deacon, CLI, and desktop app together —
studied against the Hermes bootstrap-installer, styled to the Regent app.

- **New `src/regent-app/Installer/`** — a Tauri + Vite + React app matching the
  Desktop stack (React 19, Vite 8, Tailwind 4, TS 7), reusing the Desktop app's
  exact design tokens, Kontes display font, and icon so Setup reads as the same
  product.
- **Six screens, dev-previewable:** welcome → license (MIT) → location &
  options (per-user default + editable directory, PATH/shortcut/all-users
  toggles) → staged progress (+ live log) → finish / failure. State machine in
  `App.tsx`; emil-style motion (motion-safe `fadeIn`, `active:scale-.97`,
  reduced-motion respected), keyboard-focusable scroll regions, AA-contrast
  tokens, dark/light.
- **Architecture (signed off):** Option A — self-contained bundle that runs the
  existing `install.ps1`/`.sh` in a local/offline mode; per-user default with an
  editable install dir; code-signed; Windows + macOS + Linux.
- **Test the UI as a dev** (no native build): `cd src/regent-app/Installer &&
  bun install && bun run dev` → http://localhost:3100 — walks the whole wizard
  with a simulated install.
- **Phase 2 (next):** Rust backend (place bundled binaries, real staged events,
  PATH/shortcuts/uninstall), then per-OS packaging + signing.
- Verified: `tsc --noEmit` clean, `vite build` green (26 modules), dev server
  serves HTTP 200 at :3100. Three fresh-eyes review loops fixed: TS7 `baseUrl`
  removal, CSS ambient types, a `tauri dev` dead-end, scroll-region keyboard
  access, and a missing `.gitignore`.

## 2026-07-15 (b) — official Desktop installer + install.ps1 source fallback

**Goal:** the desktop app had no installer — only a manual dev build. Ship one
that builds the app and everything it needs, without duplicating the CLI
installer's deacon logic.

- **`install.ps1` gained a source-build fallback** (the `.sh` already had one):
  when no prebuilt release exists, it clones `~/.regent/src` and builds the
  deacon+CLI from source instead of exiting. This makes it the single deacon
  provisioner on Windows too — previously a no-release Windows box couldn't
  install at all.
- **`scripts/install-desktop.ps1` + `install-desktop.sh`:** the desktop
  installer now **delegates** the agent core to that canonical installer
  (`install.ps1`/`install.sh`) — release-first with source fallback — instead
  of re-implementing the deacon build (skips it entirely if the deacon is
  already installed). It then pins `REGENT_DEACON_PATH` (the installed app
  lives outside the repo and can't reach `target/`) and runs `tauri build` to
  produce the native installer (`.msi`/`.exe` · `.dmg`/`.app` ·
  `.deb`/`.AppImage`), printing its path. Windows `--run` launches it.
- Runs from a checkout or clones `~/.regent/src`; same
  `REGENT_REPO`/`REGENT_BIN_DIR`/`REGENT_SRC_DIR` overrides. Linux prints the
  extra WebKitGTK/GTK deps Tauri needs.
- Verified: all four installer scripts parse clean; `cargo build --release -p
  regent-deacon` (the fallback's load-bearing step) produces the binary. Docs:
  README desktop note + `docs/development/desktop.md` lead with the installer.

## 2026-07-15 — bug-backlog sweep: onboarding wizard, agent editors, honest Memory Home, usage-ledger fix, log forensics

**Goal:** work the owner's 2026-07-14 bug backlog (docs/plans/bug-backlog-2026-07-14.md)
plus the onboarding UX feedback, without breaking anything. Verified per change:
CLI `bun test` 56/56 + `tsc` clean + recompile; `cargo test -p regent-deacon -p
regent-skills` all green; Desktop `npm run build` clean. Three fresh-eyes review
loops over the full diff (loop 1 caught the welcome-name "I" regex edge; loop 2
verified style/RPC contracts; loop 3 re-ran every gate).

- **First-run wizard gate fixed (backlog #7):** any deacon-booting command
  (e.g. `regent model list`) seeded config.yaml and silently skipped onboarding
  forever. Gate is now a wizard-written `.setup-done` marker (or existing
  `.env`) — `features/setup/domain/firstRun.ts` + unit tests.
- **Interactive setup wizard (owner UX feedback):** bare `regent setup`/first
  run now opens an Ink TUI styled like the chat: REGENT banner header,
  arrow-key provider picker fed by the new deacon RPC **`providers.catalog`**
  (`ProviderKind::ALL` — all 18 kinds + curated models, single source of
  truth), per-provider model list with type-to-filter (unmatched text = custom
  id; free text for ollama), **masked** API-key input, a "Tell me about
  yourself" step saved to the `about` persona row with a personalized crowned
  welcome, review screen, Esc-goes-back everywhere. Base URL is flag-only
  (provider defaults live in the deacon). Linear prompt flow kept for
  flags/non-TTY/no-deacon; persistence shared in `domain/writeSetup.ts`.
- **Data-directory picker in onboarding:** a wizard stage chooses where
  `.regent` lives (config, keys, memory, skills). Persists via a one-line
  pointer at the default `~/.regent/.home` — the only place resolvable before
  config exists; `REGENT_HOME` env and `-p` profiles still win (the wizard
  warns when env would override). The CLI and the deacon it spawns share the
  resolution; `uninstall --purge` follows the pointer. This also answers
  backlog #6's open question about a first-class home setting.
- **`agents edit <name>` is now usable (backlog #1):** bare edit opens a
  field-by-field editor (description/prompt/model/tools, Enter keeps, Y/n
  confirm) instead of silently re-saving; `agents show` prints multi-line
  prompts as a block. Skills-per-agent deferred (needs store+dispatch support).
- **Desktop Agents settings page (backlog #2):** new section — agent rail,
  full editor (name/description/system prompt/model/tools), save via
  `agents.set`, two-step delete, `+ New agent`.
- **Memory Home told honestly (backlog #6):** `memory.home` can never take
  effect (the deacon resolves REGENT_HOME before config.yaml is read), so the
  app now explains how to actually move it, `regent config set memory.home`
  errors with the same guidance, and `memory.embeddings` became a real
  editable toggle in Workspace.
- **Skills usage ledger no longer corrupts (backlog #4 contributor):**
  `.usage.json` was torn by concurrent deacons' in-place writes, and the reset
  fallback wiped all usage telemetry on nearly every boot. Atomic temp→rename now.
- **Chat cutoffs diagnosed from logs (backlog #3):** `api_calls=91` wrap-ups =
  main chat exhausting `max_iterations` 90 (by design, needs a Desktop
  "Continue" chip — fix path recorded in the backlog with the
  `budget_exhausted` surface to expose); `api_calls=9` = review sessions'
  8-cap; compaction circuit-breaker session-splits observed right before one
  cutoff. #4 (recall) partially audited: local memory writes are NOT
  approval-staged, retrieval evals pass — capture-side instrumentation is the
  next step. #5 (doc-forge) has no failure evidence in logs; needs live repro.

## 2026-07-14 (f) — new Regent app icon

**Goal:** replace the placeholder desktop icon with the real Regent mark.

- New source art at `assets/logo/MAIN/icon.png` (1024×1024) + `icon.ico`.
- Regenerated the full Tauri icon set with `tauri icon` — every
  `src-tauri/icons/` size (32/64/128/128@2x, `.ico`, `.icns`, the Windows
  `Square*`/`StoreLogo` set) plus the iOS `AppIcon-*` and Android
  `mipmap-*` launcher sets. `tauri.conf.json` already pointed at these paths,
  so no config change.
- Windows embeds the icon into the exe at compile time; `cargo clean -p
  regent-desktop` cleared the stale build so the next `tauri dev`/`build`
  re-embeds the new mark.

## 2026-07-14 (e) — auto mode (approve everything) + write_file stops popping Explorer

**Goal:** a user-toggleable auto mode for the coding path that approves every
tool gate, settable from both the desktop app and the CLI — and kill the
annoyance where every file the coder created popped a File Explorer window.

**Auto mode (config `tools.auto_approve`, default off):** the core `AllowAll`
handler already existed but was reachable only via `REGENT_AUTO_APPROVE`. Now:

- `ToolsConfig.auto_approve` (deacon `domain/config/runtime.rs`) — a real
  config field, so `regent config set tools.auto_approve true` works and the
  `config.set` whole-file validation gate applies.
- `ConfigGatedApprover` (`session_manager/session_ctx.rs`) wraps the RPC
  prompt handler and checks a shared `AtomicBool` PER REQUEST — the
  dispatcher's `apply_config` stores the flag on every `config.set`, so the
  toggle reaches OPEN sessions instantly, both directions. `ask_user` is
  exempt: auto mode skips permission prompts, it does not answer the agent's
  questions (unlike the headless voice env-var path, a human is present).
  4 unit tests (`session_ctx_tests.rs`). Env `REGENT_AUTO_APPROVE` unchanged;
  gateway/MCP/cron surfaces keep their own defaults (prompt / DenyAll).
- Desktop: new Settings → **Code** page (`CodeSection.tsx`) with the toggle
  bound through the generic `useConfig`/`ConfigField` engine; Safety is
  sandbox-only again and honest about it. Nav + search keywords registered.
- CLI: `regent code settings` shows code settings; `regent code settings auto
  on|off` flips the flag via the validated `config.set` RPC (applies live).
  Listed in `regent help`.
- CLI bug fixed along the way: `regent code --yes` only skipped the
  client-side plan confirm — in-run `approval.request` notifications
  (dangerous shell, move/copy/delete, ask_user) had NO subscriber and stalled
  ~120 s server-side before auto-denying. `--yes` now subscribes before
  `code.plan`, auto-answers approvals for this command's own sessions only
  (ids learned from `session.created`/`code.started`; the one-shot spawns a
  dedicated deacon), prints a grey "auto-approved: …" notice per answer, and
  unsubscribes in `finally`.

**Explorer-popping fix:** `WriteFileTool` (`regent-tools/infra/files.rs`) no
longer calls `reveal()` for brand-new files — a coding run creates many files
and each popped an `explorer /select` window. Generated images keep their
reveal (rare, deliberately user-facing, still `REGENT_REVEAL_FILES`-gated and
throttled).

**Verified:** workspace `cargo test` 0 failures, clippy 0 warnings, fmt clean;
CLI `bun run typecheck` + `bun test` 46 pass / 0 fail + biome clean on touched
files; desktop `tsc --noEmit` clean. Three review passes (found + fixed:
`applyLabel` misuse, mid-file test hook, section keyword drift).

## 2026-07-14 (d) — structural 200-line sweep, tranche 1: 28 files split, all verified per-commit

**Goal:** the user-ordered structural sweep of every file past the 200-line
rule, WITHOUT breaking anything. Method (proven safe over 15 commits): move
whole items to a sibling module opening `use super::*;` (child modules see
parent privates), parent re-exports moved pub types so every existing path
stays valid, visibility widened only where the compiler demands
(`pub(super)`/`pub(crate)`), `cargo check` → crate tests → commit per file.
Line-parity vs HEAD verified on the mechanical moves.

**Split (before → after, new modules):** graph orchestrators 497→186
(+semantic/views/tests); deacon queries 429→148 (+board_queries/
memory_queries), build 438→~185 (+prompt_lines/catalogs), bin 430→186/176/141
(regent-deacon/{main,routing,boot}.rs, bin path updated, live RPC
smoke-tested), session_ops 400→162 (+prompt_ops/turn_errors), model_ops
333→111 (+providers_ops/support), env_ops 306→198 (+env_catalog),
dispatcher/mod 283→167 (+wiring/catalog_data), webhook 349→118
(+inbound/delivery), registry 266→176 (+registry_ext), webhook/tests
351→213+144, sm lifecycle 277→124 (+session_ctx), sm mod 275→240
(+turn_meta), provider_catalog 268→70 (+model_lists data table 203);
tools memory_tools 379→152 (+actions/session_tools), catalog 322→178
(+tiering), play 287→103 (+resolve); agent turn 364→279
(+turn_support/wrap_up), agent/mod 317→182 (+resume/telemetry); gateway bin
372→99/198/89; store graph 286→191 (+graph_edges), sessions 278→168
(+session_messages); skills library 275→208 (+index_render); voice turn
327→228 (+synth), deacon 272→180 (+stream); code harness 273→230 (+prompts);
vendored paddle-ocr-rs lib tests → tests.rs.

**Documented exceptions (cohesion beats the number):** agent turn.rs 279
(run_turn IS the loop), harness.rs 230 (the phase spine), voice turn.rs 228
(one call turn), model_lists.rs 203 + skills library 208 + webhook tests 213
(data/test tables). Vendored logic (paddle-ocr db_net/ocr_lite, or-mcp
multi_client) exempt — restructuring third-party inference code is risk with
zero functional gain.

**Tranche 2 (same session, commits →622beb9):** kernel speech 255→124
(+speech_types re-exported), computer_use 245→203 (+parse), web_search
239→152 (+web_fetch), agent lifecycle 242→168 (+history_levers), tools
contracts 235→173 (+permissions re-exported), feishu 262→186 (+files).
34 files split total across 21 commits; checkpoint after each and at the
end: workspace tests exit 0 (68 suites), clippy 0, fmt clean.
key_tool/catalog.rs (241) joins model_lists.rs as a data-table exception.
**Remaining (~10 borderline 210-250 + big test files):** whatsapp/discord
249, wecom 244, slack 228, store schema 227, discord_interactions 223,
gateway contracts 222, openai_stream 219, gateway runner 219, ledger 218;
tests library_behavior 327, gateway_behavior 265, learning_loop 254,
store_roundtrip 253, deacon_basics 249/238/231, golden_retrieval 235.

**Verified:** full `cargo test --workspace` exit 0 (68 suites), clippy 0
warnings, fmt clean — re-run after every single split; deacon additionally
smoke-tested live over stdio RPC after its bin restructure.

## 2026-07-14 (c) — zero clippy warnings: Problems-panel cleanup

**Goal:** user asked for the editor's yellow/red marks gone. The red ~2K were
stale rust-analyzer state after the vendored workspace member landed (cargo
builds green; fixed by restarting the RA server / reloading the window). The
yellows were 18 real clippy warnings — all fixed, workspace now at **0**:

- `doc_lazy_continuation` ×12 — doc-comment list continuations indented (or
  reflowed to a paragraph): camera.rs, config_ops.rs, model_ops.rs,
  backfill.rs, orchestrators.rs.
- `items_after_test_module` ×3 — mid-file `mod tests` blocks moved to sibling
  files (test-count parity verified against HEAD: 1/2/1 moved, 0 lost):
  store `db.rs` → `db_tests.rs`, tools `memory_tools.rs` (421→~370 lines) →
  `memory_tools_tests.rs`, `search_providers/mod.rs` → `tests.rs`.
- Semantics-preserving one-liners: `repeat_n` (fence.rs), `split_once`
  (key_tool/env_file.rs), `sort_by_key(Reverse)` (token_budget.rs test),
  let-chain collapse (artifacts_ops.rs), `into_iter` removal (vendored
  ocr_lite.rs).

**Verified:** `cargo clippy --workspace --all-targets` = 0 warnings,
`cargo fmt --check` clean, full `cargo test --workspace` exit 0.

## 2026-07-14 (b) — review pass over Waves 1–4, PaddleOCR rung for read_document, banner-trail fix, security-audit hardening

**Goal:** user-ordered sequence: review every shipped Wave 1–4 change for
correctness of logic and flow, fix what the review and new bug reports
surfaced, then add local OCR so scanned/image documents actually read.
Verified three times over (full workspace tests ×3, clippy, fmt, CLI bun
tests + tsc, desktop tsc — all green each pass).

### Review findings → fixes
- **CLI banner trail + exit duplication (user-reported)** — the deacon was
  spawned with `stderr: "inherit"`, so its boot/drain logs wrote into the
  terminal mid-Ink-render; every foreign line desyncs Ink's frame erase
  (stacked partial banners at launch, duplicated chat input at exit). The
  deacon's stderr is now DISCARDED by default (its redacted rolling file under
  `~/.regent/logs/` already has everything); `REGENT_LOG=…` restores terminal
  streaming. `regent` binary rebuilt + relinked. (`spawn.ts`)
- **`export_vision_route` marker was global, not per-var** — after boot 1 set
  the marker, a config reload would clobber a genuinely user-set
  `REGENT_VISION_*` var. The marker now stores the exact var names this
  function exported; only those refresh. Also: switching to a provider with no
  OpenAI-style route (Anthropic / keyless) now CLEARS our exported vars so
  documents never keep flowing to the provider the user left. (`regent-deacon.rs`)
- **`regent security audit` false positives/negatives (user-asked)** —
  (a) the secret lint flagged `providers.*.api_key_env` (an env-var NAME, the
  healthy pattern) — now `_env`-suffixed keys and UPPER_SNAKE reference values
  are exempt; (b) key presence only checked `REGENT_API_KEY` — now the union
  of that plus every configured `api_key_env`, in the environment or `.env`.
  Helpers exported + 5 bun tests (`securityCommand.test.ts`).
- **read_document polish** — the model-direct skip reason now also rides the
  local-extraction ERROR path (both rungs' failures named in one message);
  non-JSON provider error bodies include the HTTP status; `content` returned
  as an array of parts (some providers) no longer reads as an empty reply.
- **Doom-loop nudge wording** — no longer claims "identical results" (only
  name+arguments are compared); steering text shouldn't lie to the model.
- Reviewed clean: retry-after backoff, compaction breaker (completes the
  in-flight split then locks), ask_user/approval plumbing (empty feedback
  degrades to Deny), shell hooks, mid-tier collapse, truncation spill,
  permission rules, partitioned dispatch, budget wrap-up, fix-retry loop,
  explore scout, todo tool, diagnostics.

### PaddleOCR rung (read_document ladder rung 4)
- When extraction yields near-empty text (<200 chars — scanned PDF, photo
  deck), the document's images are OCR'd **locally** with the official
  PP-OCRv4 det/cls/rec models (RapidOCR's ONNX exports of the same weights —
  ONNX is what lets them run on the `ort` runtime fastembed already ships;
  no Paddle C++ stack). Models (~16 MB) download once from Hugging Face into
  `~/.regent/models/ocr` (temp-then-rename; size floor against error pages).
- PDF page images come from a new lopdf-based `/Image` XObject extractor
  (JPEG verbatim, Flate 8-bit RGB/Gray rebuilt; JBIG2/CCITT skipped with a
  count; largest-first, 12-image cap). OOXML media reuses the existing rels
  extraction. OCR text replaces the thin text with `source: "local-ocr"`;
  every failure degrades to an `ocr: skipped …` field, never a failed read.
- `paddle-ocr-rs` 0.6.1 **vendored** at `src/crates/paddle-ocr-rs` (Apache-2.0,
  attribution in its Cargo.toml): upstream pins ort rc.10/ndarray 0.16 which
  cannot coexist with fastembed's ort rc.12/ndarray 0.17 — pins bumped and the
  four rc.12 API drifts fixed (builder error type folds, `inputs()`/`name()`
  methods, `custom()` metadata shape); upstream fixture tests marked ignored.
  OCR runs under `spawn_blocking` (panic-isolated), engine cached in a
  `OnceLock<Mutex<…>>`.
- **Live-verified**: rendered a text PNG, ran the ignored e2e —
  `OCR read: Regent reads scanned pages 2026`. Blank-page path verified too.
- Doc deps bumped to latest per user: zip 8, calamine 0.36, pdf-extract 0.12,
  lopdf 0.44 (+ image 0.25). documents SKILL.md teaches the full ladder.

### Editor lint noise (user-reported)
- Root `.markdownlint.json` + `.vscode/settings.json` silence line-length
  squiggles (MD013/MD033/MD041; ruff/pylint/flake8 line length) across docs,
  python-voice-server, and the app/web folders. Repo discipline is file
  length, not line width.

### File-size sweep (tranche 2, mechanical)
- 30 more files' trailing `#[cfg(test)]` mods extracted to sibling
  `*_tests.rs` via `#[path]` (delegation/tool, mom/mod, constitution,
  diagnostics, titling, provider_kind, 9 gateway platforms, evals, transcript,
  anthropic request/response, openai_compat, realtime lib, speech registry,
  store embeddings/kanban/persona, tools backends/checkpoint/control_app/
  files/file_ops/mcp_server/mcp_tools/sandbox/terminal/video_analyze/
  vision_analyze/web_search, voice vad). read_document/mod.rs split
  structurally (`extractors.rs`). Remaining >200-line files needing REAL
  structural splits (~30, e.g. orchestrators.rs 497, session_manager/build.rs
  438, queries.rs 429, memory_tools.rs 421, agent/turn.rs 364) are deferred —
  mechanical splits of live dispatch code risk the breakage this session was
  told to avoid. Vendored crates exempt by policy.

### Verified
- 3× full `cargo test --workspace` (exit 0 each), `cargo clippy` (remaining
  warnings only in parallel-session-owned files: backfill.rs, key_tool/
  env_file.rs, fence.rs), `cargo fmt --check` clean, CLI 46 bun tests + tsc
  clean, desktop tsc clean, deacon + CLI binaries rebuilt.
- NOT verified live: a real scanned PDF through the full deacon → read_document
  → OCR path (needs a session with such a file); butler carve-out still needs
  a voice-server restart.

## 2026-07-14 — regent-code v2 Wave 4 + six bug hunts: retry-after, compaction breaker, ask_user, shell hooks, documents, butler routing, MoM/agents CLI, research skill, desktop slash parity, file-size sweep

**Goal:** finish the plan's Wave 4 (P3) and fix the user-reported bug list of
2026-07-13/14, without breaking anything (whole workspace green throughout).

### Wave 4 (P3)
- **4a — `retry-after`-aware backoff**: `ProviderError::RateLimited` carries
  `retry_after_ms` (parsed numeric-seconds header at all four 429 sites);
  `run_with_retry` sleeps the server-stated delay (capped at `max_delay_ms`)
  instead of the jittered guess. Tests: header parsing + delay honored.
- **4b — compaction circuit breaker (gap C4)**: a compression pass that fails
  to bring the estimate back under threshold opens `compression_broken` for
  the session (exactly one split, never a split loop) + `tokens_before/after`
  telemetry on every split. Test: `ineffective_compaction_opens_the_circuit_breaker`.
- **4c — `ask_user` tool (gap T4)**: one blocking structured question riding
  the existing approval channel end-to-end. `approval.respond` gained an
  additive `feedback` string; the deacon oneshot is now `(bool, Option<String>)`;
  `DenyWithFeedback` finally has a live RPC producer. In the CLI chat, any
  non-affirmative reply to an approval IS the feedback/answer. Registered for
  code sessions only (chat has the human; SPL catalog gate).
- **4d — lifecycle shell hooks (gap S7, observe-only)**: `tools.hook_tool_start`
  / `tools.hook_tool_complete` config commands spawn fire-and-forget at the
  dispatch seams with `REGENT_HOOK_EVENT/TOOL/PAYLOAD` env (Windows `raw_arg`
  so redirects survive). Blocking pre-hooks deliberately skipped — permission
  rules (3a) own gating. Skipped per the plan's own conditions: `lsp` tool
  (heavyweight), per-model prompts (telemetry-gated).

### Bug hunts (user-reported)
- **Documents (bug 1)** — root cause from sess_7d79…: no document tool, and
  Windows `python3` is a store shim that hangs and exits 0 with no output.
  New `read_document` tool (deferred by default): ladder = (1) model-direct
  PDF read via OpenAI-compatible `file` part — provider failures surface as a
  NAMED `model_direct: skipped: …` reason, e.g. "…likely doesn't accept
  file/document inputs", never a silent downgrade; (2) native extraction
  (pdf-extract / OOXML strip / calamine) + embedded images extracted to the
  scratch area for `vision_analyze` + hyperlinks from rels; (3) text-only.
  New deps: zip 0.6 (already in lock), calamine, pdf-extract. The
  `REGENT_VISION_*` fallbacks now FOLLOW the active provider (exported from
  routing at boot + config reload; user-set values always win; Anthropic
  exports nothing) — fixes the "static provider" complaint. New bundled
  `documents` skill: creation recipes (Edge headless HTML→PDF, OOXML zip,
  python-docx/pptx where python is VERIFIED) + the python3-shim trap.
- **Butler diagram instead of code task (bug 2)** — `VISUAL_EXPLAINER`'s
  override list covered search/browse/screen but not WORK requests; added the
  action carve-out (code_task/kanban/delegate/background_task/terminal/
  send_message) + regression test. Applies after a voice-server restart.
- **MoM setup (bug 3)** — the CLI existed but was buried: new top-level
  `regent mom` (alias `agent`), in help/groups/slash-picker, and the agent's
  CAPABILITIES now teach `mom create … --proposers … --aggregator …` and
  `/mom run <name> "<brief>"`.
- **Agent creation (bug 4)** — backend was complete (`agents.*`); the real
  bug: in-chat commands split on whitespace with NO quote handling, so any
  create-style command with quoted args was mangled. `runChatCommand` gained
  a shell-style tokenizer (+ tests).
- **Research skill (bug 5)** — new bundled `research` skill (Hermes port):
  sweep→read→verify→cite method, the 16 user-listed primary scholarly
  sources, and 21 more source families. Bundled skills now: ponytail,
  code-reviewer, secure-code-guardian, documents, research.
- **Desktop slash parity (bug 6)** — the app chat now executes EVERY known
  command as direct deacon RPCs (subcommand-aware, quote-honoring tokenizer:
  agents create/edit/remove, kanban verbs, memory verbs, skills view/opt,
  mom list/run, config get/set, env, voice, providers models/test, persona);
  terminal-only commands answer with guidance. Slash commands never reach the
  model anymore.

### File-size sweep (task 7, partial)
24 oversized files' trailing test mods extracted to sibling `<stem>_tests.rs`
via `#[path]` (verbatim moves; behavior identical; whole workspace green).
Oversized count 48 → 28; the remainder (session_manager build/queries,
dispatcher session_ops/model_ops, agent turn/mod, graph orchestrators,
memory_tools, catalog.rs, webhook, both bins, voice turn/deacon …) need real
structural splits — deliberately deferred, listed here as the follow-up.

**Verified:** full workspace `cargo test` green, fmt clean, clippy clean (new
code), CLI 41 bun tests + tsc clean, desktop tsc clean, `regent mom` /
`regent agents mom` smoke-tested against real config. NOT verified live: a
real `regent code` dogfood run, butler voice-call behavior (needs voice-server
restart), and a real PDF through the model-direct rung (needs credit).

**Goal:** the plan's P1 and P2 waves ([docs/plans/regent-code-v2.md](../plans/regent-code-v2.md)
§Wave 2–3), same session as Wave 1.

- **2a — fix-retry on red verify (gap H4)**: a red verify now feeds its failure
  output back to the SAME execute agent/session as a fix turn (`fix_prompt`),
  bounded at 2 attempts, before the unchanged revert backstop. Implemented in
  BOTH `CodeHarness::run` (agent kept alive across attempts;
  `with_max_fix_attempts(0)` restores one-shot) and the live deacon
  `code.start` loop. `CodeOutcome`/`CodeStartResult`/RPC/`code_task` carry
  `fix_attempts`; the CLI prints "(after N fix attempt(s))".
  `regent-code/tests/fix_retry.rs`: red→green = 1 fix turn + no revert;
  red×3 = revert.
- **2b — doom-loop guard (gap L1)**: the third identical single-call batch in
  a row is not dispatched — a synthetic steering result comes back instead
  ("…3 times in a row… change your approach"). Window stays saturated, so a
  stubborn loop keeps getting nudged and converges to 2c's wrap-up.
  `regent-agent/tests/doom_loop.rs` proves the tool runs exactly twice.
- **2c — graceful budget exhaustion (gap L2)**: `max_iterations`/token-ceiling
  no longer return `Err(BudgetExhausted)` — one final TOOL-LESS model call
  (`WRAP_UP_PROMPT`) returns done/remaining/where-to-resume as `Ok`, streams
  to the delta sink, drops stray tool calls, and the turns ledger still
  records `budget_exhausted` (flag read by `record_turn_outcome`). Existing
  budget tests updated to the new contract.
- **2d — tool-output truncation with spill receipt (gap T6)**: central in
  `ToolCatalog::dispatch` — results past 30k chars spill in full to
  `ToolContext::scratch_dir` (`<seq>-<tool>.txt`) and the model gets the head
  plus "[truncated — full output at <path>…]"; no scratch dir → head only,
  never an error. The deacon sets the scratch to
  `$REGENT_HOME/artifacts/tool-output` (inside the jail's allowed subtree).
- **2e — explore scout (gap T3)**: new `explore` tool (question + optional
  context) → `SessionManager::run_explore`: a fresh agent on the plan-mode
  read-only catalog subset (explore itself excluded — no recursion),
  `EXPLORE_PROMPT`, 15 iterations / 60k tokens, source `explore`. Parent
  transcript grows by ONE tool result; child session persists.
  `deacon_basics/explore.rs` proves both. `code_task`'s description was
  trimmed again to keep the resident catalog under the 2.2k SPL gate (each
  deferred tool adds a `load_tools` hook line).
- **3a — permission rules as data (gaps S5/S6)**: `PermissionRule
  { permission, pattern, action: Allow|Ask|Deny, feedback }` with
  last-match-wins `*`-wildcard evaluation over the call's subject
  (path/command/url → raw args), carried on `ToolContext` and consulted in
  `dispatch`. Deny returns its feedback AS the tool result; Ask routes
  through the existing `ApprovalHandler`. `ApprovalDecision` gained
  `DenyWithFeedback(String)`; every denial site now uses fail-closed
  `.denied()` (a non-Approve variant can never slip through as approval).
  Scope note: mechanism + wiring only — no rules ship by default (empty =
  behavior unchanged), and the existing terminal jail / sandbox were NOT
  migrated to rules (defense in depth stays physical); config-driven rules
  are the natural follow-up.
- **3b — todo tool (gap T2)**: `todo_write` (full-list replace, rendered
  echo). Registered for CODE-EXECUTE sessions only — chat has `kanban`, and a
  chat registration would re-trip the catalog token gate. Per-session
  in-memory rather than the plan's shared `todos.json` (which would
  cross-clobber concurrent sessions).
- **3c — failing-test-first (gap H6)**: plan prompt now requires a bug-fix
  plan to open with a failing repro test. The plan's repro-test verify fast
  path was NOT built (no reliable filter source in plan metadata yet).
- **3d — mid-tier collapse (gap C3)**: new `domain/collapse.rs` — stale tool
  exchanges lose their fat tool-call ARGUMENTS (`write_file` bodies, patches;
  the half result-pruning never reclaims), stub is valid JSON, ids/roles
  legal, protected tail absolute, same 2k-token batch floor; staleness = 2×
  the pruning horizon so the tiers stay ordered. Runs between `maybe_prune`
  and `maybe_compress` in the turn loop.
- **3e — review phases (rides 1c)**: `regent code --review <skill>`
  (repeatable) / `code.start` `review` param — after the verify/fix loop
  settles (and only when not reverted), each named skill runs one READ-ONLY
  `CodePlan`-kind session over `git diff HEAD` (capped 60k chars) wearing the
  skill overlay; findings append to the report under "## Review — <name>".
  Untracked new files aren't in the diff (noted in code).
- Files >500-line lint respected by splitting: `regent-tools`
  `application/truncation.rs`, `regent-agent` `domain/collapse.rs`,
  permission acceptance test moved to `regent-tools/tests/permissions.rs`.
- Tests: full battery green across the six crates (383 tests incl. new
  fix_retry ×3, doom_loop, budget wrap-up ×3, truncation spill, permissions,
  todo, collapse ×2, explore ×1, code_skill ×2); `cargo fmt` clean; clippy
  clean for new code; `regent-gateway` compiles; CLI `tsc --noEmit` clean.
  Still owed: live `regent code` dogfood run (needs a running deacon).

## 2026-07-13 — regent-code v2 Wave 1 shipped: safe tool dispatch, edit-time diagnostics, bundled skills, coding system prompt

**Goal:** implement all four P0 items of [docs/plans/regent-code-v2.md](../plans/regent-code-v2.md)
(Wave 1 — feedback and voice), leaving `regent code` strictly better.

- **1a — safe tool dispatch (gap L3, the latent correctness bug)**: the turn
  loop dispatched every tool call of a batch in parallel (`join_all`), so two
  `file_edit`s on the same file — or an edit racing the build in `terminal` —
  could interleave. Batches now partition into contiguous runs: read-only runs
  keep `join_all`, mutating runs execute serially in call order; results still
  re-attach in original call order. One deliberate deviation from the plan:
  instead of a `read_only` field on `ToolDefinition` (which would have touched
  ~90 struct literals across 37 files), the classification is a central
  `is_read_only_tool(name)` list in `regent-kernel/src/contracts/tool.rs` —
  same "flipping a tool is a deliberate one-line review" property, 1-file diff.
  Unknown names (all MCP tools) default to mutating/serial. New
  `regent-agent/tests/dispatch_order.rs` proves reads overlap, edits never do.
- **1b — edit-time diagnostics (gap H5)**: new
  `regent-code/src/infra/diagnostics.rs` — after a successful `file_edit` /
  `write_file` / `apply_patch`, the cheap per-language check runs (`cargo
  check -q --message-format=short` / `tsc --noEmit` / `node --check` /
  `python -m py_compile`; 10s timeout, first 15 error lines) and its findings
  ride the SAME tool result as a `diagnostics` JSON field (kept inside the
  JSON so the well-formed-JSON invariant holds — the plan's `<diagnostics>`
  XML-ish block was adjusted accordingly, prompt wording updated to match).
  Diagnostics can never fail an edit: spawn errors and timeouts degrade to
  log-only. Wired via a new `ToolCatalog::wrap_executor` seam into BOTH
  `CodeHarness::execute_phase` and the deacon's live `code.start` sessions
  (the plan scoped it to CodeHarness only, but CodeHarness is test-only today
  — without the deacon wiring the feature would be dead in production).
  `create_session_keyed`'s `plan_mode: bool` became `SessionKind`
  (Chat/CodePlan/CodeExecute) to carry the distinction.
- **1c — bundled skills + harness skills (gaps S2/S3/R1/R2)**: three skills
  now ship in the binary via `include_str!` —
  `regent-skills/skills/{ponytail,code-reviewer,secure-code-guardian}/SKILL.md`
  (bodies per the plan companion §4). `SkillLibrary` merges them under the
  disk repository: disk wins on name collision (user override by name),
  bundled fill the gaps; the curator can't touch them (`created_by` guard +
  they're not on disk + pinned). `code.plan`/`code.start` accept an optional
  `skill` param — the deacon resolves the body via the library and appends
  it to the frozen session prompt as a tier-0 ledger segment (`## Active
  skill: <name>`); unknown names are a hard RPC error. `code_task` gained the
  same optional `skill` parameter (described so the model picks `ponytail`
  for minimal asks); `regent code` gained `--skill <name>`. `code_task`'s
  description was tightened to keep the resident catalog under the 2.2k-token
  SPL P4 gate.
- **1d — coding system prompt (gaps P1/P2)**: `regent-agent`'s 408-line
  `domain/prompts.rs` split into `domain/prompts/{mod,system,constitution,coding}.rs`
  (public API unchanged, constants moved verbatim). New `CODING_PROMPT`
  (communication · tool discipline · verification · scope, per companion §5)
  is prepended to the surface prompt for both harness phases by
  `CodeHarness::new`; `plan_prompt`/`execute_prompt` lost the guidance the
  overlay now owns. `SYSTEM_PROMPT` gained the two ports: memory-application
  conventions (apply without narrating, relevant only, sensitive stays
  unprompted, update-don't-duplicate) and the own-mistakes-plainly line.
- Tests: 359 green across kernel/agent/tools/skills/code/deacon, including
  new `dispatch_order.rs`, `regent-code/tests/diagnostics.rs`,
  `deacon_basics/code_skill.rs`, bundled/override/curator-guard skills tests.
  `cargo fmt --check` clean on all six crates; clippy clean for the new code
  (pre-existing warnings elsewhere left alone); `regent-gateway` compiles;
  CLI `tsc --noEmit` clean. Wave 1 acceptance not yet dogfooded with a live
  `regent code` run (needs a running deacon + model credit).

## 2026-07-13 — desktop: map geocode fixes — right country, no more chat-triggered pop-ups, street map hand-off keyed on the real location

**Goal:** three user reports — "where's the Tesla factory in China" landed
on the US; a normal chat sentence popped the map unprompted; the street
map still didn't appear after the globe zoom, for a third time.

- **Wrong country**: `WHERE_SUBJECT_RE`'s non-greedy subject capture, when
  the utterance repeats "is" right after "where" (STT's "where IS tesla
  factory is on china"), swallowed that first "is" into the subject
  ("is tesla factory" instead of "tesla factory"). Separately, the
  subject+place combo was joined with a bare space ("tesla factory
  china"), which Nominatim reads as three loose keywords — letting the
  Tesla the COMPANY (US-headquartered) outrank the Shanghai gigafactory.
  Fixed both: strip a leading is/are/was/were the same way a leading
  article is already stripped, and join subject+place with a comma
  ("tesla factory, china"), which Nominatim reads as containment.
- **Chat popping the map unprompted**: the location cues (`where's`,
  `capital of`, `flights? to`, …) are necessarily loose — they can fire on
  ordinary sentences ("the flight to Denver was late", "where's the bug"),
  and Nominatim's database is large enough that almost any word matches
  SOME obscure hamlet or stream on Earth. Added an `importance` floor
  (Nominatim's own 0–1 significance score) of 0.2 — small-town-and-up
  passes, trivial word-matches don't. `geocodePlace` now asks for 3
  candidates and picks the first past the floor.
- **Street map still not appearing**: found the REAL mechanism this time.
  The "already flown" gate keyed on the raw `places` candidate-string
  list, but that list can legitimately differ between the two resolves of
  the same utterance (setHeard's early resolve vs. the turn-end resolve) —
  a transient Nominatim hiccup on one of two near-simultaneous lookups
  isn't cached, so it silently drops or re-adds a query variant. A
  different-shaped-but-same-place list read as "new place", resetting
  `detail` and re-flying right as the street map was about to show — which
  is exactly "the globe zooms in but nothing else ever appears". The gate
  now keys on where `hits[0]` actually landed (rounded lat/lon), decided
  AFTER resolving, not on the pre-resolve candidate list. `MapBackdrop.tsx`.
- `geocode.test.ts` updated + a new test for the doubled-"is" STT case;
  Desktop `tsc --noEmit` clean; `bun test features/butler/` — 28 pass.

## 2026-07-13 — desktop: camera capture construction can no longer strand a Butler call on "Listening"

**Goal:** the user's report — Butler Mode gets stuck on "Listening" and
never responds to speech.

- `startCameraFrames` runs BEFORE `useButlerCall` flips the phase to
  'listening' (mic setup, then camera frames, then the audio graph, then
  listening). The just-added `new ImageCapture(track)` there was
  unguarded — if it throws (unsupported API surface, or the video track
  not yet in a grabbable state on some camera/driver), the whole async
  setup aborts and the mic/VAD loop never gets wired up at all, silently.
  Wrapped in try/catch: a construction failure now just means no camera
  frames this call (matches the existing no-video-track no-op) instead of
  losing the call.
- Not fully confirmed as THE root cause — the running voice server went
  down mid-investigation before a live repro completed (`/health` showed
  `warm:true, asr:true, tts:true` moments earlier, then the port stopped
  answering). If "stuck on Listening" recurs after this, open DevTools in
  the Butler window (F12) and check the console for an error the moment it
  happens — that pinpoints it definitively.
- Desktop `tsc --noEmit` clean.

## 2026-07-13 — desktop: camera capture no longer stalls the call's audio thread; map bbox hardened against bad geocode data

**Goal:** the user's report — ASR/listening felt massively slower after
today's earlier improvements — plus a second look at the map fly-in
("still doesn't show").

- Root cause of the ASR slowdown: `startCameraFrames` (added earlier today
  for the Butler camera fix) drew the LIVE `<video>` element to a canvas
  every 2.5s via `drawImage()` — a synchronous GPU→CPU readback that stalls
  the main thread for tens of ms. The call's VAD loop
  (`ScriptProcessorNode.onaudioprocess`, deprecated but still main-thread)
  runs on that SAME thread, so each camera tick could delay audio frames —
  felt as random sluggishness right after the camera feature shipped.
  Switched to `ImageCapture.grabFrame()`, the browser API built for this —
  it decodes off that hot path — and dropped the now-unneeded hidden
  `<video>` element entirely. Also guards against overlapping grabs if a
  tick is still encoding when the next fires. `cameraFrames.ts`.
- Map bbox hardening: `validBbox()` (new, `geocode.ts`) rejects a
  degenerate Nominatim box (NaN, or south≥north/west≥east) that would
  otherwise hand MapLibre invalid bounds and render nothing — both
  `MapBackdrop`'s altitude calc and `StreetMap`'s fit now fall back to the
  old point+zoom instead of silently failing. Re-verified the hand-off-ref
  fix from the prior patch is still correct on a fresh read; if the map
  still doesn't appear after this, it needs a console/repro from the user
  to isolate further (tile CSP, a specific query's geocode result, etc).
- Desktop `tsc --noEmit` clean; `bun test` on geocode/presentation green.

## 2026-07-13 — desktop: street map actually appears after the globe fly; engine warm-up shows a loader, not a red error

**Goal:** two user reports — after the globe zooms in, the street map never
appears ("only the globe, zoomed in"), and "ASR: loading local engines…"
showed as a red error while the voice server warmed up.

- Street-map hand-off race: the globe→street-map hand-off timer was owned
  by the places-effect's cleanup. The turn-end re-raise of the SAME places
  re-ran the effect — cleanup cleared the timer, the re-run early-returned
  on the flown-key match and never rescheduled — so `detail` never set and
  the StreetMap never mounted. The timer now lives in a ref cleared only by
  a DIFFERENT place or unmount (`MapBackdrop.tsx`).
- Warm-up UX: the voice server reports engine load/download progress
  through a turn's `error` line; the client painted it red. New
  `isWarmingError()` (phase.ts) classifies loading/downloading/warming
  lines; ButlerView shows a Loader + "Waking the voice engines…" instead,
  in both the connecting and in-call spots. Real errors stay red.
- Desktop `tsc --noEmit` clean.

## 2026-07-13 — desktop: Butler map fits the place asked for; diagram side-image actually finds images

**Goal:** two user reports — the map "doesn't zoom enough to a specific
place", and the floating (supplementary image) window beside diagrams
stopped appearing.

- Geocode now carries Nominatim's `boundingbox` on each hit. The globe's
  landing altitude scales with the place's size (country ≈ high vantage,
  landmark ≈ close 0.18 swoop — was one fixed 0.5 for everything), and the
  street map opens FITTED to the bbox then does a cinematic settle-in
  (padding 96 → 48, POIs sink to zoom 17; was a fixed zoom-15 block at the
  centroid of whatever was asked). Reduced motion starts at the final
  frame. `geocode.ts`, `MapBackdrop.tsx`, `StreetMap.tsx`.
- The diagram's side image looked up Wikipedia by the DIAGRAM TITLE as an
  exact page name — wordy titles ("How Fuel Injection Works") 404'd, so no
  window opened. `topicImage.ts` now falls back to Wikipedia opensearch for
  the nearest article, then fetches that summary. Still best-effort/silent.
- Desktop `tsc --noEmit` clean.

## 2026-07-13 — agent: Butler obeys explicit "search for…" again (visual-first prompt override)

**Goal:** the user's bug — on a Butler call, asking Regent to search for
something never used web_search/browser/computer_use; it answered from
memory instead.

- Cause: `VISUAL_EXPLAINER`'s MAP/PICTURE-BEFORE-TOOLS rules (added to stop
  tools hijacking the globe/diagram) ended with an unconditional "never
  open the web as the first move" — the model read it as a tool ban even
  when searching WAS the task. The tools themselves were fine
  (`REGENT_COMPUTER_USE=1` defaults on for the Butler deacon).
- Added an EXPLICIT-ASK-OVERRIDES clause: visual-first governs only how
  Regent chooses to answer from its own knowledge; a direct "search/look
  up/google/open/click/find online" instruction runs the matching tool
  immediately (pure where-is-a-place asks still belong to the live map).
- `prompts.rs` only; agent prompt tests 6 ✓; release deacon rebuilt; voice
  server stopped so the next Butler call speaks with the new prompt.

## 2026-07-13 — voice: Kokoro voice applies LIVE + a speed slider (desktop, deacon, voice server, CLI)

**Goal:** the user's bug — picking a voice in Settings didn't take effect
until a voice-server restart — plus a requested speech-speed slider.

- `regent-voice-server` now re-reads `REGENT_KOKORO_SPEAKER` and the new
  `REGENT_KOKORO_SPEED` from `$REGENT_HOME/.env` on EVERY synthesis
  (sherpa's `create()` takes speaker + speed per call), so a settings
  change speaks on the very next reply — no restart. File wins over the
  spawn-time process env; speed clamps to 0.5–2.0 (`infra/sherpa.rs`).
- `voice.set` gains `kokoro_speed` (validated 0.5–2.0) → `.env`;
  `voice.status` reports `kokoro_speed` (default "1"). The reply note now
  says "picks this up on its next reply" when only kokoro keys changed.
- Desktop Settings → Voice: new "Voice speed (local call)" slider
  (0.5×–2×, commits on release); voice/speed hints now say "next reply".
- CLI: `regent voice status` shows the local call voice by name + speed.
- Verified: deacon lib tests 92 ✓, voice-server `--all-features` check ✓,
  Desktop + CLI `tsc --noEmit` ✓; release deacon + voice server rebuilt.

## 2026-07-13 — desktop: Butler globe actually flies to the asked-for place

**Goal:** the user's bug — asking "show me where Manila is" in Butler Mode
raised the globe but it stayed on the default world view instead of flying
to the place.

- `MapBackdrop` marked a place set as "already flown" (`flownKeyRef`)
  BEFORE doing any work. Under React StrictMode the first effect pass is
  cancelled (its globe destroyed) but the ref survives, so the second pass
  saw the key latched and returned without ever flying. Same latch also
  permanently blocked a retry after a transient geocode miss.
- The key is now marked only at the moment the fly starts — cancelled or
  empty-hit runs leave it unlatched so the next raise flies. One-line move
  in `features/butler/presentation/MapBackdrop.tsx`; `tsc --noEmit` clean.

## 2026-07-13 — deacon/tools: gateway screenshots land in the real ~/.regent/artifacts, never a repo-local `.regent`

**Goal:** the user's bug — asking Regent over a gateway platform for a
screenshot created a `.regent/` folder inside the repo instead of using
`$REGENT_HOME/artifacts`.

- Two causes: (1) `artifacts_line()` (deacon) and the gateway bin only
  emitted the artifacts directive when `REGENT_HOME` was set — unset env ⇒
  no directive ⇒ the agent invented a cwd-relative `.regent/`; (2) external
  (gateway/webhook) sessions are jailed to the deacon's cwd, so the real
  `~/.regent/artifacts` was unwritable even when named.
- The directive now always resolves the ABSOLUTE home (env else
  `~/.regent`), covers screenshots/files-to-send explicitly, and says never
  to create these elsewhere.
- `ToolContext` sandbox is now multi-root: `allow_subtree()` widens a jail
  by exactly one subtree. External sessions get `$REGENT_HOME/artifacts`
  (created on demand) — `.env`/state.db at the home ROOT stay sealed
  (tested: `allow_subtree_widens_the_jail_to_exactly_that_subtree`).

## 2026-07-13 — deacon: model.list stops offering Claude models nobody configured

**Goal:** the user's bug — the composer model menu listed 4 Claude models
as picks although no Anthropic provider exists in config.yaml; picking one
failed at call time.

- The static Claude catalog is now offered only when config has an
  anthropic-kind provider, or on legacy no-config boots (whose default
  provider IS Anthropic via REGENT_API_KEY). Configured providers' models
  (`<provider>/<model>` rows) are unaffected — those were always live.
- Tests updated + `dispatcher_model_list_offers_claude_menu_with_anthropic_provider`.

## 2026-07-13 — deacon/desktop: pick Regent's local call voice (Kokoro speaker)

**Goal:** the user's ask — a settings control for the speaking voice,
listing all available voices. The local call path (Kokoro) had NO knob
anywhere; only the `REGENT_KOKORO_SPEAKER` env var, undocumented in UI.

- `voice.set` gains `kokoro_speaker` (voices-file index, validated int) →
  `REGENT_KOKORO_SPEAKER` in `$REGENT_HOME/.env` — the exact
  `whisper_size` pattern; both voice-server spawners (desktop `voice.rs`,
  CLI `voiceServe.ts`) already merge `.env`, so no spawner changes.
  `voice.status` reports the effective value (default "0").
- Settings → Voice gains "Voice (local call)": the 11 kokoro-en-v0_19
  speakers by name (af/af_bella/…/bm_lewis), applied on next voice-server
  restart (the existing `note` says so).

## 2026-07-13 — agent: background reviews batch instead of flooding (800 sessions/2wk fix)

**Goal:** the review-session flood from the 2026-07-13 handoff — 800
`source='review'` sessions / 30.4M input tokens in 14 days, more than all
real chats combined.

- Root cause: `run_turn` forked a review after EVERY turn, and each review
  replayed the WHOLE transcript from message 0 — O(n²) token burn over a
  conversation's life.
- `ReviewSetup` gains `min_new_messages` (deacon/repl/gateway set 8): a
  review now spawns only once that many unreviewed messages accumulate,
  and its snapshot contains ONLY the unreviewed slice (`Agent.reviewed_len`
  mark; resume starts the mark at the restored length so old history is
  never re-reviewed). Expected: ~4× fewer review sessions and per-message
  cost that no longer grows with conversation length.
- Known ceiling (deliberate): a sub-threshold tail at session end is never
  reviewed; add a shutdown flush only if that loss matters.
- Files: `regent-agent` `application/review.rs`, `application/agent/mod.rs`,
  `bin/repl.rs`; `regent-deacon` `session_manager/build.rs`;
  `regent-gateway` `bin/gateway.rs`; test `tests/learning_loop.rs` (new
  `reviews_batch_and_replay_only_unreviewed_messages`).

## 2026-07-13 — desktop: Butler shares the camera with the agent

**Goal:** the user's bug — "Butler mode can't access the camera": asking
"what am I holding?" in Butler found no live frame (the `camera_capture`
tool's ffmpeg fallback then fails without ffmpeg / with the camera busy).

- The backend was already complete (voice server `/call/frame` →
  `$REGENT_HOME/voice/camera-frame.jpg` → `camera_capture`); Butler simply
  never posted frames — its `getUserMedia` was audio-only, unlike the web
  call page.
- Butler now requests mic+camera together and falls back to mic-only if the
  camera is denied/absent (the call never dies over the camera). New
  `features/butler/data/cameraFrames.ts` (port of
  `regent-web/hooks/localCall.ts` `startCameraFrames`) posts a small JPEG
  every 2.5s while the call runs; wired in `useButlerCall.ts`.
- Settings → Voice gains a **Camera** picker (mirror of the mic picker):
  choose which camera Butler shares, persisted to localStorage
  (`shared/infrastructure/camera.ts`, `CameraPicker.tsx`, `VoiceSection.tsx`);
  Butler pins the pick via `cameraConstraint()`. An unplugged saved camera
  just falls back to mic-only — same catch as denial.

## 2026-07-11 — deacon: GPT-5.6 family in the provider catalogs

- OpenAI's GPT-5.6 family (GA 2026-07-09) joins the curated defaults:
  `gpt-5.6-sol` (flagship; the bare `gpt-5.6` alias routes to it),
  `gpt-5.6-terra` (balanced), `gpt-5.6-luna` (cost-optimized) — native
  `openai` kind and the matching `openai/…` OpenRouter slugs.

## 2026-07-11 — deacon: SPL P5 — the Distiller, human-gated persona consolidation

**Goal:** phase P5 of the token-efficiency proposal (ADR-035): budgets
fail-closed at the write; the Distiller keeps writers from ever hitting
that wall — without ever letting a background model call rewrite the
agent's identity unreviewed.

- `application/distiller.rs` — a 6-hourly watcher checks every budgeted
  persona row (constitution/soul/about + facets); past 80% fill it runs ONE
  consolidation model call (merge duplicates, compress, lose nothing
  semantic) and stages the result as a pending write (`persona_rewrite`,
  stable id `distill:<key>` = at most one live proposal per store, 7-day
  TTL then auto-rejected by the existing expiry loop).
- **Always human-gated, for every store including soul and constitution**:
  the proposal sits in the same `memory.pending` queue the approval UI
  reads; nothing lands without `memory.approve`.
- Approval applies through the BUDGETED `set_persona` path, after backing
  the old content up to a non-rendering `backup.<key>` persona row (DB —
  personas never live in plaintext files; unbudgeted because pre-rewrite
  content is exactly what can exceed the budget). Reject/expiry leave the
  store byte-identical.

## 2026-07-11 — deacon/desktop: code runs no longer freeze the app; Stop/approvals bind to the run session

**Goal:** the user's bug — "Stop generating doesn't work, in code and even
on the chat page" once a code run had started.

- `code.plan`/`code.start` (and `mom.run`, `providers.test`) were awaited
  INLINE in the serial stdio dispatcher loop, so a minutes-long run queued
  every other request behind it — `turn.interrupt`, chat turns, settings:
  the whole app froze until it finished. All four now run detached; the
  response still carries the original request id.
- `code.start` executes in a NEW session the client only learned about when
  the run ended — Stop, approval responses, and event streaming all
  targeted the read-only plan session. The deacon now announces
  `code.started {session_id}` before the execute turn; the desktop rebinds
  its stop/approval/event handlers to it.
- Also: applying a primary on the Model page now re-points the ACTIVE model
  (chat previously kept routing through the old model and silently demoted
  the new primary to a fallback), `set_model` emits `model.changed` so the
  composer pill and status bar update live in both directions, and boot
  prefers `agents_defaults.primary` over the legacy `model.default` so the
  applied pick survives restarts.

## 2026-07-11 — deacon/skills/tools: SPL P4 — adaptive tool tiering, skills MRU cap, Tier-1 ceiling, context.budget

**Goal:** phase P4 of the token-efficiency proposal (ADR-035): make catalog
and session-tier growth pay-when-used instead of a per-turn tax.

- **Adaptive tool tiering** (§3.5): at session build, tools with no recorded
  use in the last 30 days are auto-deferred — the messages ledger IS the
  counter (`Store::tool_use_counts`), no new write path. `tools.pinned`
  (core file ops, terminal, web_search, memory_search) never defers;
  `tools.auto_tier: false` turns it off; a store read error fails open to
  the full catalog. Deferred tools stay directly callable and loadable via
  `load_tools` (whose per-tool hook shrank 80→60 chars — with most tools
  deferred it dominates the loader's schema). Acceptance: the default
  model-facing catalog now fits ≤1.5k tokens (CI-gated); the ≥90%
  unprompted load-and-use eval runs post-ship, as with P2's cache-hit rate.
- **Skills index MRU cap** (§3.4): past 24 skills the index renders only
  the most-recently-used lines (usage sidecar ranks; kept set re-sorted by
  name for byte-stable rebuilds) plus "…and K more — skills_list shows all."
- **Tier-1 ceiling** (§3.4, the ECC read-side cap): the SESSION tier injects
  at most 36k chars even when every store is at its own budget; trimming
  walks from the end (memory before skills before persona — both trimmed
  blocks stay retrievable via memory_search/skills_list) with a marker.
- **`context.budget` op** (§3.4): per-Ledger-segment chars + est. tokens,
  tier totals, and the serialized tool-definitions size for an open session
  — prompt-size audits become a one-call measurement.

## 2026-07-11 — deacon/desktop: a custom model applied on the Model page now joins its provider's catalog

**Goal:** the user typed a custom model (GLM 5.2) via the Model page's
"Custom…" entry and applied it — it never appeared in the "choose a model"
dropdown or `regent model list`, because Apply wrote only
`agents_defaults.primary` and every catalog reads `providers.<name>.models`.

- `config.set` on an `agents_defaults.*` path now adopts any primary/fallback
  model that no catalog offers (neither the provider's configured `models:`
  nor its kind's curated defaults) into `providers.<name>.models`, through
  the same validated write gate. Curated ids are still never written back;
  unknown providers are skipped; adoption failure keeps the original write.
- `ProviderSpec::curated_defaults()`/`offers()` extracted (the ollama.com
  special case now lives once, shared with `providers.models`).
- Desktop: `useMainModels` refetches config + catalogs after a successful
  write, so the adopted model shows in the dropdown right away.

## 2026-07-11 — providers/deacon: SPL P2 — Anthropic cache_control adapter, cadence-gated

**Goal:** phase P2 of the token-efficiency proposal (ADR-035): explicit
prompt-cache breakpoints where the cadence study says they pay, cache usage
surfaced end to end, and full-price turns attributed to their cause.

- `regent-providers` — `ChatRequest.cache: Option<CachePolicy>` (fail-open:
  `None` = today's request). The Anthropic adapter places up to 3 breakpoints
  when a policy is on: last tool def (caches the tool block), the system
  block, and the last history message before the current user turn. 1h TTL
  emits `{"ttl":"1h"}`. No policy → no breakpoints anywhere (review/delegate
  stop paying the 1.25× write they could never read back).
- `TokenUsage` gains additive `cache_read_tokens`/`cache_write_tokens`;
  mapped from Anthropic (`cache_read_input_tokens`/`cache_creation_…`, both
  sync and streaming) and OpenAI-compatible implicit caching
  (`prompt_tokens_details.cached_tokens`).
- `regent-deacon` — `domain/cache_policy.rs` encodes the cadence-study
  verdicts per session source: `deacon`/`daemon` → 5m, `telegram` → 1h,
  `review`/`delegate`/unknown → none. Resolved once at session build into
  `AgentConfig.cache_policy`.
- `turn.complete` gains additive `cache_read_tokens`/`cache_write_tokens`
  and `cache_reset` (`routing` > `compaction` > `failover` > `pruning`,
  highest-priority cause wins; omitted on a clean turn). A routing-epoch
  provider swap stamps the next turn `routing`; a mid-turn fallback stamps
  `failover`; compaction and P3 pruning stamp themselves.
- CI: breakpoint placement on/off, TTL field, first-turn shape, usage
  mapping, and a 10-turn warm-cache session asserting ≥70% cache_read
  passthrough on turns ≥2.

## 2026-07-11 — store/deacon: boot sweep deletes abandoned empty sessions

**Goal:** bug #3 — "Don't save Empty new sessions." The desktop already
creates sessions lazily; the rail clutter was 200+ pre-existing abandoned
rows (no messages, no turns) that nothing ever cleaned up.

- `Store::delete_empty_sessions(min_age_secs)` — deletes sessions with no
  messages, no turns, and no child sessions (a delegation parent must
  survive for its child's FK), older than the grace period.
- Deacon boot runs the sweep with a 1h grace so a session another live
  process just created is never swept out from under it.

## 2026-07-10 — deacon: SPL P1 — the Stable-Prefix Ledger, tier-hash telemetry, cadence study

**Goal:** phase P1 of the token-efficiency proposal (ADR-035): make the
prompt's byte-stability measured and enforced instead of accidental, and
answer whether explicit provider caching pays before P2 builds it.

- `domain/ledger.rs` — the Ledger: the one code path that concatenates the
  system prompt, each segment tier-classified (Tier 0 PROCESS / Tier 1
  SESSION). Render is byte-identical to the old `format!` (a test proves it).
  Build-time baseline = rendered prompt + sealed tool-defs serialization
  (sealed AFTER disable/defer/plan-restrict, so it matches the wire).
- `session_manager/telemetry.rs` — per-turn fail-open check of what the agent
  actually sends (frozen prompt + re-serialized defs; never live store reads,
  so mid-session persona edits don't false-alarm). A mismatch logs a
  `cache_bust` warning naming tier + segment; `turn.complete` gains additive
  `tier0_hash`/`tier1_hash` fields. Resume rebases onto the stored prompt
  (stored-prompt-wins) so legacy sessions never false-bust.
- CI gates (`tests/deacon_basics/ledger.rs`, 7 tests): 80k-char fixed-prefix
  ceiling; Tier 0/1 hash stability across a 50-turn synthetic session + 50
  defs re-serializations; an injected timestamp, a mutated persona span,
  reordered defs serialization, and a trailing injection each trip the check
  with correct attribution.
- **Cadence study** (`docs/audits/2026-07-10-cadence-study.md`, from 1,047
  sessions / 1,523 turns): explicit caching pays on `deacon`/`daemon` (5m TTL,
  expected reads ~0.96) and `telegram` (1h TTL, 1.00); `review` is a hard
  no-breakpoints surface (660/660 sessions single-turn). P2 codes against
  these per-surface verdicts.
- Also: the two `dispatcher_backfill_titles_*` tests were stale since
  528629b made the sweep detached (`{started}` reply + `session.titled`
  events); they now assert the report on `SessionManager::backfill_titles`
  directly and the RPC's ack shape.

## 2026-07-10 — deacon: saving a provider key now surfaces the provider in Settings → Model

**Goal:** the user added an NVIDIA key on the API Keys page and the provider
never appeared on the Model page — not a refresh bug: the Model picker lists
only `config.providers`, and saving a key never created an entry there.

- `env.set` — when the saved var is the conventional key of a known
  `ProviderKind` (e.g. `NVIDIA_API_KEY` → `nvidia`) and config has no provider
  of that kind, nor any entry reading that var, nor an entry under that name,
  a minimal `providers.<kind>` entry (`kind` + `api_key_env`) is auto-added
  THROUGH the validated `config.set` write gate (whole-file revalidation; a
  taken name is never clobbered). Best-effort: the key save already succeeded,
  a failed auto-add only warns. The reply note says the provider was added.
  Curated default models then flow from `providers.models` — the Model page
  offers the provider on its next open. Numbered slots (`_2`+) count as their
  base; `REGENT_API_KEY`/non-provider keys (Tavily, Slack…) add nothing.
- `config_ops::set_config_path` → `pub(super)` so env_ops reuses the one
  validated config-write path instead of growing a second one.
- Tests: the generated entry survives the real write gate end-to-end;
  dedup/never-clobber matrix (same kind under another name, var claimed by
  another entry, taken name, generic/lookalike keys).

## 2026-07-10 — fix: constitution enable-path test broken by the persona budgets (P0)

**Goal:** `constitution::tests::enable_upgrades_a_full_document_row_but_not_a_user_edit`
failed since the persona budgets shipped: it recreates a pre-vectorization
legacy row (the FULL ~13.8k-char document) through `set_persona`, which the
new 12k constitution budget now rejects. Legacy state predates the budget —
recreating it must not go through a gate that postdates it.

- `regent-store` — `set_persona_unbudgeted`: the raw upsert split out of
  `set_persona` (which keeps the budget check for every tool/RPC/CLI path);
  re-exported `persona_budget` from the crate root.
- The test seeds the legacy row via the unbudgeted path; assertions unchanged.
- New production-invariant guard in `enable_seeds_core_row…`: the CORE the
  enable flow writes must fit `persona_budget("constitution")` — if the
  shipped core ever outgrows the budget, enabling breaks at runtime, and CI
  now says so instead of production.

## 2026-07-10 — proposal v2: Stable-Prefix Ledger revised after adversarial review

**Goal:** v1 was reviewed for holes the same day; eight were found and the
plan revised in place (§9 of the doc lists all eight and where each is fixed).

- Honest expected-outcomes table up front: −85 to −93% billed input on
  caching providers in the best case, only the raw −50% on non-caching
  providers, 0% accuracy change for P0–P2 by construction; full-price turns
  (compaction, failover, routing) are counted, not ignored.
- Turn-cadence study is now a P1 prerequisite — a cache *write* costs 1.25×,
  so sparse-turn sessions can make explicit caching cost MORE than nothing;
  the Anthropic adapter is cadence-gated (no breakpoints when expected
  reads < 1).
- Live persona edits reconciled with the frozen SESSION tier: mid-session
  changes ride as a Tier-3 delta and fold in at the next session build —
  immediate effect, zero cache busts.
- New §3.8 + P3: **tool-result pruning** — stub out stale tool outputs from
  history (re-fetchable by design), the biggest history-side lever and v1's
  largest omission.
- Distiller is now human-gated for EVERY store including soul/constitution
  (was an ungated identity-drift channel); tool-deferral acceptance became a
  failure-mode eval (≥90% unprompted load-and-use); P2 acceptance raised
  from `cache_read > 0` to ≥70% cache-read on turns ≥2.
- ECC downgraded from "validation" to mechanism prior art — a source-level
  scan found it publishes no benchmarks.

## 2026-07-10 — proposal: the Stable-Prefix Ledger (token-efficiency architecture)

**Goal:** a researched, long-term plan for token efficiency and reliability,
building on the same-day audit. Written to
`docs/proposal/token-efficiency-architecture-v1.md`.

- Core invention: treat the prompt as a **ledger** — an ordered, byte-stable
  contract in four stability tiers (process / session / turn / volatile) with
  per-tier hash telemetry that catches cache-busting regressions on the first
  affected turn, plus a CI prefix-size ceiling.
- Per-provider cache adapters in regent-providers: explicit `cache_control`
  breakpoints for Anthropic (reads ~0.1×), byte-stability alone for
  OpenAI/DeepSeek/Gemini implicit caching, detection mode elsewhere;
  fail-open by design. Cache usage passthrough → desktop cached/fresh meter.
- Governance: read-side injection ceilings and confidence-weighted injection
  (ECC-inspired), usage-earned tool residency over ADR-031's deferral seam,
  skills-index MRU cap, `context.budget` op, and a proactive Distiller that
  consolidates budgeted stores at 80% fill through the memory gate.
- Grounded in Anthropic's context-engineering research (compaction,
  note-taking, JIT retrieval, sub-agent isolation — all already present in
  Regent in embryo) and the measured provider-caching market. Roadmap P0–P4
  with acceptance criteria; expected steady state ~2–4k billed tokens/turn on
  caching providers with zero prompt-content changes.

## 2026-07-10 — deacon: token audit — persona budgets end the 30k-input turns

**Goal:** every chat turn was burning ≥30k input tokens; find the cause and
fix it without touching the system prompt's design.

- Measured breakdown (live probes against the real store): `soul` persona row
  47,647 chars (~11.9k tokens), `about` 15,291 (~3.8k), constitution (opt-in)
  9,056 (~2.3k), static SYSTEM_PROMPT+CAPABILITIES ~4.3k tok, 30 tool schemas
  ~3.3k tok, graph memory block ~0.9k tok (already budgeted: 2,200+1,375
  chars). Persona alone was over half the spend.
- Root cause: graph memory had hard char budgets from day one, but persona
  rows had NONE — `update_persona`'s `append` action let the agent accrete
  episodic call-notes into `soul`/`about` forever (98 bullets, many repeated
  verbatim 2-3×), and the whole block rides every turn's system prompt.
- `regent-store` — `persona_budget(key)`: soul 8,000 chars, about 6,000,
  about facets 2,000, constitution 12,000 (deliberate opt-in layer). Enforced in
  `Store::set_persona` (covers the tool, RPC, and CLI); over-budget writes
  fail with guidance to consolidate — the same pattern as graph entries.
  New `StoreError::PersonaBudget` + tests.
- One-time consolidation of this machine's oversized rows: originals backed
  up to `~/.regent/persona-backup-2026-07-10/`, then `soul` and `about`
  rewritten distilled (every distinct durable rule kept, duplicates merged,
  stale facts dropped) — ~5.9k + ~3.5k chars. Expected input-token drop:
  ~12k/turn (30k → ~18k).
- Startup audit (also asked): deacon cold boot 34ms, session.list(1000) 29ms,
  session.create 6ms, memory.list 2ms — the backend was never the
  bottleneck. The afternoon's slow loads were the serialized dispatcher
  wedged behind the blocking title sweep (fixed earlier today); remaining
  startup cost is WebView2 window creation + the 300ms splash fade.

## 2026-07-10 — desktop: Butler audio off the phone-call path

**Goal:** Butler's TTS sounded muffled/"noise cancelled" and music playing in
other apps got attenuated whenever Butler Mode was open — even with the
machine's `UserDuckingPreference = 3` fix (2026-07-09) still in place.

- Root cause: one `AudioContext` hosted BOTH the echo-cancelled mic capture
  and Regent's reply playback. Windows opens that context as a
  communications session, and audio drivers (Intel Smart Sound here) apply
  their voice-call DSP to the render path — narrow-band TTS and system-wide
  music muffling that the OS-level ducking preference doesn't control.
- `useButlerCall.ts` + `callLoop.ts` — replies now render through a SEPARATE
  capture-free `AudioContext` (plain media path, full quality). The playback
  context carries its own analyser; `analyserRef` swaps per phase so the
  voice dots follow your voice while listening and Regent's while speaking.
  Chromium's AEC references all process output, so barge-in keeps working.
- `shared/infrastructure/mic.ts` — capture keeps `echoCancellation` (barge-in
  depends on it) but drops `noiseSuppression`/`autoGainControl`: the voice
  server's own VAD/robustness layer already handles noise, and the WebRTC
  processing made captured speech sound processed.
- Session names ("still deacon.[id]"): no new code — the convo predated the
  detached-backfill deacon; the rebuilt binary titles first turns live and
  sweeps old sessions at boot. Needs the app restart.

Verified: `bun run build` (tsc + vite) green.

## 2026-07-10 — deacon+desktop: NVIDIA NIM provider, voice model dropdowns, fallback dedupe

**Goal:** follow-ups from live testing: the voice model pickers still showed a
text field for the `local` provider, NVIDIA (build.nvidia.com) wasn't a
provider option, and "+ Add fallback" generated repetitive chains.

- `regent-deacon` — new `ProviderKind::Nvidia` (NVIDIA NIM,
  `https://integrate.api.nvidia.com` OpenAI-compatible, `NVIDIA_API_KEY`):
  one variant + one line per match (provider_kind.rs), a curated NIM catalog
  (provider_catalog.rs, org-prefixed ids), and an API Keys row
  (env_ops.rs `LLM_KEYS`). Configure a provider with `kind: nvidia` and the
  models page offers the catalog.
- `features/settings/presentation/VoiceSection.tsx` — the ASR/TTS model
  picker is now ALWAYS a dropdown (configured value + curated options +
  Custom… free-text escape); `local` lists the SpeechConfig default weights
  (qwen3-asr/tts-1.7b), so the default setup no longer lands on a bare text
  field.
- `MainModelsSection.tsx` + `useMainModels.ts` — "+ Add fallback" walked key
  SLOTS before models, producing glm·Key1 / glm·Key2 / next-glm·Key1 / …
  chains; it now picks distinct (provider, model) pairs first and only rides
  a second key once every catalog model is in the chain. Fallbacks equal to
  the primary or exact earlier repeats are also dropped at load, so a config
  written before dedupe shipped displays (and re-persists) clean.

Verified: `cargo test -p regent-deacon --lib` 81/81; `bun run build` (tsc +
vite) green; deacon rebuilt 17:19 via the rename-aside pattern — restart the
app to pick it up.

## 2026-07-10 — desktop: bug batch — sessions store, catalog picker, scroll pin

**Goal:** fix seven reported desktop paper-cuts: the scroll-to-bottom arrow,
the model catalog not pickable, static "deacon · id" session names, slow
loading, stale sessions after Butler, dead session-menu actions, and the
Ollama local/cloud split.

- `features/shell/viewmodels/useSessions.ts` — rewritten onto ONE module-level
  store (`shared/state/store` seam): the rail, titlebar menu, messaging, and
  Archived settings previously each fetched 1000 rows and held diverging
  copies, so a rename/pin/delete from the title menu "did nothing" anywhere
  else and boot paid 4× the fetch. Mutations now reflect everywhere instantly;
  exported `refreshSessions()`; plus a one-shot `session.backfill_titles`
  sweep after first load so pre-titling sessions stop showing "deacon · 3f9c2a"
  (new sessions were already titled live via `session.titled`).
- `app/presentation/AppShell.tsx` — Butler close now calls `refreshSessions()`:
  its voice calls land sessions through the voice server's own deacon, so no
  notification ever reaches the webview.
- `features/chat/presentation/ChatView.tsx` + `shared/ui/ScrollToBottomButton.tsx`
  — the arrow was an abspos child *inside* the scroll container, so it scrolled
  away with content; moved out to the pinned wrapper (offset above the
  composer via new `className` prop).
- `features/settings/viewmodels/useMainModels.ts` — the picker dropped the
  deacon's `providers.models` catalog whenever the provider had configured
  `models:`; now the merged catalog (config-first + curated kind defaults,
  ollama.com providers get the hosted list) always feeds the dropdowns. This
  is also the Ollama split: a provider entry with `base_url: https://ollama.com`
  gets the cloud catalog, a local one stays free-text.
- `features/settings/presentation/MainModelPicker.tsx` — "Custom…" option in
  the model select for manually typing any model id even when a catalog exists.
- `shared/infrastructure/clipboard.ts` (new) — `copyText` with
  hidden-textarea fallback: `http://tauri.localhost` is not a secure context on
  Windows, so `navigator.clipboard` can be undefined and Copy ID / copy-code /
  copy-path silently threw. Export now attaches its anchor to the DOM before
  clicking.
- `features/shell/presentation/StatusBar.tsx` + `viewmodels/useStatus.ts` —
  removed the ticking session timer (user call) and with it a 1s re-render of
  the status bar.
- **Hotfix (same batch):** the first cut of the title backfill AWAITED
  `session.backfill_titles` inside the deacon's serial stdin dispatch loop —
  up to 30 sequential model calls queued every other request behind them and
  froze all settings pages on loaders. The op now replies `{started: true}`
  immediately and sweeps on a detached task
  (`dispatcher/session_admin_ops.rs`), announcing each landed title with the
  same `session.titled` notification first-turn titling uses
  (`session_manager/backfill.rs`) — the desktop's existing subscription
  patches rows live, no refetch.
- `features/settings/presentation/VoiceSection.tsx` — ASR/TTS model selection
  is now a dropdown fed by a curated per-provider map (groq/openai/mistral/
  elevenlabs ASR; openai/elevenlabs/minimax/gemini/edge TTS) with a "Custom…"
  free-text escape; providers without verifiable ids stay free text (same bar
  as the chat provider catalog).

Verified: `bun run typecheck` + `bun run build` green in
`src/regent-app/Desktop`; `cargo test -p regent-deacon --lib` 81/81 green;
`regent-deacon.exe` rebuilt (the running copy was renamed aside — restart the
app to pick it up).

## 2026-07-10 — desktop: Next.js → Vite 8 + React Router 7 (ADR-034)

**Goal:** drop the Next.js layer under the desktop app without changing the UI,
the routes, or anything on the Tauri/Rust side.

- The coupling was thin by design: six thin `page.tsx` wrappers, one layout,
  and `next/navigation` hooks in nine files. The cutover is one commit,
  +234/−226 lines, and `tauri.conf.json` is untouched — Vite serves dev on the
  same port 3000 and builds into the same `out/` dir Tauri already consumes.
- New: `vite.config.ts` (react + `@tailwindcss/vite`, `@` → package root),
  `index.html` (carries the theme no-flash script verbatim), `app/main.tsx`
  (StrictMode + BrowserRouter + the six-route table + `*` → home), and
  `shared/infrastructure/router/adapter.ts` — a 25-line Next-compat shim
  (`useRouter`/`usePathname`/`useSearchParams` over react-router-dom), so the
  nine call sites changed only their import specifier.
- Env seam: `NEXT_PUBLIC_SPEECH_URL` → `VITE_SPEECH_URL` (same localhost:8000
  fallback). Deleted: `next.config.mjs`, `postcss.config.mjs` (the Tailwind
  Vite plugin replaces PostCSS), the page wrappers, layout, stale `.next/`
  cache, and dead `@next/next` eslint-disable comments.
- Toolchain now latest across the board: Vite 8.1.4 (rolldown), TypeScript
  7.0.2 (native compiler — typechecks this tree clean), react-router-dom
  7.18.1, Tailwind 4.3.2, React 19.2.7.
- **Perf follow-up (same day):** the first cut statically imported all six
  route views + ButlerView, so first paint pulled a 1.87MB entry chunk and
  felt slow. `React.lazy` per route (the splitting Next did implicitly) plus a
  lazy Butler boundary (maplibre-gl out of boot) brought the entry to 322kB
  (gzip 96kB), 5.8× smaller. BootSplash overlays the Suspense gaps.

**Verified:** `bun run typecheck` green; `bun run build` (tsc + vite) emits a
clean SPA into `out/`; `bun run tauri dev` boots the window, Vite ready in
262ms. Known accepted risk: a hard reload while on a deep route in a *release*
build depends on Tauri's index.html fallback — release builds expose no reload
affordance, and the fix if ever needed is HashRouter behind the shim.

## 2026-07-10 — file-length remediation: top 8 offenders split

- The audit's eight largest files (998–402 lines) are now feature-seamed
  modules, each ≤ ~200 lines, with public APIs unchanged (module re-exports)
  and identical test counts before/after (all suites green):
  - `dispatcher/admin_ops.rs` → ten per-feature `*_ops.rs` (skills, memory,
    model/providers, mom, cron ×2, status, persona, kanban, agents);
    `dispatcher/voice_ops.rs` → voice_ops + voice_set_ops + voice_weights_ops
    + speech_yaml.
  - `key_tool.rs` → `key_tool/{mod,catalog,env_file}` (catalog.rs stays 224:
    one flat const table of managed keys).
  - `voice-server http.rs` → `http/{mod,security,pages,audio,call,tests}`;
    `speech remote.rs` → `remote/{mod,asr,tts,tests}`;
    `wechat.rs` → `wechat/{mod,media,tests}`.
  - Test monoliths became directory test crates: `deacon_basics/` (8 modules,
    32 tests) and `agent_loop/` (4 modules, 9 tests).
  - Details + remaining offenders: `docs/audits/2026-07-10-file-length-audit.md`.

## 2026-07-10 — live switching reaches open sessions; voice fillers instant; bug batch

- **Model/key/config changes now reach OPEN sessions** — sessions used to
  capture their provider at build, so switches applied only to new sessions.
  A routing epoch (bumped by `model.set` + the config/env reload path) makes
  `run_turn` swap in a freshly resolved provider when stale (new additive
  `Agent::set_provider`). Test: `model_switch_applies_to_open_sessions_next_turn`.
- **Compaction trigger displays clean** — `context.trigger_fraction` is f64
  end-to-end (deacon config, agent CompressionConfig, threshold math); the
  f32 0.85 → 0.850000023842-style display noise is gone at the source.
- **Voice fillers are instant** — the slow-first-token filler lines are
  pre-synthesized into a WAV cache after engines load; speaking one no longer
  pays TTS latency at the exact moment the call is bridging dead air.
- **Voice calls ignore other sessions' streams** — `RpcEvent` carries
  session_id (a background job / cron turn in the same deacon is never spoken
  into the call); 600s stall ceiling matches the turn loop; Python fallback
  emits keepalives. Plus `windowsHide` on CLI detached spawns and
  computer-use default-on in the CLI.
- **Model page consolidated** (incl. parallel-session work): ONE main model
  picker writing the canonical `agents_defaults.primary` (dead `model.*`
  write path deleted), shared key picker on main + fallback rows, fallback
  dedup (incl. rapid double-click gap), free-text model input for providers
  with no listed models (draft + commit-on-blur, no per-keystroke writes).
- **session.backfill_titles** — additive op titling untitled sessions with a
  real exchange (limit-bounded; {titled, skipped, remaining} reply); the ~900
  pre-titling sessions can now be named by repeated calls.
- **en.ts split** — 473-line i18n file becomes a 28-line barrel over 11
  domain files, all under 200 lines.
- **Every provider lists models** — new additive `providers.models` op:
  the provider's own `models:` entries lead, then its KIND's curated
  defaults follow (deduped) so one pinned id never hides the catalog.
  Every remote kind carries ≥5 current ids; OpenRouter carries 64
  org-prefixed slugs and an ollama-kind provider pointed at ollama.com
  gets the 15-model HOSTED catalog (local ollama stays machine-known).
  All ids verified against the LIVE catalogs on 2026-07-10
  (openrouter.ai/api/v1/models + org pages, ollama.com/search?c=cloud,
  Anthropic API reference). Never persisted into config.yaml; an older
  deacon without the op degrades silently to config-listed models.
- **Per-ref API keys (multi-key failover)** — `ModelRef` gains an optional
  `key_slot` (omitted when unset; `#N` in logs): the registry resolves that
  exact slot's var (`<BASE>_N`) and memoizes per slot, an unset slot falls
  through the chain as the usual MissingKey, and `config.set` bounds slots
  to the 8-slot max. UI: the key picker on the main row and on EACH
  fallback row now binds that row's slot (no more provider-global
  `env.activate` swap that silently changed the other rows' key), so the
  same provider+model on a different key is a legitimate fallback — dedup
  compares the (provider, model, slot) triple.
- **Higgsfield** joined the managed video-generation keys (it was absent
  from the MANAGED table, not just the stale binary). Kling + Higgsfield
  also row up under Image generation (`extra_key_groups` — one key, one
  env var, listed in every group its products cover).
- **Fallbacks exhaust by stored keys** — a provider+model supports one
  chain link per stored key: model options hide spent combos, the row's
  key options exclude slots other links use on the same combo, and
  "+ Add fallback" disables when every (provider, model, slot) triple is
  taken (keyless providers count one implicit slot).
- **Gateway keys editable in place** — the Gateway section reuses the API
  Keys row (env.set/unset, masked) instead of read-only presence.
- **Number inputs get in-chrome steppers** — native spin buttons (which
  overflowed the rounded field) are replaced by compact token-styled
  chevrons honoring step/min/max.
- **File-length audit** — `docs/audits/2026-07-10-file-length-audit.md`
  inventories the 96 Rust files over the ~200-line house target, worst
  first (deacon_basics.rs 998, dispatcher/admin_ops.rs 965, key_tool.rs
  562); splitting is queued follow-up work, not done in this batch.
- **Found, no code needed**: empty ctx popover + missing gateway/messaging
  key groups were the STALE release deacon binary (rebuilt; restart app).
  "Can't hear other apps on call" was Windows communications ducking —
  `HKCU\...\Audio\UserDuckingPreference = 3` set on this machine.
- **Token efficiency assessed** — memory prompt blocks are budgeted
  (2,200 + 1,375 chars); the ~25k average input is conversation history +
  tool results, which compaction only trims at `trigger_fraction` (0.85 ×
  200k by default; the user's config: 0.5). Lower it in Chat settings for
  leaner requests — no unbounded injection found.
- **Verified** — `cargo test` green on agent/deacon/voice-server (+ workspace
  `cargo check`); `bun run typecheck` + `bun run build` green; release
  deacon + voice-server rebuilt (`*.stale*` renames deletable once the app
  is closed; restart the app to load them).

## 2026-07-09 (later) — model switching works E2E; live config; the app fills out

- **Provider/model switching verified end-to-end** — `model.set` re-routes the
  fallback chain (picked "<provider>/<model>" becomes primary), user-pasted
  base URLs compose without doubling path segments (the OpenRouter HTML-404
  root cause), any 404 maps to one actionable sentence, and a model spec
  resolves to the provider that actually lists it (fixed chat AND butler
  dying after a switch).
- **Config/keys apply live** — a RwLock routing snapshot + ConfigReload hook:
  `config.set`/`env.set`/agent `manage_keys`/`voice.set` all hot-apply to the
  next session, schema gate unchanged. Voice server is a separate process —
  its model changes land on next Butler open.
- **Multi-key per provider** — numbered slots (`KEY_2…_8`), "+" add, rows
  collapse behind a chevron, `env.activate` swaps the active key; the Model
  page's Primary/Secondary/Fallback rows grow a Key picker. 30 new managed
  providers across image / video / sound generation groups.
- **Butler noise/latency** — server-side pre-ASR energy gate + whisper
  hallucination filter + barge-in cancellation of abandoned turns, tunable
  via `REGENT_VAD_*`. True full-duplex designed (streaming endpointer + AEC),
  not built.
- **ctx meter + slash commands** — `turn.complete` carries input/output/max
  tokens; `commands.list` covers the full 30-command CLI surface with an
  `executable` flag (incl. /learn).
- **The app fills out** — real Profiles page (SOUL separated + five editable
  About facets bound to `about.*` persona keys; constitution hidden by
  design), Artifacts viewer (collapsed slug groups), Messaging platform
  groups (all 17 platforms, collapsed), every settings section real
  (Chat/Workspace/Safety/Gateway/MCP/Archived), titlebar session menu
  ([New Conversation / {title}]: Pin, Copy ID, Export, Rename, Archive,
  Delete), Code page echoes the task instantly, mic-button hydration fix.
- **Open items** live in `docs/HANDOFF-2026-07-09.md`.

## 2026-07-09 — backend streaming + resume repair; grouped API keys; rail collapse

- **Real streaming for every OpenAI-compatible provider** — `openai_stream.rs`
  streams the SSE wire (content fragments → delta sink as they arrive; tool-call
  fragments accumulate by index; usage via `stream_options.include_usage`).
  Before, only Anthropic streamed — chat showed no typing animation on
  Ollama/OpenRouter/Groq/etc. Single attempt, no mid-stream retry.
- **Resume repairs crashed-turn history** — a failed turn leaves its rows in the
  store (dangling user message, unanswered tool calls); `Agent::resume` used to
  fail hard on replay ("transcript invariant violated: two user messages in a
  row"), bricking those sessions. Replay now applies the same recovery
  `run_turn` uses live, skips a still-illegal row, and trims the tail.
- **Fallback chain verified + test gap closed** — interactive chat builds
  `FallbackChat` from `agents_defaults` via `provider_registry::chain_for`;
  new tests: 429 fails over, 4xx does not, streaming fails over only before
  the first delta. MOM (`mom.run`) verified aggregating proposer outputs.
- **API Keys page covers ALL managed key types** — `env.list` now returns the
  full MANAGED set with an additive `group` field (llm/messaging/search/speech);
  the settings page renders collapsible group panels. Values stay masked.
- **Token budget measured + trimmed** — repeatable breakdown in
  `tests/token_budget.rs` (prompt 4091 + 30 tool schemas 4723 chars/4);
  camera_capture, vision_analyze, delegate_task, send_message join the default
  deferred list: model-facing input 7604 → 7142 per call, tools still load on
  demand.
- **Rail collapse** — the titlebar panel button now slides the left rail
  closed/open (200ms motion-safe width animation, content clipped not
  reflowed). SESSIONS group collapsed by default, showing the 7 newest; the
  session list scrolls separately under a fixed nav head; new sessions appear
  live (refetch on unknown `turn.started`).
- **Chat feel** — instant user-message echo on send (was delayed by
  session.create), pending dots render in the reply's slot from the moment of
  send (reasoning models think silently first), THINKING rows collapsed by
  default, seeded tool chips render before their row's text, slash `/` menu in
  the Code page via a shared `useSlashMenu` hook.
- **Window/pan + inputs** — `overflow: clip` on html/body + shell kills the
  whole-window horizontal swipe (hidden still allowed focus-induced pans);
  dropdowns get a token-tinted chevron (native glyph invisible on dark);
  text inputs lose the focus rectangle; dark-mode code blocks use Shiki's dual
  theme; the `regent` tool description teaches the real name-keyed provider
  schema (17 kinds + agents_defaults ModelRef examples).
- **Status-bar popovers** — gateway, agents, cron, and context % each open a
  small panel (shared StatusBarPopover primitive, outside-click + Esc dismiss)
  showing model/sessions/cron state and token usage — all from existing RPCs.
- **Skills & Tools grouped redesign** — search + Skills/Toolsets tabs +
  "All"-first category chips with counts + grouped sections with per-row
  toggles, replacing the master-detail layout (Hermes parity).
- **Verified** — `cargo test -p regent-deacon -p regent-providers -p
  regent-agent -p regent-tools` green; `bun run typecheck` + `bun run build`
  green; fresh release deacon driven over stdio (status/list/history) plus
  in-app chat E2E against Ollama Cloud.

## 2026-07-09 - desktop app: Code handoff, session search, mic dictation + polish

- **Normal chat to Regent Code handoff** - text-only prompts that look like
  coding tasks now redirect from the regular chat composer to `/code?task=...`
  instead of starting a normal chat turn. The Code page consumes that task once,
  immediately starts `code.plan`, and then cleans the URL back to `/code`.
- **Regent Code landing polish** - the Code page now shows the centered
  `REGENT CODE` wordmark, keeps the title fixed while the task input expands,
  and now renders the same full Composer used by regular chat, including the
  attach button, mic control, model pill, circular send/stop button, and
  coding-specific placeholder.
- **Shared seven-line prompt bar** - extracted the rounded prompt input into a
  shared `PromptInputBar` used by both regular chat and Regent Code. The input
  now auto-sizes from one line up to seven visible wrapped lines, then scrolls
  internally, so long prompts no longer push the surrounding hero/title layout.
- **Softer prompt shadow** - the shared chat/Code input bar now uses a lighter
  prompt-specific shadow token, reducing the heavy drop shadow without changing
  other elevated overlays or cards.
- **Light-mode prompt depth** - increased the light-theme prompt shadow for
  both chat and Regent Code input bars so they read as floating surfaces
  without changing the dark-mode shadow.
- **Chat composer lift** - raised the regular chat input bar to match Regent
  Code's bottom breathing room and expanded transcript padding so streamed
  messages still clear the floating composer.
- **Session rail search fixed** - the search field above Sessions is now a real
  controlled filter over session title, source, model, id, and message count.
  Search reveals matches even when the Sessions or Archived groups are
  collapsed, and it shows a clear no-matches message.
- **Chat mic speech-to-text** - the regular chat mic button now starts/stops a
  push-to-record flow with live text preview in the composer while speaking.
  It reuses browser interim recognition when available, falls back to periodic
  local transcription previews, then settles the final transcript through the
  desktop voice-server lifecycle by converting the browser recording to 16 kHz
  WAV and sending it to the local OpenAI-compatible
  `/v1/audio/transcriptions` endpoint without auto-sending.
- **Home hero spacing** - tightened the gap between the main `REGENT` wordmark
  and subtitle so the empty chat state reads as one compact lockup.
- **Verified** - `npm.cmd run typecheck`; `npm.cmd run build`.

## 2026-07-07 — desktop app M9: dark theme, chat embeds, notifications + keybinds

- **Dark theme** — a real designed dark ramp (warm-charcoal base off the bone
  hue, brand teal kept; text ramp clears WCAG AA on the dark bg), not an
  inversion. `:root[data-theme="dark"]` + a `prefers-color-scheme` default for
  an un-chosen first run; an explicit Light/Dark choice always wins. Theme
  store on `useSyncExternalStore` (persists to localStorage, stamps `data-theme`
  on `<html>`), a no-flash inline head script, and a real **Appearance**
  settings section (Light/Dark/System).
- **Chat embeds (consent-gated)** — YouTube (privacy `youtube-nocookie`) and
  OpenStreetMap links render a placeholder card; the iframe mounts only after
  the user clicks Load. Fenced ```mermaid``` blocks render to local inline SVG
  (`securityLevel: 'strict'`, falls back to the raw code on parse error). CSP
  extended minimally: `frame-src` youtube-nocookie + openstreetmap only.
- **Notifications + chime + keybinds** — on a turn completing while the window
  is unfocused, a native notification (Tauri notification plugin) fires and a
  ~150ms WebAudio chime plays (no binary asset); silent when focused. A
  keybinds panel (opened with `?`) lists the shortcut map.
- **Live config fix** — corrected a user config.yaml the agent had bricked
  before `config.set` existed (it had written `providers` as a list with
  `type`/`priority`/`model` and provider `ollama-cloud`; the schema wants a
  name-keyed map with `kind`/`api_key_env`/`models` and enum `ollama` +
  `base_url`). Rewritten to a validated equivalent (verified by loading it in
  the release deacon); the broken file is backed up alongside it.
- **Verified** — `tsc` clean, `bun test` 7/7, `next build` (8 static pages),
  `cargo build` (Tauri crate) green with the notification plugin.

## 2026-07-07 — desktop app M8: chat parity, attachments + config-write safety & skills fixes

- **Chat surface** — Shiki code highlighting (offline JS engine, no CDN),
  expandable long code blocks, click-to-zoom images. Composer v2: model
  hot-swap pill, `/`-command completions, input history (↑/↓), scroll-to-
  bottom button, live turn timer.
- **Attachments end-to-end** — attach button → `attachment.put`
  (`$REGENT_HOME/attachments/<session>/`, 20 MB cap, traversal-safe) →
  `prompt.submit {attachments}` appends file refs the agent's tools read.
  Staged chips with remove; upload failure aborts the send verbatim.
- **Shell** — session rail actions (rename/pin/archive/delete) with
  Pinned + collapsed Archived groups; status bar v2 (model menu panel,
  cron/agents counts, context-% meter fed by turn usage); boot-failure
  overlay when the deacon is dead/never spawned. `session.titled`
  updates the rail live.
- **Deacon (additive)** — `attachment.put`; first-user-turn title
  generation (one cheap aux call → `store.rename_session` → `session.titled`
  notification, never blocks the turn); `input_tokens`/`output_tokens`/
  `context_max` on `turn.usage`; per-turn token tracking in `regent-agent`.
- **Config-write safety (user-reported fatal)** — the agent had no validated
  path to change config, so it hand-edited config.yaml and wrote
  `provider: ollama-cloud`, an invalid enum that made startup fatal. New
  **`config.set {path, value}`** sets a dotted path then deserializes the
  WHOLE file into `DeaconConfig` (the exact startup type) before writing —
  an invalid enum/typo/wrong-type is rejected with that verbatim error and
  the file is left untouched. The `regent` tool now routes all config edits
  through it and is told never to hand-edit config.yaml. To recover the one
  already-broken file, set its `model.provider` back to `ollama`.
- **Skills fixes** — `skills.view` falls back to the archive so a listed,
  opted-out skill opens instead of erroring "skill not found"; Skills
  overlay tabs no longer collide with the overlay's close button.
- **Verified** — `cargo test` deacon 63 / skills 6 / agent green;
  `config.set` reject/accept + batch-A smoke against the rebuilt release
  deacon; `bun test` 7/7; `tsc` clean; `next build`.

## 2026-07-07 — desktop app M7: event bus, overlays, settings kit, skills restyle + deacon RPC batch A

- **Shared deacon event bus** (`shared/state/deaconBus.ts`) — ONE
  `deacon-event` subscription fanning out to subscribers + store slices
  (per-session turn activity, last error) on a tiny `useSyncExternalStore`
  store (no new deps). `useChatSession`/`useCodeRun` migrated.
- **Overlay framework** — Settings/Skills/palette now float OVER the live
  chat (Hermes overlay-view chrome: blurred scrim, near-fullscreen inset
  card, top-right ×, Esc/scrim dismiss); `/settings` + `/skills` routes
  removed, chat never unmounts.
- **Settings kit + the dead Voice actions fixed** — primitives
  (Section/FieldRow/TextField with dirty-armed centered Apply), rail
  search with field keywords. Root cause of the user-reported breakage:
  the voice pickers list PROVIDERS but wrote them into the `model` config
  key; they now call the new `voice.set {asr_provider|tts_provider}`, with
  models + whisper size as their own fields.
- **Skills & Tools restyle** — top search, Skills/Tools tabs with counts,
  tag/toolset chips, enable/disable switches (`skills.opt_out` /
  new `skills.opt_in`; archived rows stay listed via
  `skills.list {include_archived}` and render dimmed). Tool switches are
  display-only until a config-write RPC exists.
- **Deacon RPC batch A (additive)** — `session.rename/pin/archive/delete`
  (+ `title/pinned/archived` on `session.list`), `skills.opt_in` +
  archived listing, `voice.set` provider params, `args_summary` /
  `result_summary`+`ok` on `tool.start`/`tool.complete`.
- **Butler mic UX** — mic-denied and the silent-mic watchdog now auto-open
  `ms-settings:privacy-microphone` (scoped opener grant) instead of
  describing the Settings path; Windows cannot re-summon its permission
  popup once blocked.
- **Verified** — `cargo test` deacon/skills/store green (new roundtrip
  tests) · batch-A RPCs smoke-tested live against the rebuilt release
  deacon in a throwaway home · `bun test` 7/7 · `tsc` clean ·
  `next build` clean (routes gone as designed).

## 2026-07-06 — desktop app M3c+M4+M5: map/insights windows, Code page, real Settings

- **M4 Code page** (rail + ⌘K + `/code`) — regent-code's flow end-to-end:
  bottom composer-style task input → `code.plan` renders the plan as
  markdown → Approve & run → `code.start` streams the live run log (tool
  rows, approval cards — the shared Transcript) → verify passed/failed
  badge, report, reverted notice.
- **M3c Butler windows** — dock grows to Conversation · **Map** (MapLibre
  over OSM raster tiles, Nominatim place search; CSP extended to exactly
  those two origins + worker blob for the GL worker) · **Insights** (token
  in/out bars + session/turn/message counters from `insights.get` — real
  data, no fakes).
- **M5 real surfaces** — Settings (Model get/list/set · Voice status/models/
  set · Memory list/pin/forget + pending approvals · About; unbuilt Hermes
  sections show honest roadmap states), Skills & Tools (skills.list/view +
  tools.list), Cron (list/toggle/run/remove), Profiles (SOUL editor over
  persona.get/set). Sonnet subagent built most of it (hit its session limit
  at the very end; cron/profiles routes + palette finished in-session).
- **Markdown everywhere** — assistant/thinking text through react-markdown
  +GFM on tokens; links open in the system browser (opener plugin).
- **Motion recalibrated to the Hermes rule** — reduced-motion (incl. Windows
  "Animation effects" OFF) now suppresses only movement; fades stay: loader
  swing, control transitions, voice-dot levels. Full motion (rises/settles,
  route transitions, row entrances) when animations are on. This was the
  root cause of every "nothing animates" report.
- **Verified** — `bun test` 7/7 · `tsc` clean · `next build` 9 static routes ·
  transport/token/layering audits clean · `tauri build --no-bundle` green.

## 2026-07-06 — desktop app: per-turn transcript, approvals, computer-use parity + M3b windows

- **Per-turn transcript (Hermes-style)** — chat now renders the turn's
  structure, live and from history: quiet **Thinking** blocks (stored
  `reasoning`), **tool rows** (wrench + name, spinner while running, error
  tint on failure — live via the deacon's existing `tool.start`/`tool.complete`
  events), and the final reply consolidates streamed fragments (no
  duplication when deltas interleave with tools). `session.history` rows now
  carry `reasoning` + `tool_calls` (additive).
- **Approvals in chat** — `approval.request` renders an Approve/Deny card;
  the answer goes back over `approval.respond`. Without this, every mutating
  computer-use action silently hung 120s then denied — the actual "computer
  use doesn't work" failure mode on surfaces with no approval UI.
- **Computer-use parity** — the desktop's deacon spawn now defaults
  `REGENT_COMPUTER_USE=1` like regent-cli and the voice server (real env /
  `.env` still win). CLI chat, `regent call`, and the desktop are in unison;
  stale `regent-deacon`/`regent-voice-server` processes killed and both
  release binaries rebuilt (the regent-web/`regent call` breakage was stale
  binaries — their fixes were already in source).
- **Resume UX** — clicking a session shows a Loader (no more dead wait);
  `session.resume` + `session.history` fetch in parallel.
- **M3b (Butler windows, first slice)** — React Spring lands: draggable
  floating windows (borderless + shadow, header drag, click-to-front,
  remembered positions) with a live **Conversation** window fed by the call's
  caption log, toggled from a dock chip. Snap-docking + more window types
  come with real agent-driven content.
- **Verified** — `bun test` 7/7 · `tsc` clean · `next build` clean ·
  bridge `cargo test` 3/3 · `cargo test -p regent-deacon` 56/56 ·
  `tauri build --no-bundle` green.

## 2026-07-06 — desktop app: braille voice mark, real history on resume, stuck-call fixes

- **Butler visual** — the 3D ring is out; Regent's mark is the regent-web
  **braille dot field** (`VoiceDots`, faithful port of `BrailleVoiceViz`:
  canvas 60fps from the analyser, GSAP-breathed idle floor), recolored from
  the `--accent` token and given a **radial alpha falloff** so the field
  melts into the grid instead of ending in a hard rectangle (the source sat
  on a dark page). Butler icon is now the real mark from
  `assets/ButlerModeIcon.svg` (cloche-and-hand), not a generic audio glyph.
- **Fix (stuck on "Listening")** — WebView2 can hand back a **suspended**
  AudioContext when creation happens seconds after the opening click (server
  probe + mic prompt consume the gesture window); a suspended graph = dead
  VAD + frozen visualizer. The context is resumed on creation with a
  one-shot pointer/key fallback, and the source file's peakRMS `console.debug`
  diagnostics are restored (dropping them was a mistake — they exist to
  debug exactly this).
- **Feature (deacon, additive)** — new `session.history` RPC: stored
  user/assistant transcript rows (`store.get_conversation` was already
  there, never exposed). Desktop seeds a resumed session's transcript from
  it — clicking a rail session now shows past messages. Seed never clobbers
  live turns (reducer guard + test). Deacon: 27/27 tests green, release
  binary rebuilt (running process must be killed for the new method to be
  live — done).
- **Verified** — `bun test` 5/5 · `tsc` clean · `next build` clean ·
  `cargo test -p regent-deacon` 27/27 · `tauri build --no-bundle`.

## 2026-07-06 — desktop app: hydration fix + UI polish pass (user feedback)

- **Fix** — React hydration mismatch on boot: `useSessions` initialized
  `loading` from `isTauri()`, so the static prerender and the first in-shell
  render disagreed (Loader vs empty-state). Initial state is now
  environment-independent; the shell check moved into the effect.
- **Design pass** (vs Hermes reference): watermark no longer stacks under the
  hero (it was rendering as a second giant REGENT — now it appears only behind
  live transcripts, fainter, neutral-toned); composer rebuilt as a floating
  rounded surface with a circular send/stop (stray orb dot dropped); thin
  quiet scrollbars app-wide; denser session rows (`dense` ListRow); main pane
  sits on `--surface` for depth against the rail.
- **Nothing dead-ends** — Skills & Tools / Messaging / Artifacts / Settings now
  route to titled placeholder pages (EmptyState "on the roadmap"), wired from
  the rail, palette, and the titlebar gear.
- **Butler** — setup failures (voice server unreachable/CORS-ungranted, mic
  denied) now render as the full centered error block instead of a caption.
- **Verified** — `bun test` 4/4 · `tsc` clean · `next build` clean (6 static
  routes) · `tauri build --no-bundle`.

## 2026-07-06 — desktop app M3a: Butler Mode (voice call core)

- **Feature** — full-screen "Jarvis" view on the existing voice stack: the
  titlebar audio button opens it; Esc/X exits (mic + audio graph torn down).
  Kinetic Three.js particle core (teal ring, ~2.6k points) breathes when idle
  and swells with speech amplitude — the mic and the reply audio feed one
  analyser; GSAP glides the per-phase energy (idle → listening → thinking →
  speaking). Token-tinted drifting grid field behind it, radially faded.
  Live captions: phase · heard · reply · errors verbatim.
- **Ported, not reinvented** — the VAD turn loop (`callLoop.ts`) and speech
  I/O (`speechClient.ts`) are near-verbatim ports of regent-web's
  battle-tested `localCall.ts`/`speechServer.ts` (same thresholds, barge-in,
  noise floor, hung-turn watchdog, keepalive handling). Camera frames
  (`/call/frame`) deliberately not ported yet.
- **Voice-server lifecycle** — webview probes `:8000/health` (CSP-allowed);
  when down, the new `voice_spawn` Tauri command launches the prebuilt binary
  detached + hidden with the CLI's env contract, reused across runs. CORS:
  the server only grants one configurable extra origin, so the spawner sets
  `REGENT_CALL_UI_ORIGIN=http://tauri.localhost` (real env wins); a server
  started by the CLI without that grant surfaces an actionable error instead
  of dead fetches. Deacon spawn env refactored to a pure `merged_env` shared
  by both spawners.
- **Deps** — `three` + `gsap` land now (first use, per install-at-first-use);
  Lenis still not needed.
- **Verified** — `bun test` 4/4 · `tsc` clean · `next build` clean ·
  `cargo test` 3/3 · audits clean · `tauri build --no-bundle` green.
  Reduced-motion: static ring, no grid pan (global kill).

## 2026-07-06 — desktop app M2: live chat on the deacon turn stream

- **Feature** — Home is now the chat surface: hero empty-state → composer;
  first submit lazily runs `session.create`, subscribes to that session's
  events, then `prompt.submit`. Streaming transcript (deltas accumulate, seal
  on `turn.complete`), stop button → `turn.interrupt`, rail sessions route
  into `/?id=` and resume (`session.resume`). Composer: auto-growing textarea
  (Enter sends, Shift+Enter newline), attach/mic placeholders, pulsing
  voice-orb placeholder (real orb lands M3), ≥44px send/stop.
- **Fix (M0 bridge)** — `prompt.submit`'s JSON-RPC response only resolves when
  the whole turn ends, but the Rust bridge timed every request out at 30s — a
  >30s turn would spuriously fail the invoke mid-stream. Turn-length methods
  (`prompt.submit`, `code.plan`, `code.start`, `mom.run`) now get 630s
  (deacon's 600s stall ceiling + slack); everything else keeps 30s. The
  viewmodel also ignores `-32000` response errors (already delivered as
  `turn.complete {error}` — no duplicate error rows) and surfaces provider
  errors verbatim (the deacon pre-humanizes 401/402/429).
- **Known ceilings** — resumed sessions start with an empty transcript
  (session history isn't exposed over RPC yet; additive `session.history`
  later); rail rows show `source · short-id` (no titles on the wire);
  thinking/tool-call rows need wire events that don't exist yet (M2.5+).
- **Verified** — `bun test` 4/4 · `tsc` clean · `next build` clean ·
  `cargo test` 3/3 warning-free · audits clean (no transport in presentation,
  tokens only) · `tauri build --no-bundle` rebuilt.

## 2026-07-06 — desktop app M1: shell + design-system primitives

- **Feature** — the app frame: frameless-window titlebar (drag region, native
  min/max/close through a `shared/infrastructure/window` seam — presentation never
  imports `@tauri-apps/api`), left rail (Hermes IA renamed: New session · Skills &
  Tools · Messaging · Artifacts · search · Pinned · Sessions — live over
  `session.list`), status bar (gateway dot + model from `status.get`/`model.get`,
  ticking session timer, version; unfed slots show "—", no fake data), ⌘K command
  palette (Esc closes, focus restored), faint full-bleed watermark.
- **Design system** — `shared/ui`: Button (5 variants incl. titlebar zone),
  SearchField (borderless, underline-on-focus), ListRow, Loader (never literal
  "Loading…"), ErrorState (provider errors verbatim — 401/402/429 never masked),
  EmptyState, inline-SVG icon set. Tokens finished in `globals.css` (AA-fixed warm
  ramp, `--danger`, `--scrim`, global focus ring, reduced-motion kill-switch) —
  zero raw colors outside that file (grep-audited).
- **Chat core (M2 prep)** — `features/chat/domain/transcript.ts`: pure reducer over
  the verified wire events (`message.delta`/`message.complete`/`turn.*`), 4 unit
  tests green (`bun test`). Wire contract documented in the task plan; caught that
  the deacon namespace is `session.*` (singular), not `sessions.*`.
- **Note** — the M1 Opus subagent hit its session limit mid-run (finished only the
  token layer); the shell/primitives were completed in the main session instead.
- **Verified** — `bun test` 4/4 · `tsc --noEmit` clean · `next build` static export
  clean · dependency-direction audit clean (no cross-feature imports, no transport
  in presentation, domain imports nothing) · `tauri build --no-bundle` rebuilt with
  the M1 assets.

## 2026-07-06 — desktop app M0: Next+Tauri scaffold on the deacon seam

- **Feature** — greenfield `src/regent-app/Desktop/`: Next 16 static-export UI inside
  a Tauri v2 shell. The Rust core spawns `regent-deacon` hidden (stdio JSON-RPC — the
  same transport as the CLI and voice server, ADR-033) and bridges it to the webview
  via one validated `deacon_request` command + `deacon-event` events that preserve
  `session_id` for client-side filtering. Least-privilege webview: no shell/fs
  capability, CSP locked to self + the voice-server port (Butler Mode later).
- **Design** — tokens-only styling (`--bg` warm bone / `--accent` teal + derived warm
  ramp in `globals.css`); KONTES Compressed Bold self-hosted behind one `@font-face`
  swap point with a condensed fallback stack — the font file is **personal-use
  licensed** and gitignored (fresh clones silently fall back; commercial distribution
  needs the paid license). Placeholder teal-R icon set (swap at M6).
- **Plan review** — `Regent-Desktop-TASK.md` corrected before build: `regent-web` was
  misidentified as a backend (it's a call-page client); Butler split M3a/b/c;
  clean-architecture trimmed to a thin-RPC-client shape; deps install at first use;
  auto-update deferred. GATE confirmed: deacon seam · font provided · light-first ·
  placeholder brand.
- **Verified** — `bun run build` (static export clean) · `cargo test` in `src-tauri`
  3/3 green incl. a real-deacon `status.get` round-trip against
  `target/release/regent-deacon.exe` · `tauri build --no-bundle` →
  `src-tauri/target/release/regent-desktop.exe` launches.

- **Feature** — new `background_task` tool in the deacon: building software, deep
  research, producing documents/spreadsheets/decks now run as a **detached
  full-toolset agent session**. The tool returns immediately ("started — I'll
  report back"), so a live call keeps flowing and barge-in no longer cancels the
  job. Results and running-status are injected into the **next real turn** on any
  surface (voice, CLI chat, HTTP, gateway platforms) and the model relays them
  naturally; delivered once, then cleared. The voice system prompt routes
  long jobs (incl. `code_task`) through it on calls.
  (`regent-deacon/application/background_task_tool.rs`, `session_manager/lifecycle.rs`
  `run_detached_task`, injection in `dispatcher/session_ops.rs` + `http_serve.rs`.)
- **Fix** — voice server now filters streamed RPC events by **session id**
  (`RpcEvent::Delta/Reply/End` carry `session_id`): a background job's or cron
  turn's deltas can no longer be spoken into a live call.
  (`regent-voice-server/domain/rpc.rs`, `infra/deacon.rs`.)
- **Change** — turn stall ceiling raised 180s → **600s** in both the voice-server
  turn loop and its deacon RPC client (a deep search that streams nothing for
  minutes is legit; keepalives bridge the client meanwhile). Python fallback
  matched.
- Not built (say the word): live mid-call "it's done" announcement (needs a
  client poll channel — today results arrive the next time you speak).

## 2026-07-06 — call: stale-binary "took too long" resets + hidden voice server

- **Fix** — the 7/04 keepalive fix never reached users: `regent call` prefers
  `target/release`, whose binary predated the commit, and reuses any
  already-running `:8000` server forever. Rebuilt; **after voice-server changes,
  rebuild release AND kill the running process**. The Python fallback server also
  gained the keepalive loop it never had (`web_call.py`).
- **Fix** — the voice server spawned by `regent call` opened a visible console
  window on Windows (detached without `windowsHide`); closing it killed the
  voice mid-call. Now spawned hidden (`voiceServe.ts`, browser-open flash in
  `callServe.ts` too). Stop it with `Stop-Process -Name regent-voice-server`.

## 2026-07-06 — computer use: DPI-correct clicks, no focus-stealing flash, CLI default-on

- **Fix** — the PowerShell backend was DPI-unaware: on a scaled display
  (125%/150% — most Windows laptops) screenshots came out logical-size while
  clicks landed in virtualized coordinates, so the model aimed at what it saw
  and missed. Every script now calls `SetProcessDPIAware` first.
- **Fix** — each action spawned a console `powershell.exe`/`cua-driver` with no
  `CREATE_NO_WINDOW`: under the (now hidden) deacon it popped a console that
  also **stole focus from the target window right before SendKeys fired**.
  Both backends now spawn windowless.
- **Change** — the CLI (`regent chat`) now enables `REGENT_COMPUTER_USE=1` by
  default at deacon spawn, matching the voice call's default — safe because the
  TUI's interactive approval still gates every mutating action (voice
  auto-approves; that behavior is unchanged). Opt out with
  `REGENT_COMPUTER_USE=0`. (`regent-cli/shared/infrastructure/deacon/spawn.ts`.)
- Known ceilings (unbuilt): no scroll, double-click, right-click, or drag
  actions; Win-key combos silently drop the modifier (SendKeys limitation);
  primary monitor only.

## 2026-07-03 — call: keepalives during long thinks (no more "took too long" on memory queries)

- **Fix** — the watchdog cutoff could still fire on a genuinely long agentic turn
  (e.g. "what did we do yesterday?" → memory search + reasoning). The voice server
  spoke **one** filler on a slow first token, then waited up to 180s emitting
  nothing — so a >~20s silent think tripped the client's hung-turn watchdog even
  after the speak-time fix. The server now emits a silent `keepalive` line every
  8s while the brain is still working (one spoken filler first, keepalives after);
  the client already resets its watchdog on any streamed line, so a legit long
  turn is never mistaken for a dead one. A real stall still ends the turn after
  180s of continuous silence. (`regent-voice-server/application/turn.rs`; `cargo
  test -p regent-voice-server` green.)
- **Deploy note:** needs a rebuild of **both** `regent-voice-server` and
  `regent-web` (the earlier client silence-watchdog fix ships in the web bundle,
  and the running `.next` build predates it) + a hard reload of the call page — a
  stale build keeps the old cutoff behavior.

## 2026-07-03 — call: surface a missing TTS engine instead of dead air

- **Fix** — a turn on the live voice server with no TTS engine loaded streamed
  reply *text* but no audio, silently (the caller got dead air with no reason).
  It now emits a one-time "TTS unavailable — replying in text only" error up
  front, mirroring the ASR-missing path.
- **Context** — the audit's Surface-6 `SpeechIo`-returns-silence concern was
  about the legacy `regent-realtime` crate, which is **orphaned dead code**
  (nothing depends on it). The live `regent-voice-server` already surfaces
  ASR-missing, TTS-synthesis, and provider failures as errors; this closes the
  one remaining silent-degradation on it. `cargo test -p regent-voice-server`
  green (16 tests).

## 2026-07-03 — hardening: wire-parse panic-surface triage (production paths clean)

- **Triage (audit P3-class)** — reviewed every wire/JSON-parse `.unwrap()` in the
  hot crates (providers, deacon, voice-server, tools) for panic-on-runtime-input
  risk. Result: **effectively none on live request paths** — production parsing of
  untrusted input already uses `Result`/`?`/graceful fallback; the flagged
  `.unwrap()`s are almost all in `#[cfg(test)]` code (or a scripted-mock test
  server). The "~1054 unwraps" headline was dominated by tests and idiomatic
  `Mutex::lock().unwrap()`, not input-panic risk.
- **Fix** — the only production wire-parse unwraps were 3 infallible static-string
  header parses in the voice server's CORS middleware; converted to the canonical
  panic-free `HeaderValue::from_static(...)` (`regent-voice-server/infra/http.rs`).

## 2026-07-03 — security (W2.4 Layer A / P1-004): per-user inbound rate limiter

- **Fix (P1)** — no ingress plane had an inbound rate limit, so a paired-but-
  abusive user (or a burst) could flood the agent. A new `RateLimiter` (per-user
  token bucket, in the gateway lib like `AuthPolicy`) now gates every turn on the
  gateway runner, the deacon webhook (both sync + async paths), and Discord
  interactions — after authz, before any work. Over-limit senders get a "slow
  down" reply; no turn runs.
- Configured via `REGENT_MESSAGES_PER_MIN` (per user; unset/0 = unlimited, the
  default), read by both the gateway bin and the deacon HTTP listener — one knob,
  like the auth env config. In-memory/per-process (a restart resets buckets; two
  processes don't share state — a flood brake, not an accounting ledger).
- Guards: `rate_limited_sender_is_told_to_slow_down_and_runs_no_extra_turn`
  (webhook) + `allows_up_to_capacity_then_denies` / `zero_is_disabled` (limiter).
  With Layer B (per-turn token ceiling), **P1-004 is fully closed**. `cargo test
  -p regent-gateway -p regent-deacon` green.

## 2026-07-03 — security (W2.4 Layer B / P1-004): per-turn token spend ceiling

- **Fix (P1, partial)** — the agent loop had no cost ceiling: one message could
  drive up to `max_iterations` (90) model calls, each re-sending the full
  context, with no bound on tokens — unbounded API spend per message. The loop
  now sums `prompt + completion` tokens across a turn's calls and halts (like
  `max_iterations`) once the running total reaches `AgentConfig::max_turn_tokens`,
  logging the breach. Configured via a new `limits.max_turn_tokens` block in
  config.yaml, threaded into every session's `AgentConfig`.
- **Default off** (`None`) — no behavior change until an operator sets
  `limits: { max_turn_tokens: N }` to cap per-message spend.
- Guard: `token_ceiling_halts_the_turn_before_max_iterations` (a 20-token ceiling
  halts a runaway loop after 2 calls / 30 tokens, before the 90-step ceiling).
  `cargo test -p regent-agent -p regent-deacon` green.
- **Still open — W2.4 Layer A:** a per-user inbound rate limiter at the
  webhook/gateway boundary (anti-flood). This ceiling caps a single turn's cost;
  the rate limiter would cap request *frequency*.

## 2026-07-03 — security: constant-time signature checks on the WeChat/WeCom/Feishu paths

- **Hardening** — the WeChat and WeCom signature checks and Feishu's
  plaintext-mode verification-token check compared the computed value to the
  attacker-supplied one with plain `==`/`!=` (a timing side-channel), while every
  other webhook adapter already used a constant-time compare. Added
  `wechat_crypto::ct_eq` and routed all six sites through it (Feishu reuses its
  existing `feishu_crypto::ct_eq`). No behavior change for valid requests — closes
  the one finding from the per-adapter signature-crypto scan (the verifier layer
  W1.1 authz sits on). `cargo test -p regent-gateway` green (91 tests, incl. the
  WeChat/WeCom/Feishu verify paths + `ct_eq`).

## 2026-07-03 — security (W1.1 / P0-001): per-user authorization on the webhook + Discord planes

- **Fix (P0)** — a signature-valid webhook/Discord request ran a full agent turn
  for **any** sender; the allowlist/pairing `AuthPolicy` was only consulted by the
  polling gateway. The deacon's webhook handler (`infra/webhook.rs`) and the
  Discord interactions route (`infra/discord_interactions.rs`) now gate every turn
  on `AuthPolicy::is_authorized("{platform}:{user_id}")` — **default-deny**: an
  unknown sender's only capability is redeeming a one-time pairing code (persisted
  atomically to `gateway-auth.json`), never running a turn. Reuses the gateway's
  proven policy (the deacon already depends on `regent-gateway`).
- **Generalized auth config** — `load_auth_snapshot` / `persist_auth_snapshot`
  moved from the gateway bin into the gateway **lib** (one source for both planes).
  Operators are now allowlisted via `REGENT_ALLOW_ALL` + `REGENT_ALLOWED_USERS`
  (comma-separated `platform:id`, e.g. `slack:U1,discord:42`); the legacy Telegram
  vars still work as aliases. Persistence is atomic (tmp + rename).
- **⚠ Breaking (intended):** with no allowlist, no `REGENT_ALLOW_ALL=1`, and no
  pairing, the webhook plane now denies everyone (pairing prompt, no turn) — that
  open-bot behavior was the bug. Migration: `REGENT_ALLOW_ALL=1`, allowlist
  operators, or pair.
- Guards: `unauthorized_sender_gets_pairing_prompt_and_runs_no_turn` (webhook —
  proves a signed-but-unauthorized sender gets the prompt and no turn runs) and
  `persist_then_load_round_trips_paired_users` (gateway). `cargo test -p
  regent-gateway -p regent-deacon` green. (ADR-030.)

## 2026-07-03 — call: stop cutting off long spoken replies

- **Fix** — the web call loop's hung-turn watchdog was counting *speaking*
  time as "busy" and resetting the call at ~20s (`busyFrames > 235`), so any
  reply longer than ~20s of think+speak was guillotined mid-sentence with
  "That took too long — I reset. Try again." The watchdog now measures
  **silence**, not busyness: `busyFrames` resets on every streamed line from
  the server (`runTurn` → `onProgress`) and while audio is actively playing
  (`playing.src`), so it only trips on a real ~20s stall (dropped stream),
  never during a long, progressing reply. (`regent-web/hooks/localCall.ts`;
  `tsc --noEmit` clean.)

## 2026-07-03 — telemetry: make the input-token split legible (cache reads ≠ full-price input)

- **Diagnostic** — the Anthropic usage parser rolls `input_tokens +
  cache_read_input_tokens + cache_creation_input_tokens` into one `prompt_total`
  (correct for context-window/compaction accounting, but it makes a warm turn's
  mostly-cached prefix look like a large full-price bill). Both the non-streaming
  and streaming paths now emit a `debug` log splitting `uncached_input`
  (full price) from `cache_read` (~0.1×) and `cache_write` (~1.25×), so the real
  cost of a ~15k `prompt_total` is visible at a glance. No change to the returned
  `TokenUsage` (context accounting still sees the full prefix), the system/
  constitutional prompt, or output quality. Run with `RUST_LOG=debug` to see it.
  (`regent-providers/infra/anthropic/{response,stream}.rs`; `cargo test -p
  regent-providers` green.)

## 2026-07-02 — security/perf remediation wave + standalone build, auto code-routing, camera vision, deferred tools, doc-forge

**Remediation plan executed** (from `docs/audits/2026-07-02-remediation-plan.md`):
- **W3.3 perf** — store reads no longer queue behind writes: a dedicated
  read-only SQLite connection rides WAL beside the write mutex
  (`regent-store/infra/db.rs`; timing test proves a read completes during a
  held write transaction).
- **W2.1/W2.2 cron robustness** — `jobs.json` writes are atomic
  (tmp→rename, previous file kept as `.bak`); corrupt files recover from
  `.bak` (or empty+warn) instead of bricking cron; every load-mutate-save
  (5 admin ops + the tick's persist) serializes under a `.jobs.lock`, and the
  tick merges only the jobs it changed so a concurrent `cron add` survives.
- **W3.1 SSRF pin** — `guarded_get_bytes` connects to the exact validated IP
  (`reqwest .resolve()` per redirect hop), closing the DNS-rebinding TOCTOU.
- **W3.4 secrets ACL** — `.env` writes now set an owner-only Windows ACL
  (icacls) in both the Rust `manage_keys` tool and the CLI keys/setup writers
  (new `shared/infrastructure/storage/lockdown.ts`).
- **W1.2 ingress jail** — keyed (webhook/gateway) sessions always run in the
  filesystem sandbox; integration test proves an external turn's out-of-
  workspace `read_file` is rejected. (ADR-030)
- **W1.3 voice scope** — the voice deacon's auto-approver is now
  `VoiceScopedApprover`: terminal/computer_use/control_app mutations denied,
  benign actions approved; screen capture/vision unaffected (they're ungated
  reads). `REGENT_VOICE_FULL_CONTROL=1` restores blanket approval. The plan's
  Python target was already fixed; the live hole was the Rust voice server's
  defaults.
- **W2.3 memory gate wired** — external sessions' `memory add` stages into
  `pending_writes` (owner approves via existing memory.pending RPC);
  replace/remove refused there; local sessions unchanged. (ADR-030)
- Platform keys: `regent keys` + `manage_keys` now manage every platform
  token the gateway/webhooks actually read (Slack/WhatsApp/Messenger/LINE/
  Mattermost/Twilio/Teams/Feishu/WeChat/WeCom/Mailgun/Jira/Azure DevOps/
  Trello/GChat/speech + Telegram allowed-users, Discord public key).

**New capabilities:**
- **Camera vision on calls + CLI** — new `camera_capture` tool: during a
  `regent call` the call UI streams a JPEG frame every 2.5s (camera optional,
  audio-only fallback) to the token-gated `/call/frame` route → the tool
  returns the fresh frame for `vision_analyze` ("what am I holding?"); outside
  calls it falls back to ffmpeg webcam capture. Screen questions keep using
  computer_use screenshots.
- **Automatic coding harness** — new `code_task` tool in every chat session
  routes nontrivial code changes through plan→execute→verify→revert
  (ADR-027's flow, model-routed, re-entrancy-guarded).
- **Standalone build** — or-core/or-mcp vendored under
  `src/crates/regent-orchustr-core/`; no sibling Orchustr checkout needed.
  (ADR-032)
- **Token efficiency** — deferred toolsets: 12 rare tools' schemas withheld
  per request until `load_tools` fetches them; skills-index hooks capped at
  140 chars. No prompt/constitution changes. (ADR-031)
- **Local/offline models** — `regent setup` with provider `ollama` skips the
  API-key prompt and shows the live ollama model list (or install/pull hints);
  provider plumbing already spoke keyless OpenAI-compat to localhost:11434.
- **doc-forge** — bundled skill (compiled into the deacon, seeded into
  `$REGENT_HOME/skills` at boot, user edits never overwritten): designed
  pptx/docx/xlsx/PDF/CSV with runtime detection (python/bun lanes), a design
  system, and verification steps.

## 2026-07-02 — fix(voice/cron): agent connects reliably · fillers tamed · cron survives reboots

Three reported bugs:
1. **Calls echoed "I heard you say…" (agent never connected).** Root causes:
   the server only saw the API key/model when the CLI injected them (a
   manually started server had neither), and a failed boot-time spawn was
   never retried. Now `spawn_agent` backfills env from `$REGENT_HOME/.env` +
   config.yaml (`model.default`/`base_url`; real env wins), and every turn
   runs `ensure_agent`: dead deacons are detected (pipe-close flag) and
   respawned with a 30s cooldown. Echo mode also SAYS why ("my agent brain
   isn't connected — <reason>") instead of leaving the caller guessing.
   Verified live: scratch-home server reports `agent: ready`.
2. **"One moment, looking that up" on almost every reply.** The filler bridge
   fired at 1.6s, under the typical agent first-token time. Raised to 2.5s
   (quick replies now skip it) and the pool is 8 shorter, varied lines.
3. **Cron/scheduled jobs didn't fire (and died with reboots).** Jobs only
   tick inside a running deacon. New: `regent-deacon --keepalive` (serves the
   cron/board loops after stdin closes) + `regent cron autostart [--remove |
   --status]` — a Windows logon task (schtasks) that starts the keepalive
   deacon now and at every logon. The cron tick lock prevents double-firing
   next to session deacons; missed runs fire on the first tick back
   (lateness catch-up).
- Vision/computer-use on calls: already wired (voice deacon gets the full
  tool catalog, `REGENT_COMPUTER_USE=1` by default, screen via computer_use +
  vision_analyze). A camera-capture tool does NOT exist yet — screen yes,
  webcam no; flagged as follow-up.
- Files: `regent-voice-server` spawn.rs/deacon.rs/http.rs/main.rs/turn.rs +
  Cargo.toml (+serde_yaml); `regent-deacon` bin (keepalive); `regent-cli`
  cronCommand.ts + help.ts; `regent-agent` CAPABILITIES (cron autostart).
- Verified: voice-server 16 + deacon 49+26 + agent 28 tests green; clippy;
  CLI tsc/biome/38 tests; release binaries rebuilt; smoke: engines warm in
  ~12s from existing models, scratch-home agent ready, token/host gates hold.

## 2026-07-02 — feat(cli): `regent migrate hermes|openclaw` — import an existing install

`regent migrate <hermes|openclaw> [--home <path>] [--apply]` — dry-run by
default, additive only (source untouched, existing Regent skills never
overwritten).
- **Hermes:** skills import — Hermes's `skills/<category>/<skill>/SKILL.md`
  tree flattens into Regent's `skills/<name>/` (both agentskills.io format,
  so content copies as-is). Verified against the real `~/.hermes` here:
  82 skills detected in dry-run. Memories / state.db / cron / config are
  detected and reported as not-imported-yet (this machine's Hermes home has
  none of them — importers land when there's data to map).
- **OpenClaw:** source detection + honest "not implemented yet" listing (no
  OpenClaw install exists here to map against).
- Registered in router/help/command groups + the agent's CAPABILITIES
  (hand-to-user list — it edits files, no RPC).
- Files: `regent-cli` features/migrate/cli/migrateCommand.ts (new),
  router.ts, help.ts, commands.ts; `regent-agent` domain/prompts.rs.
- Verified: CLI `tsc` + biome + 38 tests green; live dry-run shows 82 skills
  → `~/.regent/skills`; `cargo test -p regent-agent` green.

## 2026-07-02 — fix(voice): live download progress in /health + the call UI

The first-run model download looked stuck: the engines note said "still
loading" with no hint a ~900MB fetch was running (and the old kokoro/piper/
Qwen3 files on disk are formats the sherpa engines can't read, so the fetch
is genuinely needed). Now `Engines::from_env_with(progress)` streams status
("downloading sherpa-onnx-whisper-small — 250/610 MB" → "unpacking…" →
"loading local engines…") into the /health note and the call turn's error
line. Extraction also became crash-safe: unpack into a temp dir, then rename
into place — a killed process can't leave a half-extracted folder the probe
would mistake for an install.
- Files: `regent-voice-server` infra/download.rs, infra/engines.rs, main.rs.
- Verified: `cargo test -p regent-voice-server` 16 green; clippy + fmt clean.

## 2026-07-02 — feat(voice): local ONNX engines — `regent call` runs on Rust now

The voice server gains real inference (user mandate: Rust + ONNX is the call
path now): whisper ASR + Kokoro TTS via sherpa-onnx, default-on.
- **engines (`local-onnx`, default feature):** `WhisperAsr` (sherpa offline
  recognizer, int8 preferred, `REGENT_WHISPER_SIZE`/`_DIR`/`_LANG`) +
  `KokoroEngine` (kokoro-en-v0_19, `REGENT_KOKORO_DIR`/`_SPEAKER`). Engines
  load in the background at boot (server is reachable instantly; /health
  flips `warm`); first run auto-downloads the sherpa bundles into
  `REGENT_MODELS_DIR` (skip with `REGENT_VOICE_AUTODOWNLOAD=0`) — parity with
  the Python server's download-on-first-run.
- **domain:** `wav::parse_pcm16_mono` — chunk-walking RIFF reader for ASR
  input (16-bit mono PCM; OGG/Opus voice notes still need an opus slice).
- **build:** sherpa-rs-sys runs bindgen (neither the crates.io package nor
  its git tag ships pregenerated bindings) → LLVM installed (winget) and
  `.cargo/config.toml` sets `LIBCLANG_PATH`. Prebuilt sherpa-onnx libs come
  via the crate's `download-binaries` default — no cmake in the loop.
- **CLI:** `regent voice serve` and `regent call` prefer the Rust binary
  (`REGENT_VOICE_SERVER_PATH` override → target/{release,debug} walk-up →
  PATH-side lookup); the Python server + its dep preflight are the fallback.
- Files: `regent-voice-server` infra/{sherpa,download}.rs (new) + engines.rs
  + http.rs + main.rs (engines behind RwLock, background load) +
  domain/wav.rs (new) + Cargo.toml; workspace Cargo.toml (+sherpa-rs/tar/
  bzip2); `.cargo/config.toml` (new); `regent-cli` voiceServe.ts +
  callServe.ts.
- Verified: `cargo test -p regent-voice-server` 16 green (WAV round-trip,
  int8 probe preference); release binary builds + live smoke test (health
  notes, /call/turn 401 without token, 403 on a non-local Host); CLI `tsc` +
  biome + 38 tests green. Full inference check rides the first real call's
  model download.

## 2026-07-02 — feat(voice): regent-voice-server — Rust port of the speech server (secured)

New `regent-voice-server` crate: the python-voice-server's HTTP surface,
call orchestration, and agent brain in Rust (ADR-029). Local ONNX engines are
the next slice — until then `/v1/audio/*` answer 503 with a clear note and
Python remains the speech path.
- **domain (pure, tested):** `strip_markdown`/`strip_spoken` (both Python
  `_speakable`s), `SentenceSplitter` (per-sentence TTS streaming; decimals
  don't split), `classify` (JSON-RPC line router, Python self-checks ported).
- **infra:** `DeaconRpc` — stdio JSON-RPC client into regent-deacon
  (demux by id, latest-wins `turn.interrupt`, drain; tested over an in-memory
  duplex with a scripted deacon) + `spawn_agent` (voice env contract:
  auto-approve/`REGENT_VOICE`/computer-use, kill-on-drop).
- **application:** `run_turn` — ASR → agent stream → per-sentence TTS as
  NDJSON (`heard`/`reply`/`audio`/`timing`), 1.6s filler bridge, echo fallback
  with no deacon. (Deliberately dropped: the raw completions fallback brain
  and librosa time-stretch — deacon-first; say so if either is needed.)
- **SECURITY (user-mandated), vs the Python server:** loopback bind + Host
  allowlist (DNS-rebinding guard); NO wildcard CORS — only the regent-web
  origin (:3000, + `REGENT_CALL_UI_ORIGIN`); `/call/turn` (full agent,
  auto-approved tools) gated by a per-boot token (embedded in /call, served
  to allowed origins at `/call/token`); UI assets compiled in (no traversal);
  25 MB / 8k-char body caps. 5 security tests (tower oneshot).
  The Python server got the interim fixes too: origin allowlist replaces
  `allow_origins=["*"]` + an Origin check on `/call/turn` (no-cors CSRF).
- **regent-web:** `useCall.ts` split to honor the 200-line rule —
  `localCall.ts` (VAD turn loop) + `speechServer.ts` (URL/token/WAV/playback);
  turns now send `x-call-token` (fetched once; "" against the Python server).
- Files: `src/crates/regent-voice-server/**` (new) + workspace member;
  `python-voice-server/{python_server.py,web_call.py,ui/call.html}`;
  `src/regent-web/hooks/{useCall,localCall,speechServer}.ts`.
- Verified: `cargo test -p regent-voice-server` 13 green; clippy + rustfmt
  clean; `py_compile` clean; regent-web `tsc` clean.

## 2026-07-02 — feat(constitution): vectorize — core in the prompt, full document in tri-modal memory

Phase 2 of ADR-028: the always-on constitution shrinks to a token-efficient
CORE while the full document becomes retrievable memory (Graph + SQLite/FTS5 +
Vector + rank-fusion, per ADR-013).
- **domain (pure, tested):** `constitution_sections()` (parse the 16 `## N.`
  sections), `constitution_core(name)` (preamble + §3 Character + the
  safety-relevant §11/§12/§14/§16 verbatim + an index pointing the agent at
  `memory_search` for the rest — limits never depend on retrieval recall),
  `constitution_chunks()` (per-section graph entries ≤ the 2,000-char cap;
  long bullet lists split per line; each chunk carries a `[Constitution §N —
  Title]` prefix so it stands alone when recalled).
- **application:** `regent-deacon` `sync_constitution` use case — enabled:
  seed/upgrade the persona row to the core (user edits untouched) + ingest
  chunks as pinned `constitution` nodes (UserStated trust, hash-dedup
  idempotent, stale-node reconcile on document updates); disabled: clear the
  shipped row + remove the nodes. Called from the composition root.
- `regent-graph`: `constitution` added to the dedup-lookup kinds. Retrieval
  needs no change — FTS/vector/graph fusion has no kind filter, and
  `render_prompt_block` (memory/user kinds only) stays unpolluted.
- Files: `regent-agent` domain/prompts.rs + lib.rs; `regent-deacon`
  application/constitution.rs (new) + mod.rs + lib.rs + bin; `regent-graph`
  application/orchestrators.rs.
- Verified: `cargo test -p regent-agent -p regent-graph -p regent-deacon`
  green (7 new tests: sections/core/chunks + 4 sync cases); clippy clean;
  touched files rustfmt-clean (pre-existing drift left alone).

## 2026-07-02 — feat(prompts): separate SYSTEM_PROMPT · CONSTITUTIONAL_PROMPT · CAPABILITIES (opt-in constitution)

The monolithic prompt in `regent-agent` is now three named layers in a pure
domain module, plus a new opt-in constitutional values layer (character +
hard boundaries, grounded in Christian biblical values).
- **domain:** `regent-agent/src/domain/prompts.rs` — `SYSTEM_PROMPT` (renamed
  from `BASE_PROMPT`, text unchanged), `CAPABILITIES` (unchanged), and
  `CONSTITUTIONAL_PROMPT` — a versioned document at
  `regent-agent/prompts/constitution.md` (16 numbered sections so its internal
  references resolve), `include_str!`'d; `constitution_text(name)` fills the
  `[Agent Name]` placeholder.
- **store:** `constitution` is a first-class persona row (valid key, seeded
  empty). `persona_block()` renders it FIRST with a supremacy header — both
  the deacon and the gateway inherit it with no prompt-assembly changes.
- **deacon:** additive `constitution.enabled` config (off by default). Boot
  sync: enabled + empty row → seed from the shipped document; disabled →
  clear only an unmodified copy (a user-edited constitution is kept).
- **CLI:** `regent setup` gains a Constitution opt-in question (+
  `--constitution y|n` for non-interactive runs), written to config.yaml.
- Files: `regent-agent` prompts.rs + prompts/constitution.md (new), lib.rs,
  domain/mod.rs; `regent-store` infra/persona.rs; `regent-deacon`
  domain/config.rs + bin/regent-deacon.rs + session_manager/build.rs (rename);
  `regent-gateway` bin/gateway.rs (rename); `regent-cli` setupCommand.ts.
- Decisions: ADR-028. Next (same task): vectorize — ingest the sections into
  graph memory (tri-modal retrieval) and shrink the always-on block to a core.
- Verified: `cargo test -p regent-agent -p regent-store -p regent-deacon`
  green (5 new tests); clippy clean; touched files rustfmt-clean; CLI `tsc`
  clean + 38 `bun test` green; setupCommand's one biome hit predates this.

## 2026-07-01 — feat(regent-code): §F P1 coding harness — plan-mode → verify → revert

The flagship of §F: a coding-specialized harness over `regent-agent` that does
**plan-mode gate → edit → per-step verify → revert-to-last-green**, surfaced as
`regent code`. A disciplined wrapper around the existing loop, not a rewrite.
- **domain (pure, unit-tested):** `detect_build_tool` (repo root manifests →
  Cargo > Npm > Pytest > Make), `BuildTool::verify_command`, `plan_toolset`
  (read-only subset `read_file`/`glob`/`search_files`/`ls` in plan mode),
  `parse_verify` (exit + stdout/stderr → `{passed, summary}`).
- **application:** `CodeHarness` loop over `Agent` — plan (read-only) → approve →
  execute (full toolset) → verify → revert-on-fail. Phase prompts adopt Claude
  Code's plan-mode discipline (read-only supersedes; explore + reuse; structured
  Context/Approach/Files/Reuse/Verification plan; execute = root-cause, no gold-plating).
- **infra:** `VerifyRunner` (spawn the detected test/build lane) + `GitCheckpoint`
  (snapshot before execute; on fail restore tracked files + remove new ones;
  outside git → report-only). `Verifier`/`Checkpoint` are ports so the loop is
  testable without real builds.
- **surface (§H):** `code.plan` (read-only → PLAN) + `code.start` (snapshot →
  execute → verify → revert) RPC, run over the daemon's existing session path so
  approval/streaming/interrupt are reused (ADR-027 approach A); `regent code
  "<task>" [--yes]` CLI with a y/N plan gate; CAPABILITIES + help + command groups
  gain `code`. Both RPC methods are on the admin-tool DENY list (no self-driving).
- Plan-mode read-only is enforced structurally (`ToolCatalog::restrict_to`), not by
  prompt — write/terminal tools are absent from the plan turn's catalog.
- Files: `src/crates/regent-code/**` (new crate); `regent-deacon`
  `session_manager/{code,lifecycle,admin}.rs` (split out — mod.rs back to 178 lines)
  + `dispatcher/code_ops.rs`; `regent-agent` CAPABILITIES; `regent-cli`
  `features/code/cli/codeCommand.ts` + router/help/commands.
- Decisions: ADR-027. P2 (deferred): auto-routing coding chat, worktree isolation,
  code-context RAG — on the proven core, not before.
- Verified: `cargo test` — regent-code 14 (domain + git checkpoint + harness_flow
  integration over a scripted provider), regent-deacon 44+26; clippy + fmt clean.
  CLI `tsc` + `biome` + command/args tests green.

## 2026-07-01 — refactor(deacon)!: rename regent-daemon → regent-deacon

User-requested full rename of the core daemon crate. Renamed the crate dir +
package + `regent-deacon` binary + bin file, the integration test file
(`deacon_basics.rs`), every `regent_daemon` import/path, the CLI + Python
daemon-spawn paths, and the `REGENT_DAEMON_PATH` → `REGENT_DEACON_PATH` override.
- **BREAKING:** the binary is now `regent-deacon`; build with `cargo build -p
  regent-deacon`; the path-override env var is `REGENT_DEACON_PATH`.
- Extended (same request) to the daemon-named identifiers: `DaemonConfig`→`DeaconConfig`,
  `DaemonError`→`DeaconError`; the TS `shared/infrastructure/daemon/` dir → `deacon/` with
  `locateDeacon`/`connectDeacon` + the `deacon-locate`/`deacon-spawn` failure codes.
- Intentionally unchanged: the generic word "daemon" (the OS process concept, in prose) and
  the `Dispatcher` type — not the `regent-daemon`/`Daemon*` token. Historical changelog
  entries below keep their original wording (a dated record).
- Verified: regent-deacon builds + 44+26 tests green; `regent-deacon.exe` builds;
  CLI `tsc` clean; renamed files `biome`-clean.

## 2026-06-30 — feat(tools): ls — list a directory (§F coding triad)

- `ls` tool: list a directory's immediate entries (name · dir|file · size),
  dirs first. Non-recursive — completes the Claude-Code coding triad with `glob`
  (path patterns) and `search_files` (content grep). Jailed via `ToolContext`.
  Registered in core. The §F editing craft (file_edit · glob · grep · apply_patch
  · ls) is now in place as tools; the `regent-code` *crate* (plan-mode gate +
  per-step verify + worktree) remains the larger harness piece.
- Files: `regent-tools/infra/ls.rs` (new), `infra/mod.rs`, `application/registry.rs`.
- Verified: `cargo test -p regent-tools` green; clippy clean.

## 2026-06-30 — fix(voice/cli): TTS symbols · noise · welcome art · call vision/computer-use

Four reported bugs:
1. **TTS read symbols aloud** ("asterisk", "slash", …). Added `_speakable()` to
   the voice server — strips markdown/structural symbols (`*_~#>|`, backticks,
   `/`, bullets, headings, numbered lists, `label`→label) before synthesis;
   applied in both Kokoro + Piper TTS wrappers (one chokepoint).
2. **Welcome art dwarfed by long left column.** `WelcomePanel` now caps category
   rows (6/section) and items per line (6) and collapses overflow to "…" — the
   left text stays compact so the king mark keeps its size. (Also fixed a
   pre-existing `??=`-in-expression lint in `groupBy`.)
3. **Background noise transcribed as words.** Enabled faster-whisper `vad_filter`
   (+`min_silence_duration_ms: 300`) so non-speech/silence is dropped before decode.
4. **Calls couldn't see the screen / drive apps.** The call routes through the
   full agent daemon (`web_call.py`), which now also enables `computer_use`
   (`REGENT_COMPUTER_USE=1`) by default for voice — so "look at my screen / open
   this site" works: screenshot→see→click/type, plus vision_analyze (always in
   catalog) and browser control (when `REGENT_BROWSER_MCP_URL` is set). Opt out
   with `REGENT_VOICE_COMPUTER_USE=0`. (Needs the rebuilt daemon + a vision key.)
- Files: `python-voice-server/python_server.py`, `python-voice-server/web_call.py`,
  `regent-cli/app/presentation/WelcomePanel.tsx`.
- Verified: `tsc` + `biome` clean; `py_compile` clean; `_speakable` spot-checked.

## 2026-06-30 — feat(tools): video_analyze — analyze a video → text (§C)

- `video_analyze` tool (Hermes `video_analyze` gap): analyze a video (http(s)
  URL / local path / data: URL, ≤50 MB) and return a description/answer. Mirrors
  `vision_analyze` — reuses the shared SSRF guard + the vision provider config,
  with an optional `REGENT_VIDEO_MODEL` override; sends a `video_url` content
  part to a video-capable model. Registered in core (`media` toolset).
- Files: `regent-tools/infra/video_analyze.rs` (new), `infra/mod.rs`,
  `application/registry.rs`. Verified: `cargo test -p regent-tools --lib
  video_analyze` 2/2; clippy clean.

## 2026-06-30 — perf(call): tighten voice-call startup polling 500ms→250ms

- `regent call` polled the speech backend (server-up + models-warm) and the web
  UI readiness every 500ms; readiness usually lands mid-tick, so the call could
  wait up to ~0.5s per gate after the service was actually ready (≈1s across the
  up + warm + browser-open gates). Tightened to 250ms ticks (loop bounds doubled
  to keep the same ~30s budgets), so the call connects as soon as it's ready —
  shaving ~0.75–1s off perceived start. Lightweight localhost polls; no new deps.
- Note: chat *response* latency has no fixed delay to cut — the daemon persists
  across the chat (spawned once), deltas flush at 50ms, and the provider retry
  backoff sleeps only on failure; remaining latency is the model API + the
  one-time session/prompt build.
- Files: `regent-cli/features/call/cli/callServe.ts`. Verified: `tsc` + `biome` clean.

## 2026-06-30 — feat(tools): full tools.list catalog + CAPABILITIES lists all tools

- `tools.list` (and the welcome panel's **Tools** section + `regent tools list`)
  now returns the **full session catalog** — core + memory + skills + kanban +
  persona + keys + delegate + message + the in-process `regent` tool + (opt-in)
  browser + the new file_edit/apply_patch/glob/vision_analyze/image_generation/
  computer_use — instead of just the bare core set. Extracted
  `SessionManager::build_main_catalog` (shared by session build + listing, so the
  panel and the agent never drift) + `list_tool_definitions`; `tools.list` is now
  async over it. The per-surface `disable` filter + RPC hook stay session-only.
- `CAPABILITIES` prompt now enumerates the agent's actual tool abilities (find
  files, precise edits, see/generate images, drive the desktop via computer_use,
  …) so the agent knows what it can do.
- Files: `regent-daemon` (`session_manager/build.rs`, `dispatcher/admin_ops.rs`,
  `dispatcher/mod.rs`), `regent-agent/lib.rs`.
- Verified: `cargo check -p regent-daemon -p regent-agent` clean; daemon clippy clean.

## 2026-06-30 — feat(tools): image_generation — text→image (§C)

- `image_generation` tool (Hermes `image_generation_tool` gap): generate an image
  from a prompt via an OpenAI-compatible `/images/generations` endpoint
  (`b64_json`), save the PNG under the artifacts dir, reveal it, return the path.
  Self-contained + env-config (`REGENT_IMAGE_BASE_URL`/`REGENT_IMAGE_MODEL`/
  `REGENT_IMAGE_API_KEY`, falls back to `REGENT_API_KEY`); registered in core.
- Files: `regent-tools/infra/image_generation.rs` (new), `infra/mod.rs`,
  `application/registry.rs`. Verified: `cargo test -p regent-tools --lib
  image_generation` 1/1; clippy clean.

## 2026-06-30 — feat(tools): glob — find files by path pattern (§C / §F)

- `glob` tool: find files by glob (`**/*.rs`, `src/**/test_*.py`) — the
  Claude-Code complement to `search_files` (which is content `grep`). Pure
  `glob_to_regex` translator (`**/`→optional dir prefix, `*`→within-segment,
  `?`→one char; regex metachars escaped), unit-tested; walks the tree skipping
  `.git`/`target`/`node_modules`/etc. No new deps (reuses `regex`+`walkdir`).
- Files: `regent-tools/infra/glob.rs` (new), `infra/mod.rs`, `application/registry.rs`.
- Verified: `cargo test -p regent-tools --lib glob` 2/2; clippy clean.

## 2026-06-30 — feat(tools): apply_patch (V4A multi-file) + computer_use as default GUI automation (§C)

- `apply_patch` tool (Hermes `patch_parser` / V4A-style diffs): apply a
  `*** Begin Patch` … `*** End Patch` envelope with `Add`/`Update`/`Delete File`
  sections in one call. Pure V4A parser (`parser.rs`, unit-tested) split from the
  applier; Update hunks apply as anchored replaces (context+removed block must
  match uniquely, like `file_edit` but multi-line/multi-file). Registered in core.
- `computer_use` description now marks it the **preferred GUI-automation path**
  (browser, desktop apps, typing, clicking) whenever a direct API/CLI isn't
  practical; fixed the module doc (CUA is the default backend, not PowerShell).
- Files: `regent-tools/infra/apply_patch/{mod,parser}.rs` (new, each ≤200 lines),
  `infra/mod.rs`, `application/registry.rs`, `infra/computer_use/mod.rs`.
- Verified: `cargo test -p regent-tools --lib apply_patch computer_use` green
  (apply_patch 4, computer_use 5); clippy clean.

## 2026-06-30 — feat(tools): computer_use — desktop control via CUA (§C)

- `computer_use` tool (Hermes `computer_use` gap): coordinate-based desktop
  control — `screenshot` · `click(x,y)` · `type(text)` · `key(combo)`. The model
  drives a screenshot→read(vision_analyze)→act loop; the tool runs one action
  per call. **High-privilege**, so: feature-flagged (only registered when
  `REGENT_COMPUTER_USE=1`), every mutating action approval-gated (screenshot is
  read-only), screen content treated as untrusted data (§10.2).
- **Default backend is CUA** (`CuaBackend`) — drives the cross-platform
  `cua-driver` binary (trycua/cua), the same driver Hermes uses, via
  `cua-driver call <tool>` (screenshot/click/type_text/hotkey). Binary
  configurable via `REGENT_CUA_DRIVER_CMD`; missing binary → install hint.
- Fallback `PowerShellBackend` (native Windows: `System.Drawing` capture +
  user32 P/Invoke, no new native deps) selectable via
  `REGENT_COMPUTER_USE_BACKEND=powershell`. Backends behind the `ComputerBackend`
  trait — tests use a mock (no real input injection).
- Files: `regent-tools/infra/computer_use/{mod,cua,powershell,tests}.rs` (new,
  each ≤200 lines), `infra/mod.rs`, `application/registry.rs`.
- Verified: `cargo test -p regent-tools --lib computer_use` 5/5 (parse · feature+
  approval gating · sendkeys/combos · cua image extraction); clippy clean.
  Note: the `cua-driver call` JSON contract follows cua-driver-rs docs — validate
  against an installed cua-driver (not runnable in this environment).

## 2026-06-30 — feat(tools): vision_analyze + shared SSRF guard (§C vision)

- `vision_analyze` tool (Hermes `vision_tools.py` port, text path): analyze an
  image and return a description/answer. Accepts an `http(s)` URL, a local file
  path (jailed), or a `data:` URL; sniffs mime from magic bytes; base64-encodes
  and sends to a vision model over an OpenAI-compatible endpoint; returns text.
- Regent's chat contract is text-only, so the tool **owns its own vision call**
  and returns text — no shared-contract/wire-adapter surgery. Vision model
  configured by env (mirrors web_search): `REGENT_VISION_BASE_URL` ·
  `REGENT_VISION_MODEL` (default `google/gemini-2.5-flash`) · `REGENT_VISION_API_KEY`
  (falls back to `REGENT_API_KEY`). 20 MB cap.
- Extracted the SSRF guard into `infra/net.rs` (`guarded_get_bytes` +
  `is_blocked_ip`/`validate_public_url`) — **one** implementation now shared by
  `web_fetch` and `vision_analyze`, so the private-IP denylist can't diverge.
  `web_fetch` refactored to use it (behavior unchanged; SSRF tests moved to net).
- Files: `regent-tools` (`infra/vision_analyze.rs` new, `infra/net.rs` new,
  `infra/web_search.rs` refactor, `mod.rs`, `application/registry.rs`, +`base64` dep).
- Verified: `cargo test -p regent-tools` 75/75 (incl. web_fetch refactor, vision 4,
  net 2); clippy clean (pre-existing search_providers warning untouched).

## 2026-06-30 — feat(tools): file_edit — anchored unique string-replace (§C file-ops / §F.1)

- `file_edit` tool: replace an exact, UNIQUE `old_string` with `new_string`;
  fails if absent (NotFound) or non-unique (Ambiguous, with match count). Claude
  Code's FileEdit contract — the biggest editing win over whole-file `write_file`
  (change one spot without clobbering the rest), and the core primitive §F
  (regent-code) builds on.
- Pure core `apply_anchored_edit(src, old, new)` (unit-tested) split from the
  executor (path-jail I/O via `ToolContext::resolve`). Empty/identical
  `old_string` rejected; an ambiguous match leaves the file untouched.
- Registered in the core catalog beside read_file/write_file; auto-appears in
  `regent tools list` (model-facing tool, not a CLI command — no §H sync needed).
- Files: `regent-tools/infra/file_edit.rs` (new), `infra/mod.rs`, `application/registry.rs`.
- Verified: `cargo test -p regent-tools --lib file_edit` 6/6; clippy clean (the
  pre-existing search_providers "items after test module" warning is untouched).

## 2026-06-30 — feat(mom): MoM surface — config groups + `mom.run` RPC + `regent agents mom` CLI (§B.P1)

- Makes MoM runnable end-to-end. `config.mom` is a named-group map
  (`name → {proposers: [specs], aggregator, max_proposers}`); specs are
  `"provider/model"` (or bare → `agents_defaults.primary`) resolved through the
  provider registry (item A). Additive, `deny_unknown_fields`.
- `mom.run` RPC: resolves a group's proposer + aggregator specs, fans out, returns
  the aggregator's synthesis. Unresolvable proposers are skipped (logged); an
  unresolvable aggregator is a hard error. Resolution is a sync `prepare_mom`
  helper so no `self`/config borrow crosses the await (keeps the in-process
  `regent` tool path `Send`).
- `MomRunner::run` now builds owned proposer futures in a for-loop + `join_all`
  (concurrency bounded by `max_proposers`) instead of a lazy `buffered` stream —
  the lazy `.map` closure borrowed `&self` across the await and tripped the
  nested-async_trait `Send` HRTB.
- CLI `regent agents mom run|create|list|remove` (in-chat `/agents mom …`):
  `run` calls `mom.run`; `create/remove` edit `config.yaml`'s `mom` map (mirror
  `providers`/`tools`); `list` reads it. §H four-source sync updated (CAPABILITIES,
  regent_tool method list, help, router) — agent can run `mom.run` itself.
- Files: `regent-daemon` (`domain/config.rs` +group struct/test, `dispatcher/admin_ops.rs`
  +`mom_run`/`prepare_mom`, `dispatcher/mod.rs` route, `regent_tool.rs`, `tests/daemon_basics.rs`
  +1 test), `regent-agent` (`mom/mod.rs` run() refactor, `lib.rs` CAPABILITIES),
  `regent-cli` (new `agents/cli/momCommand.ts`, `router.ts`, `help.ts`).
- Verified: `cargo test -p regent-agent -p regent-daemon` green (mom 5/5, +1 dispatcher
  test); clippy clean; CLI `tsc` + `biome` clean.

## 2026-06-30 — feat(mom): Mixture-of-Models runner (§B.P1 core)

- `MomRunner` (regent-agent `application/mom/`): N **proposer** models answer a
  brief in parallel (advisory — no tools, no agent loop), an **aggregator** model
  synthesizes their answers into one. The Mixture-of-Agents technique (Together's
  paper; mirrors Hermes `moa_loop.py`) with *model-level* proposers — named MoM,
  not MoA, because the units are models, not full agents.
- Proposers run through the same bounded, order-preserving fan-out `delegate_task`
  uses (`futures::buffered`). A failing/empty proposer is **dropped, not fatal** —
  the aggregator synthesizes from survivors; zero survivors ⇒ aggregator answers
  the brief alone. `max_proposers` caps cost (default 3).
- Takes **pre-resolved** `ChatProvider`s (the daemon resolves `ModelRef`s through
  item A's registry), so `regent-agent` stays free of provider-config types — and
  each proposer can be a different model (the point of MoM).
- Files: `regent-agent/application/mom/mod.rs` (+exports). Pure `aggregator_brief`
  unit-tested; 3 scripted-provider tests (aggregator sees all proposals · failing
  proposer skipped · max_proposers caps). Surface (config + `mom.run` RPC + CLI) next.
- Verified: `cargo test -p regent-agent --lib mom` 5/5; clippy clean.

## 2026-06-30 — feat(providers): `regent providers` CLI + `providers.*` RPC (§H)

- Finishes item A's user-facing surface: `regent providers list | add | remove | test`
  (and `/providers` in chat). Per the §H no-drift rule, the command lands in all
  four sources at once — `commands.ts`, `router.ts`, `help.ts`, and the agent
  `CAPABILITIES` — plus the in-process `regent` tool's method list.
- `providers.list` (RPC) — configured providers with `key_present` (whether the
  `api_key_env` is set; never the key itself). `providers.test <name|provider/model>`
  (RPC) — resolves via the registry and sends a tiny live completion to confirm
  the key + endpoint work; returns `{ok, model, error?}`.
- `providers add/remove` edit `config.yaml`'s `providers` map directly (atomic
  tmp+rename), mirroring `tools enable/disable` — no mutation RPC; the daemon
  reloads config next run. `add` validates `--kind` against the ProviderKind set
  (actionable error, not a stack trace) and requires `--key-env` + `--models`.
- In-process parity: the agent can run `providers.list`/`providers.test` itself;
  `add/remove` are flagged as config-edit commands it hands to the user.
- Files: `regent-daemon` (`dispatcher/admin_ops.rs` +2 handlers, `dispatcher/mod.rs`
  routes, `regent_tool.rs` method list, `tests/daemon_basics.rs` +2 tests),
  `regent-agent/lib.rs` (CAPABILITIES), `regent-cli` (new `features/providers/cli/`,
  `commands.ts`, `router.ts`, `help.ts`).
- Verified: `cargo test -p regent-daemon -p regent-agent` green (+3 dispatcher tests);
  CLI `tsc --noEmit` + `biome check` clean + `bun test` 38/0.

## 2026-06-30 — feat(providers): per-agent model/provider at the board runner (§A.P2, ADR-026)

- Closes the documented gap (`board/runner.rs`: *"a `model` override is stored on
  the agent but applied at the provider layer — not here yet"*). A named agent
  with a `model` override now actually runs on that model's provider.
- `AgentTaskRunner` gains an optional `ProviderResolver` (`Fn(&str) -> Option<Arc<dyn ChatProvider>>`)
  via `with_resolver`; `resolve()` returns the per-agent provider. Absent/unresolved
  ⇒ the shared default provider — a task is never blocked on model config.
- The daemon builds the resolver over `ProviderRegistry` + `agents_defaults`
  (primary + fallback chain). `regent-agent` stays free of provider-config types
  (the resolver is an opaque closure) — clean dependency direction.
- Empty `providers` map ⇒ resolver no-ops ⇒ identical to today's behavior.
- Files: `regent-agent` (`board/runner.rs` +`with_resolver`/resolver field/2 new
  tests, `board/mod.rs`, `lib.rs` exports), `regent-daemon`
  (`board_dispatch.rs` builds the resolver, `bin/regent-daemon.rs` wires the registry).
- Verified: `cargo test --workspace` fully green; `cargo clippy` clean on the three
  touched crates; runner tests 5/5. (Pre-existing fmt/clippy debt in untouched
  `regent-cron`/`regent-tools` left alone — not part of this change.)

## 2026-06-30 — feat(providers): multi-provider registry + config + model.list merge (§A.P1, ADR-026)

- First atomic step of next-batch §A. **Additive only** — empty config = today's
  single-provider behavior; the prompt-cache freeze is untouched.
- `ModelRef { provider, model }` — new kernel value type (the only shared piece);
  provider-aware `"provider/model"` parsing lives in the registry, not the type.
- `config.providers` map (`name → {kind, base_url, api_key_env, models}`) +
  `agents_defaults {primary, fallbacks}`. `deny_unknown_fields` honored; one
  `api_key_env` serves every model in `models` (multi-model-per-key, §3).
- `ProviderRegistry` (in `regent-daemon`, reusing `make_provider_factory` +
  `FallbackChat`): resolves+memoizes `ModelRef → provider`, builds per-agent
  fallback chains, typed `RegistryError` (UnknownProvider/MissingKey). Keys read
  from env at resolve time, never stored.
- `model.list` merges configured providers' models as `"<provider>/<model>"`
  (sorted, stable) so the id round-trips through `model.set`.
- Files: `regent-kernel/types/model_ref.rs` (+exports), `regent-daemon/domain/config.rs`,
  `regent-daemon/application/provider_registry.rs` (new), `dispatcher/admin_ops.rs`,
  `infra/config_loader.rs` (incidental: collapsed two let-chains for clippy).
- Verified: `cargo test -p regent-kernel -p regent-daemon` (8 new tests green),
  `cargo clippy` clean. ADR-026. Per-agent wiring at the board runner is §A.P2 (next).

## 2026-06-30 — docs(proposal): full next-batch implementation plan

- Detailed, build-ready plan for the TO-ADD batch (plan-only, per the task):
  `docs/proposal/regent-next-batch-full-plan-v1.md`,
  companion to the overview (`regent-next-batch-v1.md`). Written through four
  lenses — **Rust-engineer** (types/traits/errors/validation gates), **RAG-architect**
  (skills-as-RAG + code-context retrieval with eval thresholds), **ML-pipeline**
  (evals/golden-sets, model tiering, reproducibility), **CLI-developer** (§H command
  surface, single-source-of-truth rule so help/`/`-menu/`CAPABILITIES`/in-process
  tool never drift).
- Covers: A multi-provider + per-agent model/fallback + multi-model-per-key ·
  B Mixture-of-Agents · C Hermes tools (vision→computer-use→file-ops→…) · D Hermes
  skills (ports + retrieval) · E code-context RAG · F `regent-code` crate · G
  real-time calls · plus a cross-cutting evals harness. Each phase is gated behind
  its own ADR (next free: ADR-026), additive-only, with tests in the same change.
  Nothing built yet — awaiting the user's open-decision answers.

## 2026-06-30 — fix(tools): play picks the *actual* song (rank top 5, prefer official)

- `play` took yt-dlp's #1 result blindly, which is often a lyric video, cover, or
  live cut — so it played the wrong thing. It now searches the top 5 and ranks
  them (`pick_best`): prefer the official upload (title "official", or a VEVO /
  "- Topic" / official channel) weighted by view count, and down-rank
  live/cover/lyric/remix/etc. cuts the user didn't ask for. If the query itself
  names a variant ("… live", "… acoustic"), only those are kept (intent beats
  popularity). Ranking is dynamic per request; unit tests use canned rows.
- Files: `regent-tools/infra/play.rs` (+ tests). Verified: `cargo test
  -p regent-tools play` 3/3, clippy clean. Needs a daemon rebuild to take effect.

## 2026-06-30 — feat(gateway): send_file for Messenger, Feishu, WeCom, Mattermost (Bug #3)

- Gateway file delivery (`send_file`) previously worked on only 5 platforms
  (telegram/discord/slack/whatsapp/wechat). Added `WebhookFileSender` for **four
  more** byte-uploadable platforms, each registered in `file_senders_from_env`
  (gated on the platform's outbound creds):
  - **Mattermost** — upload `/api/v4/files` → post with `file_ids`.
  - **Messenger** — multipart Send-API attachment (`filedata`) + caption follow-up.
  - **Feishu** — `im/v1/files` → `file` message (tenant token).
  - **WeCom** — `media/upload?type=file` → `file` message (access token + agentid).
- Not done by design (can't upload local bytes): **LINE / Twilio SMS** are
  URL-only (media must already be hosted), and **Teams / Google Chat** have no
  outbound credential in their adapters — these decline `send_file` as before.
- Files: `regent-gateway/infra/platforms/{mattermost,messenger,feishu,wecom}.rs`,
  `regent-daemon/infra/webhook.rs`. Verified: `cargo build -p regent-daemon` +
  `cargo clippy -p regent-gateway` clean (request-building only; no live creds to
  test against). Needs a daemon rebuild to take effect.

## 2026-06-30 — fix: play resolves yt-dlp off-PATH; CLI outlines preambles too

- **`play` fell back to a search** (and the agent did a slow web workaround → big
  delay) because yt-dlp is a pip user-install whose Scripts dir isn't on the
  daemon's PATH, and `py`/`python` pointed at an interpreter without the module.
  `play` now **discovers** `yt-dlp` in the common pip Scripts locations
  (`%LOCALAPPDATA%`/`%APPDATA%\Python\<tag>\Scripts\yt-dlp.exe`; `~/.local/bin`
  etc. elsewhere) and calls it by absolute path, so it resolves the canonical
  watch URL directly instead of searching.
- **Mid-turn preambles now get the box outline** too: every non-empty assistant
  message (preamble *and* final reply) is framed; the rendered-content guard
  still suppresses empty/think-only artifacts, so no empty boxes.
- Files: `regent-tools/infra/play.rs`,
  `regent-cli/.../components/TranscriptItem.tsx`. Verified: `cargo clippy
  -p regent-tools` clean, `tsc`/biome clean, `bun test` 38/38. **Rebuild the
  daemon + recompile the CLI** to take effect (close `regent` first — it locks
  both binaries).

## 2026-06-30 — fix(tools): the `play` tool can't hang the turn anymore

- "Pull up <song>" sometimes left Regent **stuck on "thinking…"**: `play` shells
  out to `yt-dlp` to resolve the top result, with **no timeout** — a stalled or
  throttled yt-dlp blocked the whole turn indefinitely.
- Fix: each resolve is capped (15s, `kill_on_drop`); on timeout we stop and fall
  back to opening a YouTube search instead of hanging, and a not-installed
  invocation still skips quickly to the next. Bounds the worst case to ~15s.
- Files: `regent-tools/infra/play.rs`. Verified: `cargo clippy -p regent-tools`
  clean. Needs a daemon rebuild to take effect.

## 2026-06-30 — fix(cli): show mid-turn preambles with a dim "✦ Regent" label

- After hiding empty boxes, mid-turn preambles (Regent's "on it, searching…"
  before a tool) rendered as bare, easy-to-miss text. They now show under a dim
  `✦ Regent` label (no box) so the acknowledgment is visible and attributed,
  while the final reply keeps its full box. Empty/think-only artifacts still
  render nothing.
- Files: `regent-cli/features/chat/presentation/components/TranscriptItem.tsx`.
  Verified: `tsc` clean, biome clean, `bun test` 38/38. (Recompile blocked while
  `regent` is running — close it, then `bun run compile`.)

## 2026-06-30 — fix(cli): no empty reply boxes; one frame per turn

- A reasoning/tool-using model (minimax-m3) emits brief mid-turn text before each
  tool call; when that's only a stray/partial `<think>` tag it strips to nothing,
  yet `TranscriptItem` guarded on the *raw* text — so it drew an **empty `✦ Regent`
  box**, and substantive preambles got their own boxes too (multiple frames/turn).
- Fix: decide emptiness from the *rendered* content (`splitThinking`) — no visible
  answer or thinking → render nothing. Assistant entries now carry a `final` flag
  (set on `message.complete`); only the final reply is framed, mid-turn preambles
  render plain (one box per turn, like Hermes). New reducer test.
- Files: `regent-cli` (`transcript.ts` + test, `TranscriptItem.tsx`). Verified:
  `tsc` clean, biome clean, `bun test` 38/38, binary recompiled.

## 2026-06-30 — fix(cli): long replies no longer double (live-region overflow)

- A long reply showed **twice**: the first copy cut off mid-box (no bottom
  border), the second complete. Cause: the live streaming region is redrawn in
  place by Ink; once it grew taller than the viewport, Ink couldn't erase it and
  spilled the partial render into scrollback, then the committed `<Static>` entry
  printed the full copy. Wrapping the live region in the full box made it taller
  and worse.
- Fix: the live streaming region now shows a **bounded tail** (last few lines,
  clamped to the viewport) under a plain `✦ Regent` header — no full box — so it
  can never overflow. The complete framed box still renders once the reply commits
  to `<Static>`. (Pairs with the earlier reducer-level dedup for revised answers.)
- Files: `regent-cli/features/chat/presentation/ChatView.tsx`. Verified: `tsc`
  clean, biome clean, `bun test` 37/37, CLI binary recompiled.

## 2026-06-30 — feat(cli): full Hermes-style reply box + status bar (model · context · time)

- **Full rounded box.** `AssistantFrame` now draws all four sides with rounded
  corners and the label set into the top border (`╭─ ✦ Regent ──╮ │…│ ╰──╯`), like
  the Hermes reply box, instead of open top/bottom lines (teal border, gold label).
- **Status bar.** The status line is now a Hermes-style meta bar: `✦ <model> ·
  <used>/<max> [████░░░░] NN% · NNs` with a live elapsed timer while busy, plus the
  spinner/approval/idle state. Token counts render compactly (16.1K/524.3K).
- **Usage plumbing.** New `Agent::context_usage()` (estimated context tokens +
  budget, via the same estimator compression uses); `SessionManager::run_turn`
  emits a `turn.usage` notification after each turn; the CLI reducer stores it
  (`contextTokens`/`maxContextTokens`/`model`) and the status bar renders it.
- Files: `regent-agent` (`application/agent/mod.rs`), `regent-daemon`
  (`session_manager/mod.rs`), `regent-cli` (`transcript.ts` + test, `StatusLine.tsx`,
  `AssistantFrame.tsx`, `ChatView.tsx`). Verified: `cargo build -p regent-daemon`
  green; `tsc` clean; biome clean; `bun test` 37/37; CLI binary recompiled.

## 2026-06-30 — fix(cli): doubled reply + show response frame while streaming

- **Doubled response.** When the model revised its answer across tool rounds
  (e.g. streamed a 4-reference answer, committed it via a tool call, then
  re-streamed a 5-reference version), the `message.complete` dedup only dropped
  the earlier copy if the final reply was an *exact* `startsWith` prefix — a
  reworded word mid-text broke that, so both copies showed. Dedup now also
  collapses on a long *shared* prefix (`supersedes`), keeping the user-boundary
  guard so a prior turn is never touched. New regression test.
- **Frame visibility.** The Hermes-style top/bottom lines were only on the
  committed entry; the live streaming region showed bare text. Wrapped the live
  region in `AssistantFrame` too, so the `── ✦ Regent ──` frame appears as the
  reply streams. (If you didn't see the frame at all: the CLI binary needed a
  recompile — `bun run compile`.)
- Files: `regent-cli` (`features/chat/domain/transcript.ts` + test,
  `features/chat/presentation/ChatView.tsx`). Verified: `tsc` clean, biome clean
  on changed files, `bun test` 36/36, `bun run compile` rebuilt `dist/regent-cli.exe`.

## 2026-06-30 — feat(tools): reveal downloaded/created files in the file manager (Bug #5)

- Whenever the agent **makes a new file**, it now pops the OS file manager with
  the file selected — Explorer (`/select`) on Windows, Finder (`open -R`) on
  macOS, the FreeDesktop "show items" (else `xdg-open` the folder) on Linux. New
  `infra/reveal.rs`; `write_file` calls it only for **new** files (not in-place
  edits), best-effort and fire-and-forget (never fails the write). Burst-throttled
  (≤1 window / 2s) so a multi-file generation doesn't spam windows; off with
  `REGENT_REVEAL_FILES=0`. `play` opens a stream URL (no file), so it's untouched.
- Files: `regent-tools` (`infra/reveal.rs` new, `infra/mod.rs`, `infra/files.rs`).
  Verified: `cargo test -p regent-tools` (reveal env-parse + files 4/4). Needs a
  daemon rebuild to take effect.

## 2026-06-30 — feat(cli): Hermes-style top/bottom lines on agent responses (Bug #4)

- Recreated how the Hermes CLI brackets replies — Rich `box.HORIZONTALS`: a
  left-aligned labelled top line + a plain bottom line, no side borders. New
  `AssistantFrame` wraps the committed assistant reply with `── ✦ Regent ───…`
  (gold label, teal rules, content indented) above and a teal rule below. Sized
  once at render (committed history doesn't reflow, per the TUI resize model).
  Skips the frame for empty replies.
- Files: `regent-cli` (`features/chat/presentation/components/AssistantFrame.tsx`
  new, `TranscriptItem.tsx`). Verified: `tsc --noEmit` clean; biome clean on the
  new/changed files; `bun test` 35/35.

## 2026-06-30 — fix(agent): complete command knowledge + don't-overdo restraint (Bug #2)

- **Drift.** `CAPABILITIES` (the prompt's command list) was missing the whole
  **voice** group — `voice` (local ASR/TTS setup/enable/status/models/test) and
  `call` (live voice call) — both real router commands, so Regent didn't know they
  exist. Added them.
- **Supported vs not.** With the new `regent` tool, "supported" now means
  tool-runnable (daemon-backed); the prompt lists the hand-off-only ones
  (gateway, setup, doctor, config set, keys via manage_keys, auth, security,
  debug, mcp, logs).
- **Restraint.** `BASE_PROMPT` now says to do exactly what's asked and no more —
  no scope expansion, no unrequested steps/files, no extra tools "to be thorough";
  simplest path that fully answers, deeper only when asked.
- Files: `regent-agent/lib.rs`. Verified: `cargo build -p regent-agent` green.
  (Per-subcommand exhaustive audit deferred — the `regent` tool's param errors
  self-correct details; the structural group drift is fixed.)

## 2026-06-30 — feat(agent): `regent` tool — run your own admin commands in-process

- **Bug #1 (capability).** Regent had tools for keys/persona/memory/kanban/skills
  but nothing for model/status/config/cron/voice/agents/insights — so to do those
  it shelled out to `regent …` and deadlocked (see the terminal short-circuit).
- **Fix.** New core **`regent` tool** (`method` + `params`) forwards straight to
  the daemon's own JSON-RPC dispatcher **in-process** — the SAME handlers the CLI
  drives, so no second daemon, no store deadlock, no command-mapping duplication.
  `SessionManager::run_admin_command` builds a throwaway dispatcher over a local
  channel (skips notification lines, 120s guard); turn/session-lifecycle methods
  (`prompt.submit`, `turn.interrupt`, …) are refused so the agent can't drive its
  own live turn. Installed via `install_admin` at the composition root (cron +
  config + speech wired in); absent in tests → tool simply isn't registered. The
  agent now self-runs everything daemon-backed (per the user's "Everything"
  scope); gateway/setup/doctor/keys/config-set/auth/etc. have no daemon method, so
  it hands those to the user. Prompt (`BASE_PROMPT`/`CAPABILITIES`) updated to point
  at the tool.
- Files: `regent-daemon` (`application/regent_tool.rs` new, `session_manager/{mod,build}.rs`,
  `bin/regent-daemon.rs`, `application/mod.rs`, `lib.rs`), `regent-agent/lib.rs`.
  Verified: `cargo build -p regent-daemon` green; `cargo test -p regent-daemon`
  (22/22, incl. new `run_admin_command_routes_and_refuses_lifecycle`); clippy clean
  on new code. Rebuild + restart the daemon to expose the tool.

## 2026-06-30 — fix(tools): terminal no longer deadlocks on the `regent` CLI (the "snag")

- **Bug #1 (symptom).** Asking Regent to run one of its own `regent <command>`s
  made the terminal "hit a snag": the agent IS the running daemon, and shelling
  out to `regent` boots a **second** daemon that deadlocks on the shared SQLite
  store → 60s timeout → the generic tool-failure message. The system prompt asked
  it not to, but nothing enforced it.
- **Fix.** The `terminal` tool now detects a `regent`/`regent.exe` invocation
  (first word of the command or of any `&&`/`||`/`|`/`;`/newline segment) and
  short-circuits with guidance — use your own tools, or hand the user the exact
  `regent <command>` — instead of spawning the deadlocking daemon. Same root cause
  as the voice-call "stuck request"; this is the enforcement half.
- Files: `regent-tools/infra/terminal.rs`. Verified: `cargo test -p regent-tools
  terminal` (5/5, incl. detector + short-circuit). Follow-up (gated): a `regent`
  tool that runs the safe admin commands **in-process** so Regent can actually do
  them (model/status/skills/agents/…), not just hand off.

## 2026-06-30 — fix(call): stream the agent reply over stdio — TTS on sentence 1, no pileup

- **>2s before Regent spoke + stuck requests.** The browser call routed agent
  turns through the daemon's **buffered** HTTP `/v1/chat`, so `web_call.py` got
  the whole reply as one string (`iter([agent])`) — the per-sentence TTS loop had
  nothing to stream until the entire agentic turn finished. And a barge-in/stop
  aborted only the *browser* fetch; the daemon kept generating the abandoned turn,
  so the next turn queued behind it (the "stuck" requests).
- **Fix (one file, no daemon rebuild):** talk to the daemon over its own
  newline-delimited **JSON-RPC 2.0 stdio** transport (the same one the CLI uses).
  `prompt.submit` streams `message.delta` token-by-token, so TTS starts on
  sentence 1 while the model is still writing. Each new utterance first sends
  `turn.interrupt` (latest-wins), so an abandoned turn is cancelled instead of
  blocking the next one. Falls back to the plain streaming completion
  (`_brain_stream`) when the daemon/model isn't available. Removed the dead HTTP
  client (`_agent_reply`/`_ensure_agent`) + the now-unused `secrets`/`_clean_reply`.
- Files: `python-voice-server/web_call.py`. Verified: `python web_call.py`
  self-check (JSON-RPC line router) green; `ast.parse` clean; no stale refs;
  `warm_agent`/`register_call_routes` surface unchanged. Restart the speech server
  to pick it up. Note: the daemon binary is reused as-is (no Rust change).

## 2026-06-25 — feat(tools): `play` — actually plays a song (not just a search)

- Asking the voice (or CLI) to "play <song>" opened a YouTube **search** page,
  which doesn't play. New core tool **`play`**: resolves the top result with
  yt-dlp and opens the **watch** URL, which plays. Tries `yt-dlp` then
  `python -m yt_dlp` (works without yt-dlp on PATH); falls back to a search if it
  can't resolve. Needs `pip install yt-dlp`. Files: `regent-tools/infra/play.rs`
  (+ registry/mod). Verified: resolves `AC/DC Thunderstruck → watch?v=v2AC41dglnM`,
  daemon builds. Restart so the voice daemon picks up the new tool.

## 2026-06-25 — feat(call): voice can run tool actions; barge-in; no emoji/think aloud

- **Voice tool actions work now.** `control_app`/`terminal` (open an app, run a
  command) are always approval-gated, but the voice/HTTP surface has no way to tap
  "approve" — so it denied. New `AllowAll` approver + `REGENT_AUTO_APPROVE=1`
  (set by the speech server for its dedicated voice daemon; opt out with
  `REGENT_VOICE_AUTO_APPROVE=0`): the spoken command is the consent, so the agent
  can actually "pull up Chrome". Files: `regent-tools` (contracts/lib),
  `regent-daemon/session_manager` (env-gated `approval_handler`), `web_call.py`.
- **Barge-in.** Speaking while Regent talks now cancels the turn (abort the stream
  + stop playback) and starts listening — it no longer talks over you. Echo
  cancellation keeps Regent's own voice out of the detector. `hooks/useCall.ts`.
- **No emoji / `<think>` read aloud.** `_speakable()` strips emoji and reasoning
  blocks from the text before TTS (both brain paths). `web_call.py`.
- Verified: daemon builds + config tests pass, py_compile + web tsc clean, emoji
  strip unit-checked. Restart the speech server to pick up the server side.

## 2026-06-25 — fix(call): make the agent brain actually get used (was silently falling back)

- The call could open apps in `regent chat` but not on the voice call — because the
  voice was **silently falling back to the plain completion brain** (no tools) when
  the agent daemon wasn't up. Now the agent is **warmed at startup** and the console
  states the status up front: `✓ agent brain ready` (voice runs the full agent —
  tools/memory, same as `regent chat`) or `⚠ agent voice off (<reason>)` so the
  fallback is never silent. The unavailable decision is cached (no per-turn spam).
- **Strip `<think>…</think>`** from replies so reasoning models' scratchpad is never
  read aloud. Files: `web_call.py`, `python_server.py`. Restart the speech server to
  pick it up.

## 2026-06-25 — feat(call): agentic voice — the call runs the full agent (tools/memory)

- **The call brain can now be the real Regent agent** (tools, memory, persona),
  not just a chat completion — so "create a kanban task", "what's on my board?",
  "open/download X" actually run, like the CLI. The speech server spawns a
  `regent-daemon` with its HTTP listener enabled (loopback + a random bearer
  token), holds it alive, and POSTs each turn to `/v1/chat` with a persisted
  session; it falls back to the plain completion when no daemon/model is available
  (`REGENT_VOICE_AGENT=0` opts out). The reply still streams to Kokoro per sentence.
  See ADR-025.
- **`REGENT_HTTP_ENABLED/BIND/TOKEN` env overrides** in the daemon config loader so
  `/v1/chat` can be enabled without editing `config.yaml` (loopback + token only).
  `regent voice serve` now passes the profile's `REGENT_HOME` so the agent uses the
  right memory/persona/sessions. Files: `regent-daemon/infra/config_loader.rs`,
  `web_call.py`, `voice/cli/voiceServe.ts`.
- Verified: daemon enables HTTP via env, `/v1/chat` runs a full agent turn (401
  without token; ran the agent with token), 10 config tests pass, CLI + py_compile
  clean. The live tool-loop needs your model key — test with `regent call`.

## 2026-06-25 — fix(call): latency no longer grows as the conversation goes on

- Measured the warm server over 15 sequential turns: **dead flat** (2.43 s →
  2.61 s). So the "gets slower as it grows" was **client-side accumulation**, two
  causes: (1) finished TTS `AudioBufferSourceNode`s were never disconnected, so the
  Web Audio graph grew every turn; (2) the server streamed a `reply` transcript
  update **per token** (~160 re-renders/turn), loading the main thread where the
  (deprecated, main-thread) ScriptProcessor VAD runs — that degrades turn detection
  the longer the call runs. Fixes: `src.disconnect()` on playback end
  (`hooks/useCall.ts`); send `reply` **per sentence**, not per token
  (`web_call.py`). Restart the speech server to pick up the server side.

## 2026-06-25 — feat(call): one-command launch + much lower latency

- **`regent call` is now one command.** It auto-starts the local speech backend
  (detached + reused — no separate `regent voice serve`), **waits for the models to
  warm**, launches the Next UI, and **opens the browser** when it's ready. The cold
  first turn (15–25 s while models load on demand — the real cause of the "5–12 s
  latency") is gone: by the time the page opens, ASR+TTS are warm. Files:
  `call/cli/callServe.ts` (+ `callCommand.ts`), `voice/cli/voiceServe.ts`
  (`speechServerUp`/`speechServerWarm`/`startSpeechServerDetached`),
  `python_server.py` (`/health` now reports `warm`).
- **Streaming brain + sentence-streamed Kokoro TTS.** The turn was: full LLM
  completion → synth whole reply → play. Now the reply **streams**, and each
  sentence is synthesized + sent as it completes, so the voice starts on sentence 1
  while the model writes the rest (Kokoro is ~3× realtime, so chunks stay ahead →
  smooth). Reply tokens capped at 160. Measured warm: ASR ~0.5 s, first audio
  ~1.1 s, full turn ~2.4 s (echo brain; + the model's time-to-first-token live).
  File: `web_call.py` (`_brain_stream`). `[turn]` log now shows `brain_ttft` +
  `first_audio`.

## 2026-06-24 — feat(web): Jarvis call works locally (no LiveKit needed)

- **The Jarvis call UI now does a real call against the local speech server.**
  Before, without a reachable LiveKit room it was a dead-end "local preview only"
  (mic-reactive visualizer, no conversation). `useCall` now falls back to a
  **turn-based local call**: VAD on the mic → POST `/call/turn` on the Python
  server (faster-whisper + Kokoro) → play the streamed reply through the same
  analyser, so the ring reacts to Regent too. LiveKit is still used first when it's
  configured *and* reachable. File: `hooks/useCall.ts`.
- **Live transcript** (what you said + Regent's reply) shown under the ring; new
  `thinking` phase. `components/CallStage.tsx`.
- **`/call` route added** — it 404'd before (the UI is at `/`); now both work,
  matching the URL other surfaces print. `app/call/page.tsx`.
- **CORS** on the Python server so the Next app (`:3000`) can POST to it (`:8000`).
  `python_server.py`. Verified: web `tsc` clean, `py_compile` clean.
  Run both: `regent voice serve` + `regent call serve`, open `http://localhost:3000`.

## 2026-06-24 — fix(cli): `regent voice serve` works from any directory

- It resolved `python-voice-server/python_server.py` as a **cwd-relative** path, so
  it only worked from the repo root (`✗ can't find …` everywhere else). Now it walks
  up from `REGENT_REPO_DIR` / cwd / the binary's dir / the source dir to find the
  repo root (mirrors `callServe`/`findWebDir` and the daemon's locate), and launches
  the server with `cwd = root` so the default `tts-asr-local-models` path still
  resolves. Verified starting from `src/regent-web`. File: `voiceServe.ts`.

## 2026-06-24 — feat(voice): Kokoro-82M TTS (more natural, still real-time)

- **TTS default is now Kokoro-82M** (Piper kept as `REGENT_TTS_ENGINE=piper`).
  Measured on CPU: ~0.65 s synth for a typical reply (~0.4× realtime), 24 kHz —
  much more natural than Piper (~0.1 s but robotic). Per turn ≈ 1.5–2.5 s. Added a
  `_KokoroTTS` adapter (same `.generate_custom_voice()` shape, so the endpoints and
  call streaming are untouched) and `_ensure_kokoro_model()` (downloads the ~340 MB
  model once on first run). `REGENT_KOKORO_VOICE` picks the voice (default
  `af_heart`). `voice serve` now installs/checks `kokoro-onnx`. Files:
  `python_server.py`, `README.md`, `voiceServe.ts`. Verified: synth 0.65 s, 24 kHz.

## 2026-06-24 — perf(voice): real-time speech engine (faster-whisper + Piper)

- **The local voice stack is now real-time.** Measured on an RTX 4060 Laptop, the
  Qwen3-1.7B pair was **~70 s/turn** — both bf16 models are ~8.3 GB and don't fit in
  8 GB VRAM together (CUDA pages to host RAM → thrash), and even TTS-alone-on-GPU
  was ~10 s; ASR fell to CPU at ~58 s. Swapped the engine behind the **same
  endpoints**: **faster-whisper** (CTranslate2 int8) for ASR — **0.2–0.6 s** on the
  GPU — and **Piper** (ONNX) for TTS — **~0.1 s** on CPU. Per turn ≈ **1–2 s**
  (+ the brain LLM). This backend also serves the native `regent call` (its local
  provider POSTs to `/v1/audio/*`).
- **How:** `python_server.py` wraps both engines in adapters preserving the
  `.transcribe()` / `.generate_custom_voice()` interface, so the endpoints, the
  `/call` NDJSON streaming, and `web_call.py` are unchanged. Piper voice
  auto-downloads on first run. `regent voice serve` now checks for
  `faster-whisper`/`piper`/`soundfile` and installs them in one step. Verified
  end-to-end: transcribe 0.37 s, synth 0.07–0.10 s.
- Files: `python-voice-server/python_server.py`, `README.md`,
  `regent-cli/.../voice/cli/voiceServe.ts`. (Also installed the CUDA torch build —
  `2.10.0+cu128` — so the GPU is actually used; the CPU-only torch was the original
  "super latency".)

## 2026-06-24 — feat: real-time calls — LiveKit-Rust transport + a Next.js "Jarvis" call UI

Goal: replace the Python *live-call* path with **LiveKit (Rust)** and ship a
**Next.js** frontend for live calls — a Regent-branded "Jarvis" UI with a
braille-dot voice animation. Lands ADR-021 R2 ("LiveKit + web client"); see
[ADR-024](../adr/ADR-024-livekit-rust-transport-and-nextjs-call-frontend.md). The
turn-based `python-voice-server` is untouched (different purpose).

- **feat(web): the Jarvis live-call frontend** (`src/regent-web`, new). Next.js 16 /
  React 19, **Tailwind v4 · three.js (R3F) · React Spring · GSAP** (required stack).
  A glowing teal Regent core ring (three.js) + a **braille-style dot voice
  visualizer** (canvas, audio-reactive) over a HUD gridline backdrop. `livekit-client`
  joins the room + publishes the mic; a server-side token route (`livekit-server-sdk`)
  signs join JWTs from env (self-host **or** LiveKit Cloud). **Always-on**: the call
  auto-starts on load (no button); no LiveKit configured ⇒ graceful local-mic preview.
  Files: `app/`, `components/{CallStage,JarvisRing,BrailleVoiceViz}.tsx`,
  `hooks/useCall.ts`, `app/api/token/route.ts`, configs.
- **feat(realtime): LiveKit/WebRTC transport** (`regent-realtime`). A transport that
  joins a room as the agent, streams the caller's audio into the engine, and
  publishes the engine's audio out (24 kHz mono). **Optional, gated behind the
  `livekit` feature** (native libwebrtc) so the default workspace build is unaffected.
  Files: `src/crates/regent-realtime/{Cargo.toml,src/lib.rs,src/livekit_transport.rs}`.
- **feat(cli): `regent call serve`** — one command: installs web deps on first run,
  seeds `.env.local`, prints the LiveKit/agent bring-up, launches the UI. Files:
  `src/regent-cli/src/features/call/`, `app/cli/{router,help}.ts`, `app/config/commands.ts`.

Verified: web `bun run build` green (`/`, `/api/token`); default `cargo build
--workspace` green; `cargo build/clippy -p regent-realtime --features livekit` green
(**native libwebrtc compiled on Windows**) + 8 engine tests; CLI `tsc` + `biome` clean,
35 tests pass. Live verified the UI in-browser (ring + braille viz react to the mic).
Not done: wiring the transport to a provider in a runnable agent binary (needs a
LiveKit server + Realtime key) — next phase.

## 2026-06-24 — feat(gateway): file-send on webhook platforms (WhatsApp, Slack, WeChat)

Goal: let the agent send files on the webhook platforms (Slack/WhatsApp/Google
Chat/WeChat/Line). Found that webhook platforms had **no agent→platform outbound
path at all** — the daemon's keyed sessions delivered via `NotificationDelivery`
(CLI notifications), so `send_file`/`send_message` never reached the platform.
Built the path, then per-platform uploaders on the same seam:

- **feat: `WebhookFileSender` trait** (gateway). New async trait, separate from the
  pure/sync `WebhookAdapter` so the other adapters are untouched. Files:
  `domain/contracts.rs`, `lib.rs`.
- **feat: per-conversation platform delivery** (daemon). `PlatformDelivery` resolver
  + `WebhookPlatformDelivery`/`WebhookDelivery` sink: a keyed session
  (`platform:chat_id`) now routes the agent's `send_message` **and** `send_file`
  back to the platform's API (replies still go via the webhook handler; local CLI
  sessions unchanged — same `NotificationDelivery`, no file tool). Threaded the
  conversation key through `create/resume_session` (additive `_keyed` variants; no
  `SessionManager::new` signature change). Files: `domain/contracts.rs`,
  `application/session_manager/{mod,build}.rs`, `infra/webhook.rs`,
  `application/http_serve.rs`.
- **feat: uploaders.** WhatsApp (Cloud-API 2-step `/media` → send by id),
  Slack (post-`files.upload` 3-step: getUploadURL → PUT → completeUpload), WeChat
  (temp-media upload → Customer Service `media_id`; image/voice/video only —
  the OA API has no generic document type; caption rides as a preceding text).
  All request/response shapes are pure, unit-tested helpers; only the HTTP calls
  use the injected client. Files: `infra/platforms/{whatsapp,slack,wechat}.rs`.

**Blocked (architectural, not done):**
- **Google Chat** — bot replies *synchronously* in the HTTP response (`SendAuth::None`,
  no outbound token). File upload needs a **service-account OAuth credential + the
  Chat REST API**, which the adapter doesn't carry. Needs new creds + a Chat client.
- **Line** — media messages are **URL-only** (`originalContentUrl`); Line has **no
  file-upload API**, so a local file needs public hosting first (no media-host yet).

Verified: `cargo test -p regent-gateway --lib` (89 pass, +6 new) and `-p
regent-daemon --lib` (33 pass, +2 new) green; `cargo clippy` clean across all
crates. The `daemon_basics` integration binary couldn't relink (a running
`regent-daemon.exe` holds the file) — code compiles; rerun after stopping the
daemon.

## 2026-06-24 — fix(voice): smooth speech (revert per-sentence TTS) + per-turn timing

- **fix: choppy/garbled real-time speech.** Per-sentence streamed TTS synthesized
  each sentence as a separate call and played them as they arrived — but on CPU
  synthesis is **slower than playback**, so multi-second gaps opened between
  sentence chunks (and `Wait... really?` over-split into robotic fragments). Now
  the **whole reply is synthesized in one call** → one smooth utterance with
  natural prosody. The instant `heard`/`reply` text streaming, off-event-loop
  generator, and warm-up all stay. File: `web_call.py`.
- **instrument: per-turn latency log.** Each turn prints
  `[turn] asr=… brain=… tts=… total=… (device)` and sends a trailing `timing`
  NDJSON line — so the real bottleneck is measured, not guessed. (Expectation on
  CPU: TTS dominates → the fix is GPU, see the README + `voice-onnx-feasibility.md`.)

## 2026-06-24 — perf(voice): sentence-streamed TTS (voice starts after sentence 1)

- **perf: `/call/turn` streams.** It was serial — ASR → brain → synthesize the
  **whole** reply → return one audio blob; nothing played until the entire reply
  was synthesized. Now it returns an **NDJSON stream**: `heard` (instant
  transcription), then `reply` text, then **one audio chunk per sentence**, so the
  voice starts after sentence 1 while the rest synthesizes. The generator is sync,
  so Starlette runs ASR/brain/TTS off the event loop (it blocked it before).
  Files: `web_call.py` (+ the standalone `ui/call.html` and the inline fallback —
  client now reads the stream and plays chunks through a queue).
- Verified: `py_compile` clean; `node --check` passes on both pages' JS; the
  sentence splitter unit-checked. The full audio path needs the models running —
  test live with `regent voice serve` → `/call`.

- **perf: background model warm-up.** ASR+TTS lazy-loaded on the first call — a
  10–30 s cold-load cliff on turn one. The server now warms both in a background
  thread at startup (server stays instantly reachable), so the first real call
  skips the load. Added double-checked locking to the loaders so warm-up + a racing
  first request can't double-load multi-GB models. File: `python_server.py`.
- **docs: GPU is the real latency fix.** New `python-voice-server/README.md` — the
  one-command CUDA torch install for the RTX (the server already auto-detects
  `device=cuda:0`), env vars, and the CPU latency notes.
- **docs: Rust/ONNX rewrite assessed — not worth it for speed.** New
  `docs/voice-onnx-feasibility.md`. Evidence: `Qwen3ASRModel`/`Qwen3TTSModel` are
  custom inference wrappers (not `transformers.PreTrainedModel`), `optimum` can't
  export them, and they use bespoke autoregressive decode + a codec/vocoder. The
  bottleneck is 1.7B model compute, not the host language. Recommendation: GPU
  first; int8 quantization (in PyTorch, no export) as the CPU lever.

- **rename:** `scripts/` → `python-voice-server/` (the folder is only the voice
  server); `local_speech_server.py` → `python_server.py`; `static/` → `ui/`.
  `regent voice serve` points at `python-voice-server/python_server.py` (rebuild
  the CLI — the old binary's "can't find …" is from the pre-rename build).
- **fix: the polished call page is now actually served.** `web_call.py` served its
  inline `CALL_HTML`, so edits to the standalone page never showed. `/` and `/call`
  now read `ui/index.html` / `ui/call.html` (inline strings kept as a fallback).
- **fix: call page status never updated.** `state()` wrote to `status.textContent`,
  but bare `status` is `window.status` (a string), not the `#stat` node — a silent
  no-op that made the call look dead. Now references the element.
- **feat: extracted CSS + brand theme.** Styles moved out of the HTML into
  `ui/style.css`; a new `GET /ui/{path}` route serves it + the font (path-traversal
  guarded). Theme is the Regent brand — teal `#00A19B`, cream `#E4DDD3` — with the
  **Kontes compressed-bold** wordmark font bundled at `ui/fonts/` (⚠ personal-use
  licence, see `ui/fonts/LICENSE-kontes.txt` — not for commercial distribution).
- **feat: polished landing.** New `ui/index.html` — ready pill, call CTA, try-TTS
  card. Verified serving via FastAPI TestClient (index, call, `style.css`→text/css,
  font→font/ttf, traversal→404). Files: `python-voice-server/` + `voiceServe.ts`.

## 2026-06-23 — feat(agents): persistent named agents + board execution

- **feat: named-agent registry + CLI** (issue #3). A named agent is a reusable
  definition — name, role, system prompt, optional model + tool allow-list — in a
  new additive `agents` table. Manage with `regent agents list|create|show|edit|
  remove` (width-aware table). Regent's CAPABILITIES + `/agents` slash menu now
  list it. See ADR-023.
- **feat: board runs tasks as the assigned agent.** `kanban assign <task> <agent>`
  now sets the assignee but leaves the task **queued** (`todo`) — `assign_task`,
  not a claim. The board dispatcher claims it (preserving the assignee via
  `COALESCE`) and the runner resolves assignee → that agent's **system prompt** +
  **tool allow-list** (`ToolCatalog::restrict_to`); an unknown assignee falls back
  to the default worker. `model` override is stored, not yet applied at the board
  layer.
- **behavior change:** `kanban assign` no longer auto-moves a task to
  `in_progress` (use `kanban start`). Separates ownership from progress.
- Files: `regent-store` (agents.rs, kanban.rs, entities/schema/lib),
  `regent-tools/catalog.rs`, `regent-agent/board/runner.rs` (+3 tests),
  `regent-daemon` (dispatcher/queries), `regent-cli` (agents + kanban). ADR-023.

## 2026-06-23 — perf(chat): coalesce streaming re-renders (scroll jank)

- **perf: stream deltas flush at ~20fps, not per-token** (issue #5). The chat
  transcript is in Ink `<Static>` (native scrollback), but the live region was
  redrawn on every `message.delta` — per-token redraws thrash the terminal (CPU +
  jank, and you can't stay scrolled up while it's redrawing). `useChat` now buffers
  delta text and flushes on a 50 ms timer; every non-delta event flushes first so
  ordering is preserved. Concatenated deltas reduce to the same state, so the text
  is identical — just fewer frames. File: `features/chat/presentation/useChat.ts`.
  NOTE: this targets the interactive chat's redraw thrash; a one-shot download's
  stderr spinner is a separate surface — see the report for what wasn't reproduced.

## 2026-06-23 — feat(persona): structured user profile + memory routing

- **feat: the `about` profile is now five facets** — identity · preferences · habits
  · constraints · goals (issue #6). Stored as `about.<facet>` persona rows (the
  `persona` table is already KV — no schema change); `persona_block()` renders each
  non-empty facet as a `### Heading`. The bare `about` key stays a back-compat
  catch-all. See ADR-022.
- **feat: CLI CRUD per facet.** `regent about <facet> <show|set|add|edit|clear>` —
  `set` replaces, `add` appends a line, `edit` opens the editor on that facet,
  `clear` empties it. `regent about` shows the whole profile; unknown facets error.
- **feat: memory routing made explicit.** `update_persona` gained a `section` arg
  (target `user`); its description now states what belongs where so the agent stops
  bloating the profile: **profile → the 5 facets (durable only); world/work facts →
  `memory`; what happened → session history; how-to → skills; future intents → cron.**
  This maps the proposal's 7 memory types (§5.3) to the existing subsystems rather
  than duplicating them. Files: `regent-store` (persona.rs, lib.rs),
  `regent-tools/persona_tool.rs`, `regent-daemon` (admin_ops.rs),
  `regent-cli/.../persona/cli/personaCommand.ts`; +3 Rust tests.

## 2026-06-23 — feat(cli): width-aware box tables (kanban · cron)

- **feat: `shared/ui/table.ts`.** A reusable terminal-width-aware box table.
  Columns size to their content; one `flex` column absorbs the leftover width and
  truncates with `…`, so the table never overflows and **re-fits when the terminal
  is resized** (issue #4: "not resolution dynamic"). Cells are sized on their
  *visible* width (ANSI-stripped) then painted, so colour can't break alignment.
  Unit-tested: equal row widths, narrow-terminal truncation, painted-cell
  alignment.
- **feat: kanban · cron · sessions now render real tables** (issues #2, #4).
  `kanban list`, `cron list`, and `sessions list` replaced their hand-rolled
  `padEnd` output with `renderTable` (rounded box, coloured STATUS/STATE). Fixes a
  latent bug where the padded status string never matched the colour map, so
  kanban status was always uncoloured. The flat name+description lists (tools,
  model, skills, memory) are intentionally left as lists — boxing them would be
  heavier than the data warrants. Files: `shared/ui/table.ts` (+ test),
  `features/kanban/cli/kanbanCommand.ts`, `features/cron/cli/cronCommand.ts`,
  `features/sessions/cli/sessionsCommand.ts`.

## 2026-06-23 — fix(cli): cron/daemon commands could hang forever

- **fix: bounded daemon shutdown (the `regent cron …` hang).** Every one-shot
  command spawns its own `regent-daemon` and closed it by sending stdin EOF and
  waiting for `exit` — with **no timeout**. A daemon slow or stuck on boot (first-run
  Windows Defender scan of the freshly-built 60 MB exe, a store-lock, a deadlock)
  meant `close()` never resolved and the CLI hung until an external 60 s SIGKILL,
  silently. `connectDaemon` now force-kills the child after a 2 s grace window, so
  the CLI always exits. Verified against a stub daemon that never responds: prints
  `daemon health check failed` and exits (was: infinite hang). Files:
  `daemon/spawn.ts`.
- **fix: `regent <command> --help` no longer spawns the daemon.** `cron --help`
  fell through to the live `cron.list` path, so it paid the daemon-spawn cost and
  hung alongside it. `--help`/`-h` after any command now prints that command's
  one-line usage locally and exits. Files: `app/cli/router.ts`, `app/cli/help.ts`.

## 2026-06-23 — feat(voice): local Qwen3 speech works · `voice serve` · realtime engine

- **feat: local voice works end-to-end.** `scripts/local_speech_server.py` now runs
  real Qwen3 inference (`qwen_asr` / `qwen_tts`) behind the OpenAI-compatible
  `/v1/audio/*` endpoints — verified producing WAV audio on CPU (speaker `Ryan`,
  English; both configurable via `REGENT_SPEECH_SPEAKER`/`_LANG`/`_DEVICE`). It
  serves a small status + try-TTS page at `/`. Forces UTF-8 stdout so Windows
  cp1252 redirects don't crash it.
- **feat: `regent voice serve`.** One command for the local server: finds Python,
  checks the deps, prints the 2-step install if missing (qwen-asr/qwen-tts pin
  conflicting transformers builds), else launches it. No more manual `python …`.
- **feat: realtime call engine (R0).** New `regent-realtime` crate — a
  transport-agnostic relay (`run_call`) between a call transport and a
  speech-to-speech provider, with tool-call bridging; tests green. See ADR-021.
- **feat: `gateway setup <platform>`.** telegram/discord/whatsapp/slack subcommands
  (bare token stays Telegram). Discord-first realtime calls in progress.

## 2026-06-23 — fix(cli): input wrap · persona edit · voice setup UX · local weights · security

- **fix: multi-line input.** The chat input was a flex row of separate `<Text>`
  spans, so a wrapped line stranded the cursor on row 1. It's now one wrapping
  `<Text>` (caret nested) — long input flows and the cursor tracks across the wrap.
- **fix: persona edit lost your changes.** `regent soul|about edit` shelled out to
  notepad on a temp file; in chat the 30s command timeout killed it (and notepad
  can return before you save), so edits vanished. Now editing is **direct in the
  CLI**: `set "<text>"`, interactive multi-line `edit` (TTY-only), and `clear` —
  no external editor.
- **fix: `voice setup` in chat.** Running `/voice setup` printed a menu it couldn't
  read (subprocess, no TTY) — your keypress went to the chat. It now detects no
  terminal and tells you to run it in a shell or pass `--provider`/`--key`.
- **feat: animated download.** `voice setup`/`enable` show a braille spinner while
  models download (silent when piped). Byte-% progress bar is a follow-up.
- **feat: local weights dir.** ASR/TTS weights default to `./tts-asr-local-models`
  (gitignored, never committed); Qwen3-ASR-1.7B / Qwen3-TTS-1.7B staged there.
- **security: speech key exfiltration.** The speech HTTP executor (daemon + gateway)
  now refuses to send the API key unless the URL is HTTPS or loopback — a plaintext
  or attacker-set `base_url` can't leak the bearer key. Tested.
- **agent behavior.** The system prompt now tells the agent to **trust the exact
  model IDs the user gives** (never claim a current model "doesn't exist") and to
  **never shell out to the `regent` CLI on itself** (that recursion deadlocked).
- **docs.** Corrected: Qwen3-ASR/TTS-1.7B are real open-weight models (run via vLLM,
  which downloads + serves them; Regent points at the server). Dev setup guide.

## 2026-06-23 — feat(voice): turn-based Telegram voice + speech stack · `/` command menu · dev docs

- **Speech stack (`regent-speech`), disabled by default.** Kernel `AsrProvider`/
  `TtsProvider` contracts (with `transcribe_file` for passing encoded audio
  straight to a Whisper-style endpoint — no PCM/ffmpeg); an OpenAI-compatible
  HTTP backend (one adapter, many base URLs — local/groq/openai/dashscope);
  built-ins-always-win registry, VAD, hallucination filter, WAV, model manager.
  `SpeechConfig` in the daemon (off by default; defaults **qwen3-asr-1.7b /
  qwen3-tts-1.7b**; per-model `weights`). Daemon RPC `voice.status` /
  `voice.models` / `voice.ensure_models` / `voice.test`; CLI `regent voice
  setup|enable|disable|status|models` with **download-on-enable**.
- **Turn-based voice on Telegram (V1).** A voice note is downloaded via `getFile`
  (20 MB cap) and transcribed into a normal text turn; if the chat last spoke, the
  reply is synthesized to Opus and sent back with `sendVoice` (graceful text
  fallback). Self-contained in the Telegram adapter — `MessageEvent` and the
  runner stay text-only. Opt-in via `REGENT_SPEECH_BASE_URL` (+ key) on the
  gateway; the adapter is split into `telegram.rs` / `telegram/voice.rs` /
  `telegram/wire.rs` (each ≤ 200 lines).
- **Security on the weight downloader.** `ModelManager` rejects path-traversal in
  model `id`/file `name` before any write; weight URLs must be HTTPS (loopback
  exempt) with an 8 GiB size cap.
- **`/` command autocomplete menu (Claude-Code-style).** Typing `/` in chat opens
  a filtered, keyboard-navigable picker (↑↓ select · ⇥ complete · ↵ run · esc
  dismiss) with command descriptions; `voice` added to the Commands list.
- **Developer setup docs.** New [`docs/development/`](../development/README.md):
  building the Rust core (cargo), the TypeScript CLI (bun), and how voice/API
  calls are configured and made — including the fix for "regent-daemon not found"
  (`cargo build -p regent-daemon`).
- **Design docs.** Proposal + phased plan + ADRs 016–020 for voice/video calls
  and real-time vision (turn-based first, real-time later; Regent-downloaded
  weights on enable; vision routing; call model tiering).

## 2026-06-22 — feat(cli): surface working backend subcommands (kanban start/review + help)

- **`kanban start` / `kanban review`.** The board's status flow is
  `todo → in_progress → in_review → done` (with `blocked` reachable from anywhere) — the
  columns the agent's own kanban tool already drives. The daemon's `kanban.set_status`
  accepts any of them and `set_task_status` writes unconditionally, but the CLI only exposed
  `block`/`unblock`/`complete`. Added the two missing column moves — `kanban start <id>`
  (→ `in_progress`) and `kanban review <id>` (→ `in_review`) — reusing the existing
  `setStatus` helper (a constant pass-through to the already-tested RPC; no backend change).
- **`regent help` now lists the working subcommands it had been hiding.** The one-liners for
  `cron` (now shows `pause · resume · run · edit`, shipped 2026-06-18) and `memory`
  (`list · pin · unpin · forget`, same) understated commands that already work; `kanban`
  gains `start · review`. Pure help-text — these subcommands were callable already, just
  undocumented in the CLI surface.

**Verified:** `tsc --noEmit` clean · `biome check` clean · `bun test` 30/30 green. No live
daemon smoke (no prebuilt binary; avoided a `cargo build` that would collide with a
concurrent voice-stack session). **Not touched:** the `voice` subsystem — another session is
actively building it; the one remaining unwired daemon method (`voice.test`) is theirs.

## 2026-06-22 — docs: plan for voice/video calls + real-time vision

- **Proposal + phased plan for voice/video calls and real-time vision.** Full design
  in `docs/proposal/realtime-av-vision-v1.md` with
  an atomic-change sequence in
  `docs/realtime-av-implementation-plan.md`. Key
  decisions: (1) **turn-based first, real-time later** — voice *messages* ride the
  Telegram Bot API today (the `twilio_voice` turn shape); true duplex calls are isolated
  in a later `regent-realtime` crate (WebRTC, then Telegram MTProto). (2) A **pluggable
  speech stack** (`regent-speech`) with `AsrProvider`/`TtsProvider` kernel traits and a
  built-ins-always-win registry (Hermes parity), **disabled by default**, enabled by one
  command `regent voice setup` that downloads models with progress (the explicit form of
  `regent-embed`'s auto-download). Defaults: **Qwen3-ASR + Qwen3-TTS**, swappable to any
  model via config. (3) **Vision routing** ported from Hermes (`text` mode first, native
  multimodal later). (4) **Call model tiering** — a fast model (e.g. Gemini 3.1 Flash
  Lite) answers quick spoken turns, escalating to the main model for thinking. Media
  flows through an **additive** `MessageEvent.attachments` envelope (text path
  unchanged). Revised after a deeper read of Hermes's actual implementation, which added:
  a second **local CLI push-to-talk** surface (daemon mic/speaker via `cpal`, `/voice`),
  a richer provider contract (`is_available`/`list_models`/`setup_schema`/streaming/
  `voice_compatible`), **`command`-type providers** (wrap any CLI via a shell template),
  and a robustness layer (Whisper hallucination filter, oversized-file chunking, energy
  VAD, 20 MB Telegram `getFile` cap, OGG/Opus voice notes). ADRs:
  [016](../adr/ADR-016-media-capable-gateway-envelope.md) (envelope),
  [017](../adr/ADR-017-pluggable-speech-stack-disabled-by-default.md) (speech stack),
  [018](../adr/ADR-018-realtime-calls-transport.md) (calls transport),
  [019](../adr/ADR-019-vision-routing.md) (vision), and
  [020](../adr/ADR-020-call-model-tiering.md) (model tiering). **Plan only — no code yet;
  awaiting "go".**

## 2026-06-22 — feat: app control · thinking indicator on chat platforms

- **`control_app` — desktop/app automation (approval-gated).** Runs an OS automation script
  (PowerShell incl. UI Automation/SendKeys on Windows, AppleScript on macOS, shell on Linux) to
  focus windows, send keystrokes, script menus. **Every call is approval-gated** through the
  surface's handler (CLI prompt / Telegram `/approve`), so an unattended or denied call never runs;
  120s timeout + output cap. In the core catalog (CLI + gateway). (Browser control — cloud
  Browserbase over CDP — is the next chunk.)
- **"thinking" indicator on messaging platforms.** While a turn runs, the gateway now refreshes the
  platform's native typing indicator (Telegram `sendChatAction`, Discord `/typing`) every 4s, so
  the user sees the agent working the whole time — stopping the moment the reply is sent. Added
  `PlatformAdapter::send_typing` (default no-op).
- **browser control via Playwright MCP (opt-in, approval-gated).** The same mechanism leading
  coding agents use: point `REGENT_BROWSER_MCP_URL` at a running Playwright(-compatible) MCP server and the
  agent gains its browser tools (navigate / snapshot / screenshot / click / type / …). Set-up:
  `npx @playwright/mcp@latest --port 8931` then
  `regent keys set REGENT_BROWSER_MCP_URL http://127.0.0.1:8931/sse`. **Mutating actions** (click /
  type / fill / submit / press-key / evaluate / upload) are **approval-gated**; read/navigate run
  freely. Attachment is best-effort (a down server logs a warning, never breaks a turn) and
  per-session in both the CLI daemon and the gateway. Chosen over a bespoke Browserbase/CDP client:
  free, local, private, and reuses Regent's existing MCP client.
- **web search + fetch (#1).** Pluggable `web_search` across six providers; Regent auto-selects a
  provider when its key is present, floors results at 12 sources, and the agent must finish with a
  cited `References` list. `web_fetch` reads a known URL with an SSRF guard.
- **send files to platforms (#7).** `send_file` tool delivers a file to the current chat (Telegram
  `sendDocument`, etc.) via the platform adapter.
- **`regent keys` + `manage_keys`.** Manage provider API keys in `$REGENT_HOME/.env` from the CLI
  (`keys list | set | rm`); the agent saves a pasted key with the `manage_keys` tool (masked, never
  echoed) instead of refusing.
- **durable preferences now reach soul/about.** The post-turn review fork can update the persona,
  so "always be concise" (→ soul) and durable user facts (→ about) actually persist and show in
  `regent persona`, not only in graph memory.
- **model-agnostic prompt.** The agent no longer asserts a specific underlying model, version,
  training data, or knowledge-cutoff (it was inventing "MiniMax-M3, cutoff Jan 2026"). Design-
  lineage references were also removed from source comments and the review prompt.
- **command self-knowledge.** A `CAPABILITIES` reference (the full CLI command surface + how to
  invoke it, in terminal and via `/<command>` in chat) is injected into the daemon and gateway
  system prompts, so the agent describes what it can do accurately instead of inventing commands.
- **chat platforms get plain text.** Replies over Telegram/Discord/etc. are flattened from markdown
  to readable plain text at the gateway (`**bold**`→bold, pipe tables→spaced rows,
  `text`→`text (url)`, headings/bullets/fences de-marked); the CLI still renders rich
  markdown.
- **fix: duplicated final answer.** The TUI could render a reply twice (a mid-turn-committed partial
  plus the authoritative `message.complete` reply); it now commits the reply once and collapses a
  superseded partial within the same turn.
- **fix: browser URL sanitize.** Malformed `url` args to the browser tool (a stray leading quote or
  a dropped scheme colon, `"https//…"`) are repaired before navigating.
- **fix: Windows terminal quoting.** `cmd /C <command>` was mangling quoted commands — Rust's `\"`
  escaping (which cmd.exe doesn't grok) turned `start "" "https://…"` into an attempt to open `\\`.
  The command line is now passed to cmd verbatim via `raw_arg`, fixing browser/app launches and any
  quoted command on Windows.

## 2026-06-21 — feat: persona-in-DB + agent self-editing · learning-loop fixes · chat UX

- **persona moved to the DB.** `soul` (agent identity) + `about` (user profile) live in the
  `persona` table (no plaintext files); legacy `soul.md`/`about-you.md` are imported then deleted.
  View both at once with `regent persona` (or `/persona`); edit via `regent soul|about set|edit`
  (terminal) or `/soul`, `/about` (chat).
- **the agent can edit its own persona + your profile.** New `update_persona` tool (set/append/get,
  target self/user) — registered in the daemon + gateway. The base prompt also directs the agent to
  *proactively* record durable user preferences to `about` as it works.
- **model-agnostic prompt.** The base prompt no longer lets the model invent its underlying model,
  version, training data, or knowledge-cutoff (it was claiming "MiniMax-M3, cutoff Jan 2026").
- **learning loops (vs Hermes).** The skill **curator now auto-runs** (6h background pass; stale
  agent-created skills → archived, pinned/user exempt). The post-turn **review fork also fires on a
  partial-failure** turn (interrupted mid-tool), not only on success. See
  `docs/learning-loops-gaps.md`.
- **chat UX.** Prompts typed while a turn is busy are **queued** (FIFO) and sent when it finishes,
  instead of being silently dropped; user messages + AI replies get a blank line of breathing room.
- **help.** `/help` + the welcome panel now note that any command also runs in chat with a `/`
  prefix (e.g. `/status`, `/kanban list`, `/soul`).
- **open apps/files (#3).** The terminal tool's description is now OS-aware and names the launcher
  (Windows `start`, macOS `open`, Linux `xdg-open`) with examples, so "open chrome" / "open this
  file" actually launches — the mechanism already worked via `cmd /C`, the agent just didn't know.
- **per-object artifacts (#6).** Generated standalone artifacts/projects each get a dedicated folder
  under `<REGENT_HOME>/artifacts/<slug>/` (distinct from edits to your existing files); the daemon +
  gateway prompts carry the directive and the base `artifacts/` dir is created at boot.
- **live web search + fetch (#1).** New `web_search` and `web_fetch` tools (in the core catalog, so
  both CLI and gateway have them). Pluggable providers mirroring the gateway platform adapters —
  **Brave, Tavily, SerpAPI, Exa, Google CSE**, and **DuckDuckGo (keyless, the default)** — selected
  by `REGENT_SEARCH_PROVIDER`; key from `REGENT_SEARCH_API_KEY` or the provider's own env
  (`BRAVE_API_KEY`, `TAVILY_API_KEY`, `SERPAPI_API_KEY`, `EXA_API_KEY`, `GOOGLE_CSE_API_KEY`+`GOOGLE_CSE_CX`).
  Each provider's request-build + response-parse is pure and unit-tested.
  - **security (SSRF hardening, reviewed via secure-code-guardian).** `web_fetch` resolves the
    target host and **refuses non-public addresses** (loopback, private, link-local incl. the
    `169.254.169.254` cloud-metadata IP, ULA, CGNAT); redirects are followed manually so **every
    hop is re-validated** (no redirect-based bypass); the body is read under a **5 MB cap** (memory
    DoS); only `http(s)` is allowed. Disable either tool via `tools disable web_search|web_fetch`.
- **send files to platforms (#7).** New `send_file` tool: the agent can upload a generated file to
  the user's chat. Implemented for both polling adapters — Telegram (`sendDocument`) and Discord
  (multipart) — via a new `PlatformAdapter::send_file` (default "unsupported"). **Security:** the
  path is canonicalized and confined to the working dir or `<REGENT_HOME>/artifacts`, and
  secret-ish files (`.env`, `*.db`, `*.key`, `*.pem`) are blocked (exfiltration guard). The 16
  webhook platforms (text-only builder) are a follow-up.
- **provider key management.** New `regent keys` — `list` (masked status of search + platform
  keys), `set <NAME> <value>` (upsert: adds if missing, updates if present), `rm <NAME>` — editing
  `$REGENT_HOME/.env`. The AI-model key (`REGENT_API_KEY`) is protected (managed by `regent setup`).
  Changes apply on the next chat / gateway start.
- **search auto-selects a keyed provider.** With no explicit `REGENT_SEARCH_PROVIDER`, `web_search`
  now picks the first keyed provider whose key is present (Brave → Tavily → SerpAPI → Exa →
  Google CSE), falling back to keyless DuckDuckGo. So `regent keys set TAVILY_API_KEY …` (or pasting
  the key in chat) is enough to get real ranked results — no separate provider step needed.
- **search policy: ≥12 sources + always cite references.** `web_search` now floors the result
  count at **12** (max 20) at the tool level, so every search pulls at least a dozen sources
  regardless of what the model asks. The base prompt + tool description require the agent to **cite
  its sources** — finish web-based answers with a numbered References list of the links used, and
  never present web facts without references. (Google CSE caps at 10/request — a provider limit;
  the other keyed providers honor 12.)
- **the agent can save keys you paste.** New `manage_keys` agent tool (set/list/delete) — when you
  give the agent a provider key in chat, it stores it to `.env` and confirms with a **masked** value
  (the full key is never echoed back), instead of refusing. The base prompt now treats saving the
  user's own provider keys as expected. Protected/runtime vars (`REGENT_API_KEY`, `REGENT_MODEL`, …)
  are not writable through it.

## 2026-06-20 — feat: in-chat commands · full markdown · kanban table

- **in-chat commands**: any `/<command> [subcommand]` (and `regent <command>` typed in chat) runs
  the real CLI as a subprocess and shows its output; chat-native ones (`/help /doctor /new /stop
  /approve /deny /quit`) stay local. Interactive/long-running commands (setup, edit, `-f`, mcp,
  chat) are guided to a terminal.
- **markdown rendering**: assistant output now renders inline `**bold**`, `*italic*`, `` `code` ``,
  headings, and bullet/numbered lists (plus the existing aligned tables) instead of raw markup.
- **kanban list**: renders as an aligned ID · STATUS · ASSIGNEE · TITLE table in the CLI.
- **build note**: the daemon locate prefers `target/release`; rebuilt the release `regent-daemon`
  so kanban/transcript-recovery/persona reach the binary `regent` actually runs.

## 2026-06-20 — fix: gateway env · feat: persona, thinking/table rendering, interrupt recovery

- **gateway start (Telegram)**: the gateway fataled with `REGENT_MODEL not set` and
  immediately died, so `status` showed "not running". The CLI now surfaces `REGENT_MODEL`/
  `REGENT_PROVIDER`/`REGENT_BASE_URL` from `config.yaml` into the gateway's env, and validates
  `REGENT_TELEGRAM_TOKEN` + `REGENT_API_KEY` + `REGENT_MODEL` up-front (clear "missing
  configuration" message instead of a silent crash). Verified: gateway now logs
  "regent-gateway (telegram) up".
- **persona**: `regent soul` / `regent about` edit `$REGENT_HOME/soul.md` (agent persona) +
  `about-you.md` (user profile); the daemon injects both into the system prompt.
- **chat rendering**: `<think>…</think>` → dim/italic "✻ Thinking" (Claude-Code style);
  markdown tables rendered aligned + ruled.
- **interrupt recovery**: an interrupt mid-tool-dispatch is settled with synthetic tool
  results (persisted) so the next message / a resume stays legal.
- **daemon locate**: `regent` finds `regent-daemon` from any directory (walks up from the CLI
  binary's own location, not just cwd) + the `regent` PATH shim (see QUICKSTART).

## 2026-06-20 — chore: retire the Go CLI · rename regent-tui → regent-cli · git baseline

- **Go CLI retired.** The legacy Go CLI at `src/regent-cli/` (cobra) is removed. The TypeScript/Ink
  front-end is now the **sole** CLI plane — superseding ADR-012, resolving ADR-014's "coexist, don't
  replace" decision. (Earlier CHANGELOG entries call the front-end `regent-tui`; that is now
  `regent-cli`.)
- **Renamed `src/regent-tui` → `src/regent-cli`.** Package `name`/`bin` (`regent` → `dist/regent-cli`),
  the compile output (`dist/regent-cli`), CI (the `go` job replaced by a Bun `cli` job: typecheck ·
  lint · test · compile), and ADR-012/014 + the parity plan updated. Builds + 20 tests green from the
  new path; `dist/regent-cli.exe --version` → `regent 0.1.0`.
- **Git initialised.** First `git init` for the repo: a baseline commit on `main` (the Go CLI is
  preserved in that commit before removal, so the retirement is reversible), then this rename on top.
  `.gitignore` excludes build output, deps, secrets (`.env`), and local data (`*.db`).

## 2026-06-19 — feat: insights + transcript-recovery fix + setup wizard + welcome-panel redesign

- **`regent insights`** (B4.3) — usage rollup across every session: sessions, messages, turns
  (ok/failed), api calls, and token spend. New `Store::insights()` aggregate (one read over `sessions`
  + the `turns` ledger), surfaced via `SessionManager::insights` → daemon `insights.get` → CLI. No
  stubs; store unit test + the 21 daemon tests stay green.
- **`regent debug`** (B4.4) — assembles a redacted bug-report bundle under `$REGENT_HOME/debug/`:
  system info, a secret-stripped copy of `config.yaml` (keys/tokens/passwords masked), and the latest
  daemon logs. `.env` (API keys) and `state.db` (conversation history) are deliberately excluded, with
  a README listing what's in/out. Pure CLI — no daemon round-trip. (`security audit` already shipped.)
- **Transcript recovery.** A failed/interrupted turn no longer leaves a dangling user message that
  trips the "two user messages in a row" invariant on the next turn — `Transcript::drop_trailing_user`
  trims it from the in-memory transcript (the store keeps the row). Unit-tested; the mid-call-interrupt
  test still asserts the store keeps exactly the user row.
- **`regent setup` rewrite.** Switched off `node:readline` (which stalled on sequential questions under
  Bun) to Bun's synchronous `prompt()`. Reworked into a Hermes-style wizard: boxed banner → "Model &
  Provider" section → prompts with defaults + descriptions → ✓ completion summary with next steps.
- **Welcome panel redesign.** Categorised **Skills / Tools / Commands** (Hermes-style `category: a, b`),
  with the king mark on the right and model + working directory + session centred beneath it. Wordmark
  reworked into a 3D-extruded block font (bright top-left rim, dark bottom-right depth). Full-width
  panel + framed input; the king is pinned so the text column can't distort it.
- **Quieter startup.** `info` logs (e.g. bootstrap) are gated behind `REGENT_LOG`, so the interactive
  CLI opens clean; dev (`bun run dev`) clears Bun's `$ …` echo (`3J`/`2J`/home).

**Verified:** `cargo test -p regent-store -p regent-daemon` + `clippy -D warnings` green · `tsc` +
`biome` + `bun test` (20) clean · `bun build --compile` ok · live `regent insights` smoke.

## 2026-06-19 — feat/fix: regent-tui — exact king logo from PNG, teal wordmark, Ctrl-C fix

- **Exact king logo from the PNG.** New dev tool `scripts/png-to-terminal-art.ts` rasterises a PNG into
  half-block cells (truecolor `▀` fg/bg, alpha-trimmed, aspect-preserved) and emits a generated TS data
  module (`kingArt.generated.ts`) — so the binary carries only the cell data, no image decoder
  (`pngjs` is a dev-only dep). The welcome panel renders the real `assets/regent-king.png` (gold crown,
  silver body) via a shared `PixelArt` component + `ArtCell` type. Sized to 20 cols (panel auto-fits).
- **Wordmark.** "REGENT" is now a bold, **outlined** pixel font (teal-gradient fill + bright-teal
  outline ring — the HERMES-AGENT display look), rendered through the same `ArtCell`/`PixelArt` path.
  The panel outline is teal too. The dead hand-drawn king/canvas code in `art.ts` is removed (the king
  is the PNG).
- **Ctrl-C fixed.** `render(…, { exitOnCtrlC: false })` so the chat's interrupt-then-double-tap-to-exit
  handler runs — Ink was quitting on the first press before our handler.
- **security audit** — a security-focused companion to `doctor`: checks `$REGENT_HOME`, that a provider
  key is present, and lints `config.yaml` for secret-looking values that belong in `.env`. Pure CLI.

**Verified:** `tsc` + `biome` + `bun test` (20) clean · `bun build --compile` ok · render smoke shows
the PNG king + teal REGENT in the titled panel.

## 2026-06-18 — feat: CLI parity B2 (partial) — gateway control + auth; Ctrl-C double-tap

- **gateway setup/start/stop/status** — manage the separate `regent-gateway` process from the CLI: a
  PID file under `$REGENT_HOME`, secrets in `.env`, logs to `logs/gateway.log` (mirrors how `mcp serve`
  spawns `regent-mcp`). No daemon round-trip — the gateway has no IPC surface (see ADR-015).
- **auth status/revoke** — read/edit the gateway's `gateway-auth.json` (allow_all · operators ·
  paired). Pure filesystem.
- **Ctrl-C double-tap** — in chat, Ctrl-C interrupts a running turn; a second press within 1.5s exits
  (with a "press Ctrl-C again to exit" hint), so a single press never quits by accident.
- **Deferred (later B2 increment):** interactive pairing/`login` (codes issued over chat by a running
  gateway) and message delivery (`send` + per-platform adapter config) — both need the live gateway.

**Verified:** `tsc` + `biome` + `bun test` (20) clean · `bun build --compile` ok · live smokes
(isolated profile): gateway status→setup(.env written)→stop; auth status / revoke. No daemon change.

## 2026-06-18 — fix: regent-tui input — Backspace works after history recall

The message input split Backspace (delete-before-cursor) from Delete (delete-at-cursor), but terminals
disagree on which flag the Backspace key sets — after recalling a history entry (cursor at end-of-line),
Backspace hit the delete-at-cursor branch and no-op'd. Now both keys delete before the cursor (the
standard Ink-input behavior). **Verified:** `tsc`/`biome`/`bun test` clean · `bun build --compile` ok.

## 2026-06-18 — feat: CLI parity B1 (cron, memory, skills, tools lifecycle)

- **cron pause/resume/run/edit** — daemon `cron.set_enabled` (re-enable recomputes `next_run_at`),
  `cron.run` (mark due now → the next scheduler tick runs it), `cron.edit` (name/schedule/prompt).
  Pure dispatcher work over the existing `regent-cron` repo. CLI: `cron pause|resume|run|edit`.
- **memory list/pin/unpin/forget** — `regent-store` gains `set_node_ttl` (pin = clear the TTL → exempt
  from the purge loop) + `recent_nodes`; `regent-graph` gains `pin/unpin/forget/recent_nodes` (+ the
  `MemoryNode` type). Daemon `memory.list/pin/unpin/forget`. CLI: `memory list|pin|unpin|forget`
  (📌 marks pinned). `restore` is deferred — there's no archive backend to restore from (honest, not
  stubbed).
- **skills view/create/opt-out** — daemon `skills.view/create/opt_out` over the existing
  `SkillLibrary` (`view`/`create`/`archive`); skill descriptions keep the domain validation (1–60 chars,
  end with a period). CLI: `skills view <name>`, `skills create <name> --description <d> (--body | --file)`,
  `skills opt-out <name>`. Hub `install` deferred (network/agentskills.io integration).
- **tools list/enable/disable** — `ToolCatalog::disable` filters tools by name; a new `ToolsConfig`
  (`tools.disabled` in config.yaml) is threaded through `SessionManager` and applied to every session
  catalog (the model never sees disabled tools). Daemon `tools.list` (catalog + per-tool enabled flag).
  CLI: `tools list` (● enabled / ○ disabled), `tools enable|disable <tool>` (edits config.yaml).

**Verified:** `cargo build` + `clippy -D warnings` clean across store/graph/tools/daemon · `cargo test
-p regent-daemon` 21 pass (fixed the `SessionManager::new` test call site for the new arg) · `tsc` +
`biome` + `bun test` (20) clean · `bun build --compile` ok · live smokes (isolated profiles): cron
add→pause→resume→edit→run→list; memory list/pin/forget; skills create→list→view→opt-out; tools
list→disable→(○)→enable round-trip.

## 2026-06-18 — feat: CLI parity B0 — status, profile, config set, sessions resume

First batch of the CLI parity plan. Real logic, no stubs.

- **`status`** — new daemon method `status.get` (+ `version`) returning active model, live in-memory
  session count, and a cron summary (jobs/enabled/next run). New `SessionManager::active_sessions`.
  CLI prints a compact status block.
- **`profile list|create|delete`** — manage `~/.regent-profiles/<name>` homes (filesystem; no daemon).
  `delete` requires `--force` (a profile home holds `state.db` + `.env`).
- **`config set <key> <value>`** — edits `$REGENT_HOME/config.yaml` in place (dotted key path, atomic
  write, value coercion) via the `yaml` package; takes effect next run (the CLI spawns a fresh daemon
  that reloads config). `config get` unchanged.
- **`sessions resume <id>`** — opens the chat surface on an existing session: `useBootstrap` calls the
  existing `session.resume` instead of `session.create` when given an id.
- **tsconfig:** dropped `baseUrl` (TS 5 resolves `paths` relative to the config dir) — clears an
  editor error; aliases still resolve under `tsc`, `bun test`, and `bun build`.

**Verified:** daemon `cargo build` + `clippy -D warnings` clean · `cargo test -p regent-daemon` 21
pass · `bun test` 20 pass · `tsc` + `biome` clean · `bun build --compile` ok · live smokes vs the
daemon: `status` (model/sessions/cron), `profile` create/list/delete, `config set`→`config get`
round-trip under an isolated profile.

## 2026-06-18 — fix: regent-tui brand — wordmark back to silver gradient (panel-width) + silver #E4DDD3

- Reverted the REGENT wordmark from the 3D gold experiment to the flat silver-gradient half-block style
  (the ADR-012/ADR-014 original) and tightened the letter gap to 1px → 65 cols, the same width as the
  welcome panel below it (no longer overflows).
- Brand silver is now **#E4DDD3** (warm off-white); the silver gradient ramp is re-anchored on it. Teal
  #00A19B accent and the gold crown are unchanged.

**Verified:** `tsc --noEmit` clean · `biome check` clean · `bun test` 20 pass · `bun build --compile` ok.

## 2026-06-18 — feat: regent-tui Phase 4 (polish) — input editing/history + titled panel border

- **Input editing:** the message input is now a real single-line editor — ←/→ move the cursor,
  Backspace/Delete edit around it, printable keys insert at the cursor, and ↑/↓ recall submitted
  prompts (command history; beyond Go's textinput, which had none). The caret is an inverse block
  rendered at the cursor position. (`MessageInput`.)
- **Panel title in the border:** the panel now sets its title into the top rounded border
  (`╭─ Regent v0.1.0 ───╮`) — the Go look. Ink can't title a border, so the top edge is drawn by hand
  and the body box uses every edge but the top at a shared, content-hugging width. `WelcomePanel`
  computes the width from its content (king column + widest info line); the error panel from its text.

**Verified:** `bun test` 20 pass · `tsc --noEmit` clean · `biome check` clean · `bun build --compile`
ok · render smoke: the welcome panel shows the title set into the border with aligned corners, and the
input renders the block caret.

## 2026-06-18 — feat: regent-tui Phase 3 — Go-parity subcommands + command router

Bare `regent` / `regent chat` still open the Ink TUI; everything else is now a one-shot command
(call daemon → print → exit), mirroring the Go CLI's surface.

- **Router** (`app/cli/`): `extractProfile` pulls the global `-p/--profile`; the first positional
  dispatches. `withClient` spawns the daemon, health-checks, runs the handler, and always closes (the
  Go `withClient` pattern). A small tested `parseFlags` covers `--name v`, `--name=v`, booleans, and
  short aliases. One-shot output uses an ANSI `style` helper (auto-disabled off-TTY / `NO_COLOR`).
- **Commands** (one cohesive handler per feature, mirroring the Go files): `model [list|set]`,
  `skills`, `config`, `sessions list|search`, `cron list|add|remove`, `memory pending|approve|reject`,
  `logs [-f]`, `doctor`, `mcp serve`, `setup`, `version`, `help`.
- The chat render path moved to `app/cli/runChat.tsx`; `main.tsx` is now just `runCli(argv)`.

Files: `app/cli/{args,runtime,help,router,runChat}` + `features/{inspect,sessions,cron,memory,logs,
doctor,mcp,setup}/cli/*`; `main.tsx`; test `app/cli/args.test.ts`.

**Verified:** `bun test` 20 pass · `tsc --noEmit` clean · `biome check` clean · `bun build --compile`
ok · **live subcommand smokes against the real daemon**: `version`, `help`, `doctor` (all checks
passed), `model` (claude-sonnet-4-6), `skills`, `sessions list` (real rows), `cron list`, unknown
command (→ help, exit 1).

## 2026-06-18 — feat: regent-tui — 3D gold REGENT wordmark + blinking input caret

- **Wordmark:** rebuilt as a 3D extruded gold pixel font (gold face gradient + dark-amber down-right
  drop shadow), rendered with per-pixel fg/bg via the half-block ▀ two-colour trick — matching the
  reference banner's bold look. Colours are constants (`FACE_RAMP`/`SHADOW`) for a one-line revert to
  silver. Updates ADR-012's "silver REGENT" per user direction.
- **Input caret:** the message input draws its own blinking block caret (Ink hides the hardware
  cursor), so there's a visible cursor when typing.

**Verified:** `tsc --noEmit` clean · `biome check` clean · `bun build --compile` ok · render smoke
shows the extruded wordmark and the `❯ █` caret.

## 2026-06-18 — fix: regent-tui — bold solid king mark with a gold crenellated crown

The kneeling-king mark rendered faint at terminal size (braille dots). Switched it to SOLID
half-blocks via a 2:1 downsample (`packSolid`) so it reads as a bold filled sprite like the wordmark,
and redrew the crown with three even-aligned 2px merlons (2px gaps) that survive the downsample — so
the gold crenellations read as a crown instead of merging into a bar. Matches the canonical
`Regent.psb`. (`shared/ui/brand/art.ts`.)

**Verified:** `tsc --noEmit` clean · `biome check` clean · `bun test` 17 pass · `bun build --compile`
ok · render smoke shows `▄ ▄ ▄` / `█▄█▄█▄` crown over a solid body.

## 2026-06-18 — feat: regent-tui Phase 2 — interactive chat (streaming, tools, approval, interrupt)

The Ink front-end becomes interactive: a `chat/` feature drives a live turn over the daemon's
JSON-RPC events, ported to behavioral parity with the Go chat (`view.go` `handleNotif`).

- **Domain (pure, tested):** `transcript.ts` — a `(state, action) → state` reducer folding daemon
  notifications (turn.started · message.delta · tool.start/complete · approval.request ·
  message.outbound · turn.interrupted · message.complete · turn.complete) and local actions
  (userMessage · approvalResolved · note). 8 unit tests cover streaming commit, tool lines, the
  approval round-trip, interrupt, and stable monotonic ids. `chatPort.ts` is the outbound port.
- **Data:** `rpcChatAdapter.ts` implements `ChatPort` over the JSON-RPC client (prompt.submit with no
  client-side timeout — turns can run minutes; turn.interrupt; approval.respond), session-scoped.
- **Presentation:** `useChat` viewmodel wires events → reducer and exposes send/interrupt/respond;
  `ChatView` renders the committed transcript via Ink `<Static>` (prints once, native scrollback) with
  a live region for in-flight streaming text + status line + input; plus `MessageInput` (controlled),
  `StatusLine` (spinner/approval/idle), and `TranscriptItem`.
- **Interaction parity:** streamed replies, tool-activity lines, inline y/N approval, Ctrl-C →
  turn.interrupt (idle → exit), `/quit`·`/exit`. Chat owns input once connected; the bootstrap
  key-handler is gated off in the ready state to avoid double-capture.
- **rpc client:** `call` now skips its timeout when `timeoutMs <= 0` (the long-running prompt.submit).
- **shared/ui reorganised** into `tokens/` (theme) · `components/` (Panel, Spinner) · `brand/` (art,
  BrandHeader), for consistency with the rest of the clean-arch tree.

Files: `src/features/chat/**` (domain/data/presentation, 8 files incl. tests); `app/presentation/App.tsx`
(hands off to ChatView when ready); `shared/ui/**` moved into subfolders; `rpc/client.ts` no-timeout path.

**Verified:** `bun test` 17 pass · `tsc --noEmit` clean · `biome check` clean · `bun build --compile`
ok · render smoke: the compiled binary boots into the chat surface (greeting + `❯ Type a message…`)
against the real daemon with no crash.

**Not yet:** full slash-command registry (only `/quit`·`/exit`; `/help`·`/new`·`/stop` + skill
commands are follow-ups) · captive alt-screen viewport + input cursor editing (Phase 4 polish) ·
interactive end-to-end (typing a real turn) needs a TTY — checked by hand, not automated.

## 2026-06-18 — feat: regent-tui Phase 1 — TypeScript/Ink front-end skeleton (coexists with Go CLI)

First slice of an Ink (React-for-terminal) front-end at `src/regent-tui/`, a thin JSON-RPC client to
`regent-daemon` that **coexists with** the Go CLI (`src/regent-cli/`) — no Rust or Go code is touched;
all three planes meet at the daemon's JSON-RPC contract. User pivot: ADR-012/next-steps had deferred
TS Ink to P8; it is now built alongside Go (see ADR-014).

- **Toolchain:** Bun + TypeScript (strict) + Ink 5 + Biome. `bun build --compile` → a single
  self-contained binary (`dist/regent-tui.exe`, ~99 MB, zero runtime deps) — matches Go's
  zero-dependency distribution, so it adds no install friction (the brief's core constraint).
- **Architecture:** feature-based clean arch applied literally — `app/` (presentation/di/config),
  `shared/` (kernel: Result + `IRpcClient` contract · ui: theme/art/Panel/Spinner/BrandHeader ·
  infrastructure: rpc/daemon/logger). Dependency rule holds; DI is the only place infra is constructed.
- **RPC:** newline-delimited JSON-RPC 2.0 over the daemon's stdio (semantics ported from the Go
  `rpc.Client`); responses route by id, notifications fan out. Daemon locate/spawn + `.env` merge
  ported from `daemon.Locate`/`appendDotEnv`.
- **UI:** the welcome screen — gradient-silver "REGENT" half-block wordmark, the kneeling-king braille
  mark, and the session panel (model/commands/skills). Brand art reproduced in TS from Regent's own Go
  identity (original code). **Crown is gold** (amber gradient) per the canonical `Regent.psb` mark —
  this corrects ADR-012's "teal crown"; teal #00A19B remains the UI accent.
- **Reference policy:** the reference agent's Ink source is studied for craft/patterns only and reimplemented
  on the published `ink` package (user-chosen "adapt onto npm ink", not vendor the fork). The
  reference's leaf patterns (ScrollBox, AlternateScreen, input) land in Phase 2.
- Hardened non-TTY stdin: Ink reports `isRawModeSupported` as `undefined` (not `false`) off-TTY, so
  the input hook is gated on a coerced boolean → no raw-mode crash on piped/CI stdin.

Files: `src/regent-tui/` (package.json, tsconfig, biome.json + 16 source/test files); `docs/adr/ADR-014`.

**Verified:** `bun test` 9 pass incl. a live `health` round-trip against the built daemon · `tsc
--noEmit` clean · `biome check` clean · `bun build --compile` produces the binary · live smoke: the
compiled binary spawns the real daemon and renders the welcome panel with the daemon's actual model
(`claude-sonnet-4-6`).

## 2026-06-18 — docs: P5 — platform set complete; iMessage documented unsupported

Closes out the messaging-platform work. **18 platforms** ship as tested `WebhookAdapter`s (Telegram,
Slack, Messenger, WhatsApp, LINE, Mattermost, Discord, Teams, Twilio SMS, Twilio Voice, Feishu,
WeChat, WeCom, Email, Jira, Azure DevOps, Trello, Google Chat) over one contract — verify
(HMAC/Ed25519/AES+SHA/RS256-JWKS/Basic) → parse → reply (Bearer/Basic × JSON/Form, or sync
JSON/TwiML), plus the `GET echostr` and `url_verification` handshakes.

**iMessage** is documented as **unsupported by design** (QUICKSTART): Apple ships no server bot/
webhook API, so there's no adapter — a self-hosted macOS bridge (e.g. BlueBubbles) is the only path,
and once present it re-exposes ordinary signed webhooks that drop into the existing contract with no
core changes. No stub shipped.

## 2026-06-18 — feat: P5 — Google Chat adapter (RS256 JWT + rotating JWKS)

Adds **Google Chat** — the first adapter that verifies a Google-signed JWT against rotating public
keys. Crypto scheme verified against Google's "Verify requests from Google Chat" doc.

- **`GoogleChatAdapter`:** the `Authorization: Bearer <jwt>` is RS256, issued by
  `chat@system.gserviceaccount.com` with `aud` = the Cloud project number. Verified with
  `jsonwebtoken` against Google's JWKS
  (`service_accounts/v1/jwk/chat@system.gserviceaccount.com`). Because `verify` is synchronous but
  the JWKS fetch is async, the keys live in a sync-readable `RwLock<HashMap<kid, DecodingKey>>` that
  a **background task refreshes** hourly (`spawn_refresher`, started at registration); an unknown/
  rotated `kid` or a cold cache denies (fail closed). Replies are returned **synchronously** as
  `{"text": …}` (the sync-reply path). Enabled by `GCHAT_AUDIENCE`.
- New deps: `jsonwebtoken` (RS256 validate); `rsa` + `rand_core` 0.6 (dev-only — mint a keypair to
  exercise the real RS256 path in tests). 3 tests: valid JWT accepted; wrong aud/iss/expiry/unknown
  kid/cold cache all rejected; MESSAGE parse + sync reply.
- This is the JWT slice deferred when Teams chose the shared-secret route — Google Chat had no honest
  shared-secret mode.

**Verified:** `cargo test --workspace` green (gateway lib: 77 tests) · clippy clean (`-D warnings`).

## 2026-06-18 — feat: P5/P6 — WeCom, Email, Jira, Azure DevOps + Trello adapters

Five more platforms, built in parallel (sub-agents for WeCom/Email/Jira/Azure DevOps; Trello added
directly) on the now-stable webhook contract — no new contract surface was needed.

- **WeCom (企业微信):** reuses `wechat_crypto`; *always* encrypted — the GET `echostr` is ciphertext
  that's decrypted and echoed, message POSTs verify `msg_signature` over `<Encrypt>` and decrypt.
  Replies via the corp `message/send` API (numeric `agentid`). Env `WECOM_TOKEN`,
  `WECOM_ENCODING_AES_KEY`, `WECOM_AGENT_ID` (+ `WECOM_ACCESS_TOKEN`).
- **Email (Mailgun):** Inbound-Parse with the signature in the **body** — HMAC-SHA256(signing_key,
  `timestamp+token`), fail-closed; `sender`/`body-plain` (subject fallback) → event; replies via the
  Messages API (Basic `api:key`, form body). Env `MAILGUN_SIGNING_KEY`/`_API_KEY`/`_DOMAIN`/`_FROM`.
- **Jira Cloud (events):** optional `X-Hub-Signature: sha256=` HMAC-SHA256 (unsigned accepted when no
  secret); issue/comment events → a summary `MessageEvent`; replies as ADF comments via REST v3
  (Basic email:token). Env `JIRA_EMAIL`/`_API_TOKEN`/`_BASE_URL` (+ `JIRA_WEBHOOK_SECRET`).
- **Azure DevOps (Service Hooks):** Basic-auth subscription check (constant-time; unconfigured
  accepted); `workitem.*`/`build.*` → summary; replies as work-item comments (PAT as Basic
  password). Env `AZURE_DEVOPS_PAT`/`_ORG_URL` (+ `_BASIC_USER`/`_BASIC_PASS`).
- **Trello:** `X-Trello-Webhook` = base64(HMAC-SHA1(secret, body ‖ callbackURL)) via `verify_request`
  (URL-aware); the HEAD/GET liveness check returns 200 via `verify_get`; `commentCard` → event;
  replies post a card comment. Env `TRELLO_API_SECRET`/`_API_KEY`/`_TOKEN`.

All five wired into `registry_from_env` + the gateway exports. 28 new tests. **gateway lib: 74
tests.**

**Verified:** `cargo test --workspace` green · clippy clean (`-D warnings`).

## 2026-06-17 — feat: P5 — WeChat Official Account adapter (WXBizMsgCrypt + GET handshake)

Adds **WeChat 公众号** support — the first platform that verifies over `GET` and signs in the query
string rather than headers. Crypto verified against the WeChat Open Platform spec.

- **Contract + route:** `WebhookAdapter` gains `verify_get(query)`; the daemon now serves
  `GET /webhook/{platform}` (`post(handle).get(handle_get)`) — the URL-verification handshake that
  signs the query and echoes `echostr` as `text/plain`. 1 daemon route test (echo / 401 / 404).
- **`wechat_crypto`:** WXBizMsgCrypt — `AESKey = base64(EncodingAESKey + "=")` (32 bytes, IV =
  `AESKey[..16]`), AES-256-CBC + PKCS7, unwrapping the `[16 random][4-byte BE len][msg][appid]`
  envelope (fail-closed); `SHA1_hex(sorted[token, timestamp, nonce, encrypt?])`; a flat-XML/CDATA
  field extractor. 3 tests.
- **`WeChatAdapter`:** GET `echostr` verification; POST verifies `signature` (plaintext) or
  `msg_signature` over `<Encrypt>` (encrypted) — both parsed from the **query** in `request.url`,
  not headers — and decrypts; parses `text` messages (`FromUserName` + `Content`); acks the POST and
  replies asynchronously via the Customer Service `message/custom/send` API (access token in the
  query). 5 tests. Enabled by `WECHAT_TOKEN` (+ optional `WECHAT_ENCODING_AES_KEY`,
  `WECHAT_ACCESS_TOKEN`).

**Verified:** `cargo test --workspace` green · clippy clean (`-D warnings`).

## 2026-06-17 — feat: P5 — Feishu / Lark adapter (encrypted callbacks + handshake)

Adds **Feishu/Lark** event-subscription support, in both plaintext and encrypted modes, with the
crypto verified against the Feishu Open Platform spec.

- **Contract:** `WebhookRequest` gains a `nonce` field; `WebhookAdapter` gains `nonce_header()` and a
  `handshake(body)` hook — a post-verify, pre-parse step for endpoint-verification challenges
  (Feishu/Slack `url_verification`, later WeChat `echostr`). The daemon route reads the nonce header,
  then answers `handshake` (via the existing sync-reply renderer) before running any turn.
- **`feishu_crypto`:** AES-256-CBC decryption (`key = SHA256(encrypt_key)`, `base64(iv ‖ ct)`,
  PKCS7, fail-closed) and the `X-Lark-Signature` = `SHA256_hex(ts ‖ nonce ‖ key ‖ body)` with a
  constant-time compare. 3 tests (encrypt/decrypt round-trip + fail-closed, signature formula,
  ct-eq). New deps `aes`, `cbc`.
- **`FeishuAdapter`:** encrypted mode verifies the signature + decrypts; plaintext mode checks the
  Verification Token in the body (top-level or schema-2.0 `header.token`); `url_verification` echoes
  the challenge; parses `im.message.receive_v1` (chat_id + the `content` JSON-string's `text`);
  replies via `im/v1/messages` with a tenant token. 4 tests. Enabled by
  `FEISHU_VERIFICATION_TOKEN` (+ optional `FEISHU_ENCRYPT_KEY`, `FEISHU_TENANT_TOKEN`).
- Outbound uses an operator-supplied `FEISHU_TENANT_TOKEN`; automatic `tenant_access_token` refresh
  (app id/secret → token endpoint, cached) is noted as follow-up.

**Verified:** `cargo test --workspace` green · clippy clean (`-D warnings`).

## 2026-06-17 — feat: sandboxed tool execution (filesystem jail + ephemeral container)

Hardens the agent's tool execution — important now that external chat platforms can trigger turns.
Defense in depth across both the in-process file tools and shell command execution.

- **Filesystem jail (in-process tools):** `ToolContext` gains an optional sandbox root;
  `resolve()` now returns `Result` and, when jailed, rejects `..` traversal, symlink escapes in the
  existing prefix, and absolute paths outside the root. `read_file`/`write_file`/`search_files`/
  `terminal` cwd all honor it (the file tools run via `std::fs`, so this — not a container — is what
  contains them). Secrets stay safe for free: `$REGENT_HOME` lives outside the workspace jail.
- **Ephemeral-container backend (shell commands):** `REGENT_TERMINAL_BACKEND=sandbox:<image>` runs
  each command in a fresh `docker run --rm --network none --read-only --cap-drop ALL
  --security-opt no-new-privileges --memory 512m --pids-limit 256` with only the workspace (`/work`)
  and a tmpfs `/tmp` writable — stronger than `docker exec` into a standing container.
- **Enforce mode (fail loud):** `REGENT_SANDBOX=1` jails the session `ToolContext` and **forbids the
  host `local` backend** — `terminal_backend_from_env` returns a hard config error (the daemon
  refuses to start unsandboxed) rather than silently degrading.
- **Secret-env stripping (all backends):** every spawned command has credential-shaped env vars
  (`*SECRET*`/`*TOKEN*`/`*PASSWORD*`/`*API_KEY*`/`*_KEY`/…) removed before exec via
  `is_secret_env_var`, so a tool command (or a prompt injection) can't exfiltrate Regent's provider
  keys or platform tokens through the shell. Replicates Hermes's "API keys stripped from the child
  env".
- **Design doc:** new [`docs/SANDBOXING.md`](../others/SANDBOXING.md) — threat model, the five layers, the
  architecture mapping, and a capability comparison against a leading agent's sandbox runtime and the
  Hermes Agent's terminal backends, plus deliberate non-goals/future work.
- **Wiring fix:** `terminal_backend_from_env` was exported but never called — every composition root
  used `core_catalog()` (hardcoded `LocalBackend`), so docker/ssh were dead code. Added
  `core_catalog_from_env()` and switched the daemon session catalogs to it, so the backend env
  actually takes effect.
- New `infra::sandbox` module (`SandboxBackend`, `sandbox_enabled`, `build_sandbox_args`,
  `enforce_backend`). 6 new tests (jail allow/deny, escape refusal, locked-down argv, enforce-mode,
  truthy parsing); existing command-approval gate + timeouts unchanged.

**Verified:** `cargo test --workspace` green · clippy clean (`-D warnings`).

## 2026-06-17 — feat: P5 — Twilio Voice (speech IVR via TwiML)

Adds inbound **voice calls** as a conversational speech IVR, reusing the Twilio signature scheme and
the sync-response path — no external STT/TTS service.

- **`SyncReply` enum** (`Json | Xml`) replaces the bare JSON sync body, so a sync-reply adapter can
  return **TwiML (XML)** with the right `Content-Type`; the route renders each accordingly. Added
  `sync_idle_response()` for when a sync adapter parses **no** user event (Voice's initial call).
  Teams updated to `SyncReply::Json`.
- **`TwilioVoiceAdapter`:** verifies via the shared Twilio check; parses `SpeechResult` (Twilio's
  built-in transcription) keyed by `CallSid` (one session per call); replies as
  `<Say>…</Say><Gather input="speech">` (XML-escaped), looping back for the next turn; greets on the
  initial call via `sync_idle_response`. 3 tests. Enabled by `TWILIO_AUTH_TOKEN` +
  `TWILIO_VOICE_GREETING`.
- **Refactor:** the Twilio HMAC-SHA1 signature check is now one shared `infra::platforms::twilio`
  helper used by both SMS and Voice (single audited verification); the SMS adapter + tests were
  moved onto it with assertions intact.

**Verified:** `cargo test --workspace` green · clippy clean (`-D warnings`).

## 2026-06-17 — feat: P5 — Microsoft Teams adapter + synchronous-reply route path

Adds **Teams** (Outgoing Webhook) and the sync-response groundwork it (and Google Chat) need.

- **Contract:** `WebhookAdapter` gains `sync_reply() -> bool` (default `false`) and
  `sync_response(reply) -> Value`. Most platforms ack `200` and deliver the reply out-of-band; the
  few that expect the reply **in the HTTP response body** opt in via `sync_reply`.
- **Route:** `/webhook/{platform}` now returns a `Response` (was a bare `StatusCode`). For a
  `sync_reply` adapter it runs the single turn **inline** and returns `sync_response(reply)` as the
  body; everything else keeps the fire-and-forget spawn. Existing adapters/tests unchanged.
- **`TeamsAdapter`:** verifies `Authorization: HMAC <base64(HMAC-SHA256(body, key))>` where `key`
  is the base64-decoded Outgoing Webhook security token (constant-time); strips `<at>…</at>` mention
  markup; replies synchronously as `{"type":"message","text":…}`. 3 adapter tests + 1 daemon route
  test for the sync path. Enabled by `TEAMS_OUTGOING_SECRET`.
- **Google Chat deferred to the JWT slice:** it has no shared-secret mode — every request is signed
  by a Google-issued JWT, so a "token" check would be security theater. It rides this same
  sync-response path once JWKS/cert validation lands.

**Verified:** `cargo test --workspace` green · clippy clean (`-D warnings`).

## 2026-06-17 — feat: P5 — Twilio SMS adapter + generalized reply transport

Adds inbound/outbound **SMS via Twilio**, and the shared transport groundwork it needed.

- **Contract (groundwork):** `WebhookAdapter` gains `verify_request(&WebhookRequest)` — a default
  that delegates to `verify(body, sig, ts)`, so every existing body-signing adapter is unchanged,
  while schemes that sign the **request URL + params** (Twilio) override it. `SendRequest` is
  generalized from `{ bearer, body: Value }` to `{ auth: SendAuth, body: SendBody }` —
  `SendAuth::{None,Bearer,Basic}` and `SendBody::{Json,Form}` — so Basic-auth + form-urlencoded
  replies are expressible (Twilio now; WeChat/WeCom/Azure DevOps later). The five existing adapters
  (Slack/Messenger/LINE/WhatsApp/Mattermost) were migrated to the new shape with their tests intact
  (same assertions, new field names). `reqwest` gains the `form` feature.
- **`TwilioSmsAdapter`:** verifies `X-Twilio-Signature` = base64(HMAC-SHA1(authToken, url +
  sorted(params))) via `verify_request` (constant-time; the body-only `verify` denies by design);
  parses `From`/`Body` form fields into a `MessageEvent`; replies via the Messages REST API with
  HTTP Basic auth and a form body. 3 tests (signature accept/tamper, parse + status-callback skip,
  send-request shape). Enabled by `TWILIO_ACCOUNT_SID`/`TWILIO_AUTH_TOKEN`/`TWILIO_FROM_NUMBER`.
- **Daemon:** `/webhook/{platform}` now reconstructs the full public URL (from `x-forwarded-proto`/
  `-host`/`host`) and calls `verify_request`; `deliver` handles the JSON/Form × None/Bearer/Basic
  matrix. New deps: `sha1`, `form_urlencoded`.

**Verified:** `cargo test --workspace` green · clippy clean (`-D warnings`).

## 2026-06-17 — chore: migrate schemars 0.8 → 1.x (cross-repo, with Orchustr)

Orchustr bumped its workspace `schemars` to **1.2.1** while `or-mcp`'s source still used the 0.8
`schema` API (`RootSchema`/`SchemaObject`/`InstanceType`/`SingleOrVec`, all removed in 1.0), which
broke the Regent build (`or-mcp` no longer compiled). Migrated both repos to the 1.x API instead of
holding schemars back.

- **Orchustr `or-mcp`:** `McpTool.input_schema` is now `schemars::Schema` (1.x wraps a JSON value).
  `server_validation.rs` rewritten to introspect the schema's JSON keywords directly (`type`,
  `required`) via `Schema::{as_bool, get, as_object}` — same enforcement surface as before. The two
  unit tests build their schema with `schemars::json_schema!({ "type": "object" })`.
- **Regent:** workspace pin `schemars = "0.8.22"` → **`"1"`** (kept in lockstep with Orchustr's
  pin); `regent-tools` integration test uses `schemars::Schema::default()` (empty/accept-all `{}`,
  same as the old `RootSchema::default()`). `mcp_tools.rs`/`mcp_server.rs` were unaffected — they
  round-trip `input_schema` through serde, and `Schema` is transparently `Serialize`/`Deserialize`.
- **Lock:** `schemars` now resolves to a single **1.2.1**; the 0.8.22 node is gone.

**Verified:** Regent `cargo test --workspace` green · clippy clean (`-D warnings`) · Orchustr
`cargo test -p or-mcp` green.

## 2026-06-17 — feat: P5 — Discord interactions webhook (Ed25519, slash commands)

Adds the HTTP "interactions" mode for Discord (slash commands), distinct from the Gateway chat
adapter. Discord signs each interaction with **Ed25519** over `timestamp || body` and requires a
synchronous response.

- **`regent-daemon` `infra/discord_interactions.rs`:** verifies the signature against
  `DISCORD_PUBLIC_KEY` (fails closed on any malformed input), answers `PING` (type 1) with `PONG`,
  and for a command (type 2) acks with a **deferred** response (type 5), runs the turn in the
  background keyed `discord:{channel}`, then delivers the reply as a follow-up to
  `webhooks/{app_id}/{token}`. 4 tests (valid/ tampered signature, ping + command parse, route 200 /
  401). Added `ed25519-dalek = "2"`.
- **Wiring:** `spawn_http_listener` merges `/discord/interactions` only when `DISCORD_PUBLIC_KEY` is
  set (deny-by-default — the route doesn't exist otherwise).

**Verified:** `cargo test -p regent-daemon` green (12 suites incl. 4 new) · clippy clean.

## 2026-06-17 — feat: P5 — per-conversation session continuity for platforms

Webhook (and gateway) chats now keep **one continuous session per conversation** instead of a fresh
session each message — so a Slack thread / Discord channel / WhatsApp chat remembers context.

- **Store** (schema v7→v8): `conversation_sessions(conversation_key PK, session_id, created_at)` +
  `bind_conversation` / `conversation_session`. 1 test (bind, lookup, rebind, key isolation).
- **SessionManager** `ensure_keyed_session(key)`: reuse the live session if active → resume the bound
  one if cold → otherwise create a fresh session and bind it (a purged/stale binding falls through to
  recreate).
- **`ChatService::chat_keyed(key, msg)`**: default starts fresh (so REST `/v1/chat` and test stubs
  are unchanged); the session-manager-backed impl routes through `ensure_keyed_session`.
- **Webhook route** now calls `chat_keyed("{platform}:{chat_id}", text)` — the v1 "fresh session per
  message" limitation is gone.

**Verified:** `cargo test --workspace` green (44 suites) · clippy clean (`-D warnings`).

## 2026-06-17 — chore: dependency update (latest stable)

Verified every workspace dep against crates.io and moved each to its latest stable.

- **`cargo update`** floated all caret-pinned deps to the latest within their major (tokio 1.52,
  axum 0.8.9, uuid 1.23, regex 1.12, tempfile 3.27, serde_json 1.0.150, async-trait 0.1.89, …).
- **Major bumps** (out of caret range) applied + migrated: `rusqlite` 0.33 → **0.40** (no store API
  changes), `tokio-tungstenite` 0.24 → **0.29** (the Discord `Message` handling already fit),
  `hmac` 0.12 → **0.13** + `sha2` 0.10 → **0.11** (digest 0.11 — `new_from_slice` moved to the
  `KeyInit` trait; added `use hmac::digest::KeyInit` to the four HMAC adapters), `reqwest` floor →
  **0.13.4**.
- **Held back, with reasons documented in `Cargo.toml`:** `schemars` stays **0.8** — `or-mcp`
  (Orchustr) types `McpTool.input_schema` as a schemars-0.8 `RootSchema` (removed in 1.0), and
  `mcp_integration.rs` constructs it; bump only when Orchustr's or-mcp moves to 1.x. `serde_yaml`
  0.9 is its last (archived) release.
- **Go CLI:** `go get -u ./...` + `go mod tidy` — 10 transitive bumps (golang.org/x/sys 0.46,
  x/text 0.38, charmbracelet/*, etc.).

**Verified:** `cargo test --workspace` green (44 suites) · clippy clean (`-D warnings`) · `go
build`/`vet`/`test` green.

## 2026-06-17 — feat: P5 — Discord Gateway (WebSocket) adapter

Discord chat via the Gateway (real `MESSAGE_CREATE` messages, not slash-command interactions —
that's a later slice). `DiscordGateway` (`regent-gateway/infra/platforms/discord.rs`) implements the
polling `PlatformAdapter`: a background task holds the WebSocket (HELLO → IDENTIFY → heartbeat loop,
reconnect on drop) and pushes each user message onto a channel that `next_event` drains; replies post
to `/channels/{id}/messages` with `Bot` auth. Skips bot authors and empty content. Adds
`tokio-tungstenite` (rustls) + `futures-util`.

- Pure protocol logic is unit-tested: `identify_payload` (carries the privileged `MESSAGE_CONTENT`
  intent), `heartbeat_payload` (null → last sequence), `parse_message_create` (user message →
  event; skips bots / non-message dispatches / empty content). 3 tests.
- The live WebSocket loop compiles and follows the v10 gateway protocol; **end-to-end needs a real
  bot token to validate** (not run here). No resume in v1 — a disconnect re-identifies.

**Verified:** `cargo test -p regent-gateway` green (25).

## 2026-06-17 — feat: P5 — webhook ingress wired into the daemon (`/webhook/{platform}`)

The webhook platform adapters are now **live**: one generic `POST /webhook/{platform}` route on the
daemon HTTP listener serves them all (`regent-daemon/infra/webhook.rs`).

- **Contract:** `WebhookAdapter` gained `signature_header()` / `timestamp_header()` so the route
  extracts the right headers per platform (Messenger/WhatsApp `x-hub-signature-256`, LINE
  `x-line-signature`, Slack `x-slack-signature` + `x-slack-request-timestamp`, Mattermost: token in
  body → `None`).
- **Route:** look up the adapter → `verify` (401 on failure) → `parse_webhook` (400 on bad body) →
  **ack 200 immediately**, then run the turn + deliver the reply off the request path (the shape push
  platforms expect). Unknown platform → 404.
- **Registry from env:** adapters are built only when their secrets are present
  (`SLACK_SIGNING_SECRET`+`SLACK_BOT_TOKEN`, `MESSENGER_*`, `LINE_*`, `WHATSAPP_*`, `MATTERMOST_*`),
  loaded from `$REGENT_HOME/.env`. Merged into the listener when non-empty.
- **Sender:** a thin reqwest `deliver` posts the adapter's `SendRequest` (bearer + JSON).
- 3 route tests (valid signature → 200, bad/missing → 401, unknown platform → 404) with a stub
  adapter + stub `ChatService` — no network.

> **v1 limitation:** each inbound message runs in a **fresh** session (no cross-message memory yet) —
> per-conversation continuity needs a platform-key→session map (tracked follow-up).

**Verified:** `cargo test --workspace` green (44 suites) · clippy clean (`-D warnings`).

## 2026-06-17 — feat+docs: Mattermost adapter, `infra/platforms/` reorg, QUICKSTART

- **Mattermost adapter** (`regent-gateway/infra/platforms/mattermost.rs`): outgoing-webhook — the
  shared `token` rides in the JSON body and is constant-time compared to the configured verify
  token; parses `channel_id`/`text`; replies post to `/api/v4/posts` with a bot token. 3 tests.
- **Reorg:** all platform adapters moved under `regent-gateway/src/infra/platforms/` (line,
  messenger, slack, telegram, whatsapp, mattermost) with a `platforms/mod.rs`; `infra/mod.rs` is now
  just `pub mod platforms;`. Crate re-exports updated; adapter code unchanged (they use `crate::`
  paths). Chat platforms implemented: **Telegram · Messenger · LINE · WhatsApp · Slack · Mattermost.**
- **`docs/QUICKSTART.md`** — build → `setup` → `doctor` → `chat`, the secrets model, providers, `mcp
  serve`, logs, and a **platform support matrix**: the 6 implemented adapters plus the exact
  requirement/blocker for every other requested platform (Discord = Ed25519/Gateway; Teams/Google
  Chat = JWT/OAuth or sync-response; Feishu/WeCom/WeChat = bespoke SHA1/SHA256 + nonce + AES + XML;
  SMS/Voice = Twilio HMAC-SHA1 over URL + TwiML/STT; Email = async provider parse; **iMessage = no
  official API, needs a self-hosted bridge**). None ship as stubs — each lands as its own tested
  slice once its dependency/contract is added.

**Verified:** `cargo test -p regent-gateway` green (22) · clippy clean (`-D warnings`).

## 2026-06-17 — test+feat: per-feature Go `tests/` folders + Slack adapter

**Black-box `tests/` folder per Go feature** (cron, sessions, memory, inspect, mcp, logs, setup):
each drives its exported `Command()` and asserts the wiring (command name, subcommands, flags) — real
regression cover for the CLI surface, no daemon needed. These complement the inline white-box unit
tests (which must stay beside their code: a separate `tests/` package only sees a package's *exported*
API, so it can't reach unexported helpers like `secureWriteFile`/`appendDotEnv`). The TUI /
composition / network packages (app, chat, doctor) have no black-box surface and get none.

**Slack adapter** (`regent-gateway/infra/slack.rs`): Events API webhook. Slack signs
`v0:{timestamp}:{body}` (HMAC-SHA256, hex) and enforces a replay window, so the `WebhookAdapter::verify`
contract gained a `timestamp: Option<&str>` param (Messenger/LINE/WhatsApp ignore it). `verify` checks
the signature **and** rejects timestamps outside ±5 min; `parse_webhook` reads `event_callback`
messages (skips bot messages, edits, and `url_verification` challenges); replies post to
`chat.postMessage`. 3 tests incl. stale-timestamp rejection.

**Chat platforms now: Telegram · Messenger · LINE · WhatsApp · Slack.**

**Verified:** `go vet`/`go test ./...` green (incl. 7 new `tests/` packages) · `cargo test --workspace`
green (44 suites, gateway 19) · clippy clean (`-D warnings`).

## 2026-06-17 — test+feat: Go CLI unit tests + WhatsApp adapter

**Go CLI test coverage** across every pure helper: `daemon.Home` (profile→path, env-override,
named-profile isolation), `rpc.appendDotEnv` (merge missing keys only, real env wins, skip
comments/blanks, strip quotes), `ui` (`visibleLen`/`padTo` ignore ANSI, `Label`, `Panel` framing),
`logs.latestLog` (newest by name, errors when empty), `chat.short` (truncate >18). The cobra +
daemon-client features (cron/sessions/memory/inspect/mcp/doctor) and the bubbletea TUI are
integration glue — exercised by the RPC round-trip tests and the mcp e2e smoke, not unit tests.

**WhatsApp adapter** (`regent-gateway/infra/whatsapp.rs`): Meta Cloud API webhook — same
`X-Hub-Signature-256` HMAC-SHA256 verification as Messenger, parses `entry[].changes[].value.
messages[]` text (skips status callbacks), builds the Cloud API messages request (bearer token,
phone-number-id in the path). 3 tests.

Chat platforms now: Telegram (poll) · Messenger · LINE · WhatsApp. Slack is the next candidate but
needs a contract tweak — its signature covers `timestamp:body` with a replay window, so `verify`
needs the timestamp header too.

**Verified:** `go vet`/`go test ./...` green · `cargo test -p regent-gateway` green (16) · clippy
clean (`-D warnings`).

## 2026-06-17 — security: P7 — TOCTOU-safe `0600` secret writes (`.env`)

Hardened how `regent setup` persists the API key, matching Hermes's `auth.json` write discipline.
`secureWriteFile` (`src/regent-cli/features/setup`) writes `$REGENT_HOME/.env` to a temp file created
with `O_EXCL` at `0600` (born owner-only, not via the umask), `fsync`s it, then **atomically renames**
over the target — closing the window a plain write-then-`chmod` leaves where the key is briefly
world-readable. `$REGENT_HOME` is tightened to `0700`. On Windows POSIX modes are advisory (the
user-profile ACLs already restrict access). The existing upsert (preserve other `.env` lines, replace
the key) is unchanged. 2 tests: content + atomic overwrite + no temp leftover + `0600` on POSIX, and
the upsert.

> This is hardening step #1 of the Hermes-parity secrets model (`.env`/config split + redacted logs
> are already in place). Step #2 — a `regent auth` credential pool that can also read the OS keychain
> / other tools' stores — remains a future slice (P7).

**Verified:** `go build`/`go vet` clean · `go test ./features/setup/...` green.

## 2026-06-17 — feat: P5 — chat-platform webhook adapters (Messenger, LINE)

Broadens platform support beyond Telegram (which already runs via long-poll) with a webhook adapter
family for push platforms.

- **`WebhookAdapter` contract** (`regent-gateway/domain/contracts.rs`): `verify(body, signature)` →
  `parse_webhook(body)` → `send_request(msg)`, plus a platform-agnostic `SendRequest {url, bearer,
  body}`. Parse/verify/build are **pure** — fully unit-testable without a token; only the network
  send needs live credentials.
- **Messenger** (`infra/messenger.rs`): `X-Hub-Signature-256` HMAC-SHA256 (hex) verification
  (constant-time), parses `entry[].messaging[]` text events, builds the Graph Send API request
  (bearer page token).
- **LINE** (`infra/line.rs`): `X-Line-Signature` base64-HMAC-SHA256 verification, parses
  `events[]` text messages routing on group→room→user id, builds the push API request.
- Signature checks use vetted crypto (`hmac`/`sha2`, base64/hex), never hand-rolled; missing/invalid
  signatures are denied (deny-by-default). 6 new tests (verify valid/invalid/missing, parse, build)
  per-platform.

Adding WhatsApp/Slack/etc. is now just another `WebhookAdapter`. Remaining wiring (follow-up): a
daemon HTTP-listener `/webhook/:platform` route (verify → parse → run turn → send reply) + per-
platform token config + a thin `SendRequest` sender.

**Verified:** `cargo test --workspace` green (44 suites) · clippy clean (`-D warnings`).

## 2026-06-17 — feat: P8 — `regent mcp serve` exposes the full catalog (memory + skills)

The MCP server now exposes Regent's **full** capability set, not just the core tools. The
`regent-mcp` bin builds the catalog from `$REGENT_HOME` — `core_catalog()` plus `register_memory_tools`
(store + graph) and `register_skill_tools` — so an MCP client sees memory and skills too. Session-
coupled tools (delegate, send_message, kanban) are deliberately omitted; they belong to a running
agent. Still `DenyAll` approval.

**Verified:** builds · `cargo test --workspace` green (44 suites) · clippy clean (`-D warnings`) ·
end-to-end smoke: `tools/list` returns 10 tools — `terminal`, `read_file`, `write_file`,
`search_files`, `memory`, `memory_search`, `session_search`, `skill_manage`, `skill_view`,
`skills_list`.

## 2026-06-17 — feat: P7 — `regent setup` wizard + `.env` loading

First-time setup, and the secrets path it depends on.

- **`regent setup`** (`src/regent-cli/features/setup`): picks a provider (validated against the
  known set) + default model, collects the API key (flag `--key`, else `REGENT_API_KEY`, else
  prompted), then writes the key to `$REGENT_HOME/.env` (0600, **upserted** so other lines survive)
  and a minimal `config.yaml` (only when absent — never clobbers an existing config). Non-interactive
  via `--provider/--model/--base-url/--key`.
- **`.env` loading** (`shared/rpc` `Spawn`): the CLI now merges `$REGENT_HOME/.env` into the daemon's
  environment when spawning it — skipping keys already exported (a real env var always wins). This is
  what makes the key `setup` writes actually reach the daemon (`REGENT_API_KEY`).

**Verified:** `go build`/`go vet` clean · smoke: `regent setup --provider groq --model … --key …`
writes a valid `config.yaml` + `.env`.

## 2026-06-17 — chore: move source under `src/`

Reorganized the tree so all source lives under `src/`: `crates/` → `src/crates/` (the 11 Rust
crates) and `regent-cli/` → `src/regent-cli/` (the Go CLI). Updated the workspace `members` paths in
the root `Cargo.toml` and the Go job paths in `.github/workflows/ci.yml`. Inter-crate `path` deps
(`../regent-*`) and the Orchustr path-dep (anchored at the unchanged root manifest) are unaffected;
`target/` stays at the workspace root. Build configs only — no code changes.

> Design docs under `docs/` still cite the old `crates/…` paths in places; they're historical/design
> records and weren't rewritten.

**Verified from the new layout:** `cargo test --workspace` green (44 suites) · clippy clean
(`-D warnings`) · `go build`/`go vet` clean in `src/regent-cli`.

## 2026-06-17 — feat: P7 — structured rolling logs (redacted) + `regent logs`

The daemon now writes structured logs to **both** stderr (the JSON-RPC stream owns stdout) and a
daily-rolling file under `$REGENT_HOME/logs/`, with the file writer wrapped so **secrets are
redacted before they hit disk**.

- **`RedactingWriter<W>`** (`regent-kernel/redact.rs`): a `std::io::Write` wrapper that runs
  `redact_secrets` on each write before delegating — a leaked key never lands on disk. +1 test.
- **Daemon logging** (`regent-daemon/infra/logging.rs`): a layered subscriber — stderr (ANSI) +
  a redacting `tracing-appender` daily file (`regent.log.<date>`), each with its own env filter.
  Returns the appender guard; the bin holds it for the process lifetime. Adds `tracing-appender`.
- **`regent logs [--follow]`** (Go): prints the newest rolling log file, `-f` streams appended
  lines.

**Verified:** `cargo test --workspace` green (44 suites) · clippy clean (`-D warnings`) · `go
build`/`go vet` clean.

## 2026-06-16 — feat: P8 — `regent mcp serve` (Regent as an MCP tool provider)

Regent can now expose its own tool catalog as an MCP server (or-mcp `NexusServer`), so it's a tool
*provider*, not only a consumer.

- **Core** (`regent-tools/infra/mcp_server.rs`): a server-side `StdioServerTransport` (reads this
  process's stdin / writes stdout — or-mcp's `StdioTransport` is client-only), `to_mcp_tool`
  (Regent `ToolDefinition` → `McpTool`, schema deserialized straight into the MCP schema type),
  and `build_server`/`serve_catalog` that register every catalog tool with a handler dispatching
  through `ToolCatalog` — **so the dangerous-command guard + approval path still apply**. 2 tests
  exercise the real JSON-RPC `tools/list` and `tools/call` via `handle_message` (no socket).
- **Entry point** (`regent-daemon` bin `regent-mcp`): serves the core catalog over stdio with
  `DenyAll` approval (a remote caller's dangerous shell command is blocked at the guard, not run).
  stdout is the MCP stream; logs go to stderr.
- **CLI** (`regent mcp serve`, Go): execs `regent-mcp` with inherited stdio so an MCP client can
  spawn it directly; `daemon.LocateBinary` generalizes the daemon locator (env override → sibling →
  PATH → cargo dev build). Passes the active profile's `REGENT_HOME`.

Exposing the *full* catalog (memory/skills) needs the composition root and is a follow-up.

**Verified:** `cargo test --workspace` green (44 suites) · clippy clean (`-D warnings`) · `go build`/
`go vet` clean · **end-to-end smoke:** piping a `tools/list` request to `regent-mcp` returns the live
catalog as MCP JSON-RPC.

## 2026-06-16 — feat: P7 — file-state checkpoints (snapshot / rollback)

`CheckpointStore` (`regent-tools/infra/checkpoint.rs`): snapshot a set of files before a risky edit,
then roll back to restore them — a botched edit (or a whole turn) is recoverable.

- `snapshot(label, paths)` copies each existing file's bytes under the store root and records which
  paths were *absent*; returns a checkpoint id.
- `rollback(id)` rewrites the saved bytes, and **deletes** any path that didn't exist at snapshot
  time (so a file the edit *created* is undone too).
- `list()` returns checkpoints newest-first. Filesystem-backed (`$REGENT_HOME/checkpoints/<id>/` +
  `manifest.json`), dependency-light (std::fs + serde + uuid). 3 tests: restore-modified,
  delete-created, list + unknown-id error.

**Verified:** `cargo test --workspace` green (43 suites) · clippy clean (`-D warnings`).

## 2026-06-16 — feat: P5 — daemon HTTP listener (REST ingress)

The daemon gains an **opt-in HTTP listener** (the P5 foundation, deferred from M5 per ADR-009) so
platform webhooks/REST clients can drive a turn without the stdio JSON-RPC transport.

- **Routes** (`regent-daemon/infra/http_listener.rs`): `GET /health` (open, for load balancers) and
  `POST /v1/chat` (`{session?, message}` → runs the turn, returns `{session, reply}` synchronously —
  `run_turn` yields the reply directly, so no out_tx correlation needed). The HTTP layer depends only
  on an injected `ChatService` trait, so the router is unit-tested with a stub (no socket): health
  open, bearer required + constant-time compared, turn round-trip, empty-message rejected.
- **Security (deny-by-default):** `/v1/chat` requires `Authorization: Bearer <token>`; the listener
  binds to **loopback** by default and **refuses to start without a token**
  (`regent-daemon/application/http_serve.rs`). Bind `0.0.0.0` deliberately to face a network.
- **Config:** new `[http]` block — `enabled` (false), `bind` (`127.0.0.1:7878`), `token` (required
  when enabled). Wired into the bin behind the flag.
- **Deps:** adds `axum` 0.8 (minimal features) + tokio `net`; `tower` as a dev-dep for router tests.

Platform-specific adapters (Discord/Slack/WhatsApp/Signal) and voice transcription plug in on top of
this ingress but need real bot tokens / a transcription provider — tracked separately.

**Verified:** `cargo test --workspace` green (43 suites) · clippy clean (`-D warnings`).

## 2026-06-16 — feat: P7 — secrets redaction at the logging boundary + CI pipeline

**Secrets redaction** (`regent-kernel/redact.rs`, security): `redact_secrets()` masks credential
*shapes* in any string before it's logged — the threat being a provider/HTTP **error body that
echoes our `x-api-key`/`Authorization`**. Masks known prefixes (Anthropic `sk-ant-…`, OpenAI
`sk-…`, OpenRouter `sk-or-…`, Slack `xoxb-/xoxp-/xapp-`, GitHub `ghp_/gho_/github_pat_`, JWT
`eyJ…`) keeping the recognizable prefix, plus the token right after `Bearer`. Deliberately
low-false-positive (only unambiguous shapes) and dependency-free. Wired into all three provider
error-body sites (`openai_compat`, `anthropic_chat` non-stream + stream). 6 tests incl.
ordinary-text-untouched and bare-prefix-not-masked.

**CI pipeline** (`.github/workflows/ci.yml` + `deny.toml`) — none existed; the roadmap wants it
immediately. Three jobs: **rust** (fmt-check · clippy · test, toolchain pinned via
rust-toolchain.toml), **supply-chain** (`cargo audit` + `cargo deny check` — advisories/licenses/
sources), **go** (build · vet · govulncheck). `deny.toml` allows only permissive licenses and
denies unknown registries/git sources.

> **CI caveat (needs your input):** Regent depends on Orchustr via a relative path
> (`../Orchustr/orchustr/…`), so the Rust jobs check out Orchustr as a sibling. Set the repo
> variable `ORCHUSTR_REPO` (and optionally `ORCHUSTR_REF`); until then the Rust jobs are skipped
> (Go still runs). For a private Orchustr, add a deploy key/token to its checkout step.

**Verified:** `cargo test --workspace` green (43 suites) · clippy clean · local code fmt-clean.
(CI workflow + cargo-deny/audit run on GitHub, not locally.)

## 2026-06-16 — feat: adaptive-thinking passthrough + named OpenAI-compatible providers

**Extended-thinking passthrough.** The kernel `ChatMessage` gains a `thinking_signature` slot (paired
with `reasoning`); the Anthropic adapter captures the thinking block's signature (non-streaming and
streaming) and **replays it verbatim** as the first block of the assistant turn — required for valid
multi-turn tool use with extended thinking. Enabled via `ChatRequest::with_thinking(budget)` /
`AgentConfig.thinking_budget` (off by default); when on, the request omits a custom temperature
(Anthropic forbids it). Unsigned reasoning is never replayed (it would fail validation). Not
persisted — only the in-turn most-recent thinking block needs replay. Tests: signature captured
(both paths), signed block replayed first, unsigned dropped, thinking param + temperature handling.

**Named providers.** `OpenAiCompatChatConfig` gains presets — `openai`, `openrouter`, `groq`,
`deepseek`, `together`, `ollama` (the adapter already served any OpenAI-compatible endpoint; these
make the common ones first-class). The daemon's `ProviderKind` adds the matching variants so
`provider: groq` (etc.) is selectable in config.yaml; an explicit `base_url` still overrides. Any
other OpenAI-compatible host works via `provider: openai` + `base_url`.

**Refactors (200-line MUST):** `implementations.rs` (331) → `openai_compat.rs` (170) +
`anthropic_chat.rs` (178) + shared `http.rs` (retry loop + truncate — also DRYs the duplicated retry
code). `request.rs` → `request.rs` + `messages.rs` (transcript translation). `stream.rs` tests moved
to `stream/tests.rs`. Daemon provider factory extracted from the bin into `provider_factory.rs`
(bin 198 → 172). All ≤200.

**Verified:** `cargo test --workspace` green (43 suites) · clippy clean.

## 2026-06-16 — feat: P6 orchestrator depth-2 + child-cancel propagation

Delegation can now nest one level deeper, and interrupting a parent aborts its running tools and
sub-agents.

- **Bounded depth-2** (`regent-agent/.../delegation/`): new `max_depth` (default 2). A child below
  the cap receives the leaf catalog **plus** its own `depth+1` `delegate_task` (so it can fan out
  once more); a child at the cap gets the leaf catalog only — the hard recursion stop. Enabled by
  making `ToolCatalog: Clone` (cheap — executors/hooks are `Arc`) so a child catalog = leaf + a
  deeper delegate tool. `DelegateTool::new` signature unchanged (call sites untouched).
- **Child-cancel propagation** (`regent-agent/.../agent/turn.rs`): the tool-dispatch `join_all` now
  runs inside the cancel `select!`. A cancel drops the in-flight dispatch future, which drops every
  tool — including delegated children (they're futures within that tree) — so cancellation
  propagates downward. Benefits all tools (e.g. a long terminal command), not just delegation.
- **Tests:** depth-cap unit tests (below-cap nests, at-cap stops, `max_depth=1` = leaf-only),
  depth-2 end-to-end (a child successfully delegates), and child-cancel (a slow tool is dropped
  mid-run, turn returns `Interrupted`).
- **Refactors (200-line MUST):** `delegation.rs` → `delegation/{mod,tool}.rs`; `agent.rs` (282) →
  `agent/{mod,turn}.rs` (struct/constructors vs. the turn loop). Behavior-preserving; all ≤200.

**Verified:** `cargo test --workspace` green · clippy clean.

> P5 platform breadth (Discord/Slack/Signal adapters, HTTP listener, cron→platform delivery, voice)
> and adaptive-thinking passthrough remain — they need a platform/credentials decision and a kernel
> thinking-signature slot respectively, tracked as their own slices.

## 2026-06-16 — feat: P6.4 board dispatcher wired into the daemon + AgentReviewer

The board dispatcher now runs as a daemon background loop (mirroring the cron loop), and the
`agent` review policy has a real implementation.

- **`AgentReviewer`** (`regent-agent/.../board/reviewer.rs`): runs the worker's result through a
  fresh agent (review source) with a strict verdict prompt, then maps the reply via a deterministic
  `parse_verdict` — first line starting `APPROVE`/`REJECT` wins; **anything ambiguous is a
  rejection** (never auto-approve on an unclear review). 5 parser tests.
- **`dispatch_pending(board, max)`** on `BoardDispatcher`: drains up to `max` claimable tasks per
  tick so one busy board can't starve the runtime. Integration test (cap honored, stops when dry).
- **Daemon loop** (`regent-daemon/.../board_dispatch.rs` + bin): opt-in via new `[board]` config
  (`enabled` **false by default**, `tick_interval_secs` 15, `max_per_tick` 4). Worker + reviewer run
  with `DenyAll` (no autonomous terminal/destructive actions). Autonomous execution and its token
  spend are never enabled silently.
- **Refactors (200-line MUST):** extracted the boot background loops (embedder attach, TTL purge,
  pending-write expiry) into `application/background.rs`, bringing the composition root back under
  200 (bin 198). Split `domain/entities.rs` (config schema + JSON-RPC types, two concerns) into
  `domain/config.rs` (144) + `entities.rs` (77, RPC only). Behavior-preserving; all import sites
  updated.

**Verified:** `cargo test --workspace` green (42 suites) · clippy clean.

## 2026-06-16 — feat: per-board review policy (human / agent / auto)

Each board now declares **how finished work reaches `done`** — a person approves (`human`,
default), a reviewer agent judges it (`agent`), or it self-approves (`auto`). The dispatcher reads
the policy after a clean run; unconfigured boards default to `human`, so existing tasks are
unaffected.

- **Schema** (`schema.rs`, v6→v7): new `boards(board PK, review_policy DEFAULT 'human',
  reviewer_agent, created_at)`. Additive.
- **Store** (`regent-store/infra/boards.rs`, new): `ensure_board`, `set_board_policy`, `find_board`,
  `board_policy` (defaults to `human` when unconfigured — the fail-safe). `ReviewPolicy { Human,
  Agent, Auto }` + `BoardRow` domain types (`parse` defaults unknown strings to `Human`). 4 tests.
- **Dispatcher** (`regent-agent/.../board/`): added a `Reviewer` trait + `ReviewVerdict`
  (Approve/Reject), injected via `BoardDispatcher::with_reviewer`. Clean run → land in `in_review`,
  then resolve by policy: `human` waits · `auto` → `done` · `agent` runs the reviewer (approve →
  `done`, reject → back to `in_progress` for rework, *not* auto-re-dispatched so a bad reviewer
  can't cause a retry storm). `agent` policy with no reviewer wired falls back to `human` (never
  auto-completes).
- **Refactor:** `board.rs` exceeded the 200-line MUST, so it's now a `board/` folder — `mod.rs`
  (contracts), `dispatcher.rs`, `runner.rs` (all ≤113 lines); the 7 dispatcher tests moved to
  `tests/board_dispatch.rs` (public-API integration). Behavior-preserving.

**Verified:** `cargo test --workspace` green (42 suites) · clippy clean.

## 2026-06-16 — feat: P6.3 board dispatcher + a review column (review-before-done)

**Kanban gains a review stage.** The board flow is now `todo → in_progress → in_review → done`,
with `blocked` reachable from any column. Work is **verified before it's marked done** — a worker
finishes and *submits*; a reviewer (human via the tool, or a future reviewer agent) *approves* →
done, or *rejects* → back to `in_progress`. This mirrors the memory write-approval gate: nothing
self-completes.

- **Store** (`regent-store/infra/kanban.rs`): added `transition_task(id, from, to)` — an atomic
  *guarded* move that only fires when the task is in the expected column (so you can't approve
  something that was never submitted). `set_task_status` stays for `block` (valid anywhere). +1 test.
- **`kanban` tool** (`regent-tools/infra/kanban_tools.rs`): the single `complete` action is replaced
  by the guarded review flow — `submit` (in_progress→in_review), `approve` (in_review→done),
  `reject` (in_review→in_progress). create / list / claim / block unchanged. 2 review-flow tests
  (incl. "approve from in_progress is refused").
- **Board dispatcher** (`regent-agent/application/board.rs`, P6.3): on a clean run the dispatcher
  now parks the task in `in_review` (it never auto-completes); failure still auto-blocks. Outcome
  status is `in_review | blocked`. Tests updated.

**Verified:** `cargo test --workspace` green · clippy clean.

## 2026-06-16 — feat: P5.2 daemon delivery + P6.2 kanban tool, both wired into sessions

**P6.2 — `kanban` worker tool** (`regent-tools/infra/kanban_tools.rs`): create / list (status
filter) / claim / complete / block over the shared board; claim is the store's atomic single-winner
UPDATE. 3 tests incl. single-winner-through-the-tool.

**P5.2 — daemon-native delivery:** `NotificationDelivery` sink (the connected surface *is* the
channel → a `send_message` becomes a `message.outbound` notification the CLI renders). Both
`send_message` and `kanban` are now registered in every session's catalog
(`session_manager/build.rs`); the bubbletea CLI renders `message.outbound` (`✉ delivered to …`).
Daemon delivery-sink unit test added.

**Fix — non-blocking embedder boot:** the daemon previously blocked startup on the ONNX model load
(P4.5), so `health` timed out on a fresh home / first run. `GraphMemory.embedder` is now a
late-bindable `OnceLock` with `attach_embedder(&self)`; the daemon serves immediately and the model
attaches from a background task (memory runs on FTS + graph until it binds). Verified: `regent
doctor` green on a **fresh** home (health round-trip OK).

**Verified:** `cargo test --workspace` → 155 passed · clippy clean · `go build/vet` clean ·
`regent doctor` green on a fresh home.

## 2026-06-16 — feat: P5.1 send_message delivery + P6.1 kanban board (first slices)

First foundational slices of two large phases — each self-contained and tested. (P5/P6 full breadth
— platform adapters, HTTP listener, orchestrator depth-2 — remains.)

**P6.1 — kanban board** (`regent-store/infra/kanban.rs`, schema v5→6): `kanban_tasks` table +
board-scoped CRUD. The load-bearing invariant is an **atomic claim** — a single conditional UPDATE
(`WHERE status = 'todo'`) so two workers never grab the same task. `create_task`, `list_tasks`
(board + optional status filter), `claim_task`, `set_task_status`, `find_task`. 3 tests incl.
single-winner race.

**P5.1 — `send_message` tool** (`regent-tools`): a `DeliverySink` contract (alongside
`ApprovalHandler`) the surface implements; a `send_message` tool that names a target and delivers
through the sink — the model sees the available targets in the schema, never a platform SDK.
`NoDelivery` fail-safe declines when nothing is configured. 4 tests (deliver, empty-text guard,
no-sink decline, schema lists targets).

**Verified:** `cargo test --workspace` green · clippy clean.

## 2026-06-16 — feat: retrieval eval harness (ml-pipeline principles, native Rust)

**Goal:** Formalize the retrieval regression evals into one reusable harness — the
`/ml-pipeline` work. Applied the transferable MLOps principles (versioned in-repo dataset, schema
validation before scoring, explicit pass/fail thresholds, per-class metrics, reproducibility via
logged params) **natively in Rust**; the Python MLOps stack (MLflow/Kubeflow/Feast) is out of scope
for a local agent (YAGNI).

**What was done:**
- **`regent-graph/application/evals.rs`** (new `pub mod evals`, 4 unit tests): pure metrics
  (`recall_at_k`, `mrr`); `GoldenCase` with an `EvalClass` label (Exact/Prefix/GraphHop/Synonym/
  Paraphrase/MultiEntity); `run_golden` validates the dataset (errors on empty query/expected —
  never silently skips), scores per class, returns an `EvalReport` with a `passes(min_recall,
  min_mrr)` gate.
- **Refactored both evals onto the harness** (behavior-preserving): `regent-graph`'s
  `golden_retrieval` (same 12 cases, same 0.75/0.60 thresholds, now with per-class reporting) and
  `regent-embed`'s real-model `fusion_eval` (recall@3). One metric implementation, two crates.

**Verified:** `cargo test --workspace` green · clippy clean · `cargo test -p regent-embed --
--ignored` → paraphrase recall@3 **0.00 → 1.00** through the shared harness.

## 2026-06-16 — feat: P4 memory write-approval staging (§10.2 human gate) + daemon refactor

**Goal:** A human-approval gate for long-term memory writes — the agent *proposes*, nothing reaches
the graph until a person approves (master-prompt §10.2/§10.5). Per design doc §4.

**What was done (each slice tested green):**
- **Store** (`regent-store/infra/pending.rs`, schema v4→5): `pending_memory_writes` table +
  `enqueue` / `list` / `take` (atomic read-and-remove) / `delete_expired` (per-row TTL). 3 tests.
- **Graph staging** (`regent-graph/application/staging.rs`): `stage_write` (validated at stage
  time — injection/garbage never even queues), `pending_writes`, `approve_write` (commits via the
  normal node path → dedup + embedding), `reject_write`, `expire_pending_writes`. 3 tests, incl.
  injection-refused-at-stage-time.
- **Daemon + CLI:** RPC `memory.pending` / `memory.approve` / `memory.reject`; `regent memory
  pending|approve|reject`; hourly expiry loop (a missed decision auto-rejects, never commits).
- **Routing note:** the queue is the control plane; routing background-review writes through it
  (config-gated) is the clean follow-up — the memory *tool* writes the bounded MEMORY/USER stores,
  not graph nodes.

**Refactor (§3 file-size MUST):** `dispatcher.rs` (410) and `session_manager.rs` (397) split into
folder modules — `dispatcher/{mod,session_ops,admin_ops}.rs` and
`session_manager/{mod,build,hooks,queries}.rs`, all ≤176 lines, behavior-preserving (child modules
reach parent-private fields/methods via `pub(super)`).

**Verified:** `cargo test --workspace` green (21 daemon tests) · clippy clean · `go build/vet` clean.

## 2026-06-16 — feat: P4 tri-modal memory (Graph + FTS5 + Vector), local ONNX embeddings

**Goal:** Fuse three retrieval lanes — graph 1-hop, FTS5 lexical, and a new semantic vector lane —
into one ranker that beats the FTS-only pipeline (and Hermes) on paraphrase recall and token
efficiency. Local-first, zero per-query cost. (User directive overriding the design's conditional
embedding gate.) See **ADR-013**.

**Result (measured, real model):** paraphrase recall@3 — **FTS+graph 0.00 → tri-modal 1.00**
(`cargo test -p regent-embed -- --ignored`, all-MiniLM-L6-v2).

**Slices (each tested green before the next):**
1. **Store vector lane** (`regent-store/infra/embeddings.rs`, schema v3→4): `node_embeddings`
   table (f32 BLOBs, `model_id`-keyed, `ON DELETE CASCADE`); `upsert_embedding`,
   brute-force-cosine `vector_search` (sub-ms at personal scale — no C ANN extension),
   `nodes_needing_embedding` backfill list. 5 tests.
2. **Embedding contract + generator:** kernel `EmbeddingProvider` trait; `regent-graph` embeds on
   node write + `backfill_embeddings` (best-effort — a model hiccup never loses a memory); new
   **`regent-embed`** crate wrapping `fastembed` (ONNX, all-MiniLM-L6-v2, 384-dim) behind the
   trait, offline after first download. 3 graph tests + 1 ignored real-model test.
3. **Fusion** (`regent-graph/application/retrieve.rs`): lexical + vector seed lanes merged by
   weighted RRF (cross-lane agreement accumulates), then graph 1-hop, then `trust × recency`.
   Additive — no embedder ⇒ original FTS+graph. 3 fusion tests (`tests/vector_fusion.rs`).
4. **Eval** (`regent-embed/tests/fusion_eval.rs`, ignored): recall@3 gate proving the vector lane
   lifts paraphrase recall over FTS-only.
5. **Daemon wiring + config:** composition root loads the embedder (graceful: model-load failure
   degrades to FTS+graph), attaches it to `GraphMemory`, backfills in the background;
   `memory.embeddings` config key (default on).

**7 memory types mapping:** the fused ranker is the External/Retrieval transport (tier 5) serving
the persistent tiers — Semantic (2), Episodic (3), Procedural (4) — into Working memory (1);
Prospective (7) stays in `regent-cron`; Parametric (6) is the model weights.

**Verified:** `cargo test --workspace` green · clippy clean · `cargo test -p regent-embed --
--ignored` → recall@3 0.00→1.00. **Deferred:** cross-encoder reranking (RRF+trust/recency is the
rerank; YAGNI until evals justify); ≥50-pair golden set (paraphrase superiority already proven).

## 2026-06-13 — feat: P2.3 model catalog + model.set + streaming failover

**What was done:**

- **Runtime model switching:** `SessionManager` now holds a `ProviderFactory` (`Fn(&str) ->
  Arc<dyn ChatProvider>`) + a mutable current model instead of a fixed provider. Each new session
  builds a provider for the current model. `set_model` switches it for **new** sessions only —
  existing sessions keep their model so their prompt cache stays valid (a mid-session switch would
  invalidate the cached prefix). The composition root builds the factory (capturing provider kind,
  key, base URL); the cron runner keeps a fixed default-model provider.
- **RPC surface:** `model.list` (catalog: Fable 5 / Opus 4.8 / Sonnet 4.6 / Haiku 4.5, with a
  `current` flag) and `model.set` (accepts any id — the catalog is a menu, not an allowlist).
- **CLI:** `regent model` (active), `regent model list` (catalog, `*` marks current),
  `regent model set <id>`.
- **`FallbackChat::complete_streaming`:** failover now preserves streaming — a provider is only
  abandoned if it fails *before emitting any delta* (once text reached the user, a mid-stream
  failure surfaces rather than duplicating output on another provider).

**Verified:** `cargo test --workspace` green (model.list/set test added) · clippy clean ·
`go build/vet` clean · CLI smoke: `model` / `model list` / `model set` all correct.

**Deferred — adaptive-thinking passthrough:** enabling Claude thinking requires capturing and
replaying thinking-block **signatures** on assistant turns to keep multi-turn tool use valid
(Anthropic 400s otherwise). The internal `ChatMessage` stores reasoning as plain text with no
signature slot, so this needs a kernel `ChatMessage` extension — tracked as a follow-up, not a flag.

## 2026-06-13 — feat: bubbletea TUI + half-block pixel banner

**Goal:** Build the real interactive TUI (deferred from P1.2, unblocked by P2.2 streaming) and fix
the banner so the wordmark reads as a crisp pixel grid.

**What was done:**

- **Banner redesign:** the "REGENT" wordmark is now a **half-block (`▀▄█`) pixel font** — a
  hand-authored 5×7 glyph set scaled 2× and rendered with the silver gradient. (A braille attempt
  rendered muddy because a 5×7 font doesn't align to braille's 2×4 cells; half-blocks map one
  source pixel per cell, so letters stay legible and width-stable in every terminal.)
- **`shared/ui` split (architecture):** `ui.go` keeps the palette + panel/label helpers; the
  braille/half-block rasteriser, the king mark, and the banner moved to `shared/ui/art.go`.
- **bubbletea chat** (`features/chat/{chat.go,view.go}`): scrollable transcript (viewport),
  persistent input box (textinput), thinking spinner, live-typed replies from `message.delta`,
  tool-activity lines, inline y/N approval, Ctrl-C → `turn.interrupt`, `/quit` to exit. Daemon
  notifications/responses arrive as `tea.Msg`s through a re-issued `listen` command over
  `rpc.Client.Notifications`. Deps: `charmbracelet/bubbletea` v1.3.10 + `bubbles` v1.0.0.
- **`ui.EnableVT()`** moved to the cobra root so non-TUI subcommands keep ANSI on legacy Windows
  consoles (bubbletea manages its own terminal).

**Verified:** `go build/vet/test ./...` clean; banner render confirmed legible. Interactive TUI
needs a real TTY, so end-to-end click-through wasn't automated here.

**ADR:** ADR-012 amendment #2 updated — bubbletea adopted (was "deferred").

## 2026-06-13 — feat: P2.2 end-to-end streaming (SSE → message.delta → live CLI)

**Goal:** Stream assistant text token-by-token from the model all the way to the CLI, so replies
type out live. This is the path that makes a richer TUI (bubbletea) worthwhile — deferred in P1.2.

**What was done:**

- **`ChatProvider::complete_streaming`** (new trait method): invokes an `on_delta` callback per
  text fragment, returns the fully-accumulated response. Default impl is non-streaming (calls
  `complete`, emits once) so `OpenAiCompatChat` and scripted test providers satisfy it for free.
- **`AnthropicChat` SSE streaming** (`stream_once`): `"stream": true`, `reqwest` `bytes_stream`,
  newline-framed SSE parsing, single attempt (a partial stream can't be safely replayed).
- **`StreamAccumulator`** (pure, 2 tests): folds `message_start`/`content_block_*`/`message_delta`
  events into a `ChatResponse` — text deltas forwarded live, `input_json_delta` fragments
  reassembled into tool-call arguments, thinking deltas → reasoning, usage rolled up.
- **Anthropic adapter refactor (architecture):** the >200-line `anthropic_adapters.rs` split into
  `infra/anthropic/{request,response,stream}.rs` + `mod.rs`, each focused and under the size
  guideline (per the clean-architecture rule).
- **Agent delta sink:** `Agent::with_delta_sink(DeltaSink)`; when set, the turn loop calls
  `complete_streaming` (still inside the Ctrl-C `select!`), else `complete`.
- **Daemon wiring:** `SessionManager` attaches a sink that emits `message.delta` notifications
  (session id resolved from the same `OnceLock` cell as the tool/approval hooks).
- **CLI live render:** `regent chat` prints deltas as they arrive (silver, one open region),
  closes the region cleanly around tool-activity lines, and suppresses the final reprint when the
  reply already streamed.
- **Workspace:** added `reqwest` `stream` feature + `futures` to `regent-providers`.

**Verified:** `cargo test --workspace` green · clippy clean · `go build/vet` clean · E2E smoke in
Anthropic mode (dummy key) returns a graceful **401** through the streaming path — well-formed
request, clean error surfacing; real key needed only to see live tokens.

**Deferred (rest of P2):** bubbletea TUI (now unblocked by real deltas) · model catalog /
`model.set` · adaptive-thinking passthrough · Anthropic provider in the failover chain.

## 2026-06-13 — feat: P2.1 native Anthropic Messages provider + prompt-cache breakpoints

**Goal:** Begin P2 (loop/providers). Add a native `anthropic_messages` provider mode so Regent can
talk to Claude over the real Messages API (`POST /v1/messages`) instead of only OpenAI-compatible
endpoints — with prompt-cache breakpoints on the stable prefix, per the claude-api guidance.

**What was done:**

- **`regent-providers/infra/anthropic_adapters.rs`** (pure, 8 unit tests): translates Regent's
  OpenAI-style internal transcript ↔ the Anthropic block format.
  - Request: `system` as a separate cacheable text block; assistant `tool_calls` → `tool_use`
    blocks (arguments JSON-string → parsed object); tool results → `tool_result` blocks collapsed
    into one `user` turn so role alternation holds; `max_tokens` defaulted (Anthropic requires it).
  - **Cache breakpoints:** one `cache_control: {type:"ephemeral"}` on the last system block (or the
    last tool when there's no system) — render order is tools → system → messages, so this caches
    the entire stable tools+system prefix.
  - Response: `text`/`thinking`/`tool_use` blocks → content/reasoning/`ToolCall`; refusal
    `stop_reason` surfaces a placeholder instead of an empty turn; usage rolls
    `input + cache_read + cache_creation` into the prompt total.
- **`AnthropicChat` / `AnthropicChatConfig`** (`regent-providers/infra/implementations.rs`): raw-HTTP
  provider (no official Anthropic Rust SDK) with `x-api-key` + `anthropic-version` headers, default
  base `https://api.anthropic.com`, sharing `or-core` retry/backoff and the `ChatProvider` contract.
- **Daemon provider selection:** `ModelConfig.provider` (`ProviderKind`: `anthropic` default |
  `openai`), `REGENT_PROVIDER` env override; the composition root builds `AnthropicChat` or
  `OpenAiCompatChat` accordingly. Anthropic mode defaults the base URL to api.anthropic.com; openai
  mode keeps the openrouter default.

**Verified:** `cargo test --workspace` green (8 new adapter tests) · clippy clean.

**Deferred (rest of P2):** streaming (`messages.stream` → `message.delta` notifications, the
bubbletea trigger) · model catalog / `model.set` · adaptive thinking passthrough · provider failover
chain wiring for the Anthropic provider.

## 2026-06-13 — chore: relocate CLI to regent-cli/ + visual-identity polish

- **Folder rename:** `apps/cli/` → **`regent-cli/`** (repo root), per user directive; orphaned
  `apps/` tree removed. Go module path unchanged (`regent/cli`), so no import churn. Go tests
  re-verified green in the new location.
- **Visual identity rework** (`regent-cli/shared/ui/ui.go`):
  - Banner is now a **vertical silver gradient** (bright→dim across the 256-color grey ramp),
    matching the Hermes wordmark treatment in Regent's palette.
  - The kneeling-king mark is now **rasterised from vector strokes** (crown + bowed head +
    diagonal back + horizontal thigh + two separated legs with a triangular negative space) and
    **packed into braille** for a dotted pixel-grid look. Teal crown, uniform bright-silver body.
  - Panel outline switched to **silver** with the title set into the top border; width is measured
    ignoring ANSI codes so the right edge aligns on every row (fixes the earlier ragged border).
  - Session ID truncated in the panel to keep the TUI tidy.
- **bubbletea:** explicitly deferred to P2 (token-by-token streaming) — see ADR-012 amendment.
  P1.2 chat stays on the plain render loop.

## 2026-06-13 — feat: P1.2 Go CLI (`regent`) + visual identity + warm persona

**Goal:** The user-facing CLI plane (ADR-012): a Go binary that spawns `regent-daemon` as a
child process and speaks JSON-RPC 2.0 over stdio. Plus the user-mandated identity: Hermes-style
welcome screen with a "REGENT" pixel banner, a 2D pixel kneeling-king mark, silver/teal palette,
outlined info panel with bold/normal text mix, and a kind/thoughtful/warm agent persona with
light emoji use.

**What was done:**

- **Go toolchain**: go1.26.2 installed per-user (zip distribution → `~\.go-toolchain`; no admin).
- **`apps/cli/` Go module** (`regent/cli`, cobra v1.10.2), canonical clean-arch tree applied
  literally per ADR-012:
  - `shared/rpc/` — JSON-RPC client: `Spawn` (daemon child process over stdio),
    demux goroutine routing responses by id and fanning notifications onto a channel,
    `Call`/`CallAsync`. 3 unit tests against an in-process fake daemon (id routing,
    notification ordering, error surfacing).
  - `shared/daemon/` — daemon binary discovery (`REGENT_DAEMON_PATH` → CLI sibling → PATH →
    cargo target walk-up) and profile→home mapping (`-p name` → `~/.regent-profiles/<name>`;
    default honors `$REGENT_HOME`).
  - `shared/ui/` — the visual identity: teal/silver ANSI palette, "REGENT" pixel banner,
    kneeling-king pixel mark (teal crown, silver figure), outlined `Panel` with the title in
    the top border (visible-width aware around ANSI codes), bold `Header`/`Label` + normal
    `Note` text mixing, Windows VT enablement (stdlib syscall, no deps).
  - `features/chat/` — `regent` / `regent chat`: welcome screen (banner + outlined panel:
    king left, Session/Commands/Skills info right), prompt loop with teal `❯`, tool activity
    lines from `tool.start/complete`, inline y/N approval over `approval.request/respond`,
    Ctrl-C → `turn.interrupt` (never process exit), PowerShell-pipe BOM tolerated.
  - `features/sessions|cron|inspect|doctor` — `sessions list/search`, `cron list/add/remove`,
    `model`, `skills`, `config`, `doctor` (daemon binary, REGENT_HOME, API key warn,
    health + config.get round-trips), `version`.
- **Warm persona** — `BASE_PROMPT` in both composition roots (`regent-daemon` session manager,
  `regent-gateway` bin) rewritten: kind, thoughtful, warm, 1–3 well-placed emojis, capability
  and directness preserved underneath.
- **E2E verified**: `regent doctor` green against the real daemon (spawn → health → config.get
  → clean EOF drain); `regent chat` welcome screen renders the full identity and `/quit` exits.

**Verified:** `go build/vet/test ./...` clean (3 rpc tests) · `cargo test --workspace` 110/0 ·
clippy clean.

**Deferred:** bubbletea interactive render (lands with P2 streaming deltas — plain loop covers
P1 round-trip/approval/interrupt) · `sessions resume` into chat · skill slash commands in CLI ·
named-pipe attach mode.

## 2026-06-13 — feat: P1.1 regent-daemon crate (JSON-RPC 2.0 stdio server)

**Goal:** Implement the `regent-daemon` crate — the composition root that replaces the in-process
REPL with a long-lived JSON-RPC 2.0 process that any surface (Go CLI, Telegram gateway, future
TUI) can attach to over stdio.

**What was done:**

- `crates/regent-daemon/` — new workspace crate: 3-layer clean architecture (domain / application /
  infra), `bin/regent-daemon` binary.
- **Domain layer** (`src/domain/`):
  - `entities.rs` — `DaemonConfig` (additive serde defaults, `_config_version`), `RpcRequest`,
    `RpcResponse`, `RpcOutcome`, `RpcNotification`, `RpcErrorBody`, `ok_response`/`err_response`
    helpers, `ModelConfig`, `ContextConfig`, `MemoryConfig`, `CronConfig`.
  - `errors.rs` — `DaemonError` (From impls for `io::Error`, `serde_json`, `serde_yaml`,
    `RegentError`, `StoreError`).
  - `contracts.rs` — `OutboundTx = mpsc::UnboundedSender<String>`.
- **Application layer** (`src/application/`):
  - `session_manager.rs` — `SessionManager` (create/resume/run_turn/interrupt/resolve_approval/
    list/search/drain); `RpcApprovalHandler` (sends `approval.request` notification, blocks on
    oneshot, times out after 120 s → Deny); `SessionEntry` (Arc-per-session agent mutex +
    `CancellationToken` interrupt + approval oneshot).
  - `dispatcher.rs` — `Dispatcher` routes all v1 methods: `health`, `commands.list`,
    `session.create`, `session.resume`, `session.list`, `session.search`, `prompt.submit`
    (spawned task → `turn.started` + `message.complete` notifications), `turn.interrupt`,
    `approval.respond`.
- **Infra layer** (`src/infra/`):
  - `config_loader.rs` — `load_config(regent_home)`: reads/creates `config.yaml`, additive
    serde fill, version-mismatch warning; `expand_tilde` helper; 3 inline tests.
  - `transport.rs` — `StdioTransport` (async line reader over tokio stdin); `spawn_write_loop`
    (dedicated tokio task draining mpsc → stdout; eliminates stdout locking).
- **Composition root** (`src/bin/regent-daemon.rs`) — wires all 9 crates: config.yaml →
  store → graph → skills → provider → session_manager → dispatcher → stdio loop; cron tick
  loop; graceful shutdown drain; tracing writes to stderr (stdout is the JSON-RPC channel).
- **Additive store method**: `Store::list_sessions(limit)` added to `regent-store`.
- **Workspace changes**: `crates/regent-daemon` added to `[workspace] members`; `serde_yaml = "0.9"`
  and `tokio io-std` feature added to workspace deps.
- **Tests** (`tests/daemon_basics.rs`): 15 integration tests covering RPC type round-trips,
  session create/list/resume/run_turn/interrupt, approval no-op, and dispatcher routing
  (health, unknown method, session create + list, commands.list). All 105 workspace tests pass
  (87 pre-P1.1 + 18 new daemon tests).

**Gap closure (same day, after re-check against ADR-011 / p1-daemon-design.md):**

- **Methods added:** `skills.list` (via new `SessionManager::skills_list`), `model.get` (via
  `SessionManager::model`), `config.get` (config snapshot wired with `Dispatcher::with_config`),
  `cron.list` / `cron.add` / `cron.remove` (job repo wired with `Dispatcher::with_cron`;
  `Schedule::parse` errors surface as `-32602`).
- **Notifications completed:** `turn.complete` (success and non-interrupt failure) and
  `turn.interrupted` (matched on `RegentError::Interrupted`) now emitted by `prompt.submit`;
  `tool.start` / `tool.complete` emitted by a new `RpcToolHook` (`DispatchHook` impl) attached to
  every session catalog — the ADR-011 event surface the CLI renders as activity lines.
- **Config strictness:** `deny_unknown_fields` on every config struct — a typo'd key is now a
  hard load error, never a silent default (per p1-daemon-design.md).
- **Graph TTL purge loop** spawned in the bin (hourly, `spawn_blocking` off the runtime).
- New tests: config unknown-key rejection, model.get/skills.list, config.get round-trip,
  cron add→list→remove (+ bad-schedule error), prompt.submit notification stream order
  (`turn.started → message.complete → turn.complete → response`). **Workspace: 110 passed /
  0 failed; clippy clean.**

**Still deferred (by design, with phase homes):** named-pipe/socket attach transport (P1.2,
lands with the Go CLI's attach mode) · `model.set`/`config.set` (P2 — cache-aware model switch
starts a new session) · `clarify.request/respond` (P3, lands with the clarify tool) · curator
loop + episode-on-session-end (P4) · `regent doctor` `.env` lint (P1.2, it is a CLI command) ·
skill slash-command resolution (P1.2, CLI-side via `commands.list` + `skills.list`).

## 2026-06-12 — docs: P1 + P4 design documentation (CLI plane, daemon, memory/retrieval)

**Goal:** Pre-implementation design documentation for P1 (CLI plane) and P4 (memory/retrieval
completion). Crystallizes constraining decisions into ADRs and detailed design specs so that
implementation can proceed without revisiting architecture choices at each phase.

**What was done:**

- `docs/adr/ADR-011-daemon-json-rpc.md` — `regent-daemon` JSON-RPC 2.0 IPC design: two
  transport modes (stdio child-process + named pipe/socket attach); v1 method surface
  (`session.*`, `prompt.submit`, `model.*`, `config.*`, `skills.list`, `commands.list`,
  `cron.*`, `health`) + notification surface (`turn.*`, `tool.*`, `message.*`,
  `approval.*`, `clarify.*`) frozen at P1.3; single `config.yaml` loader with
  `_config_version` + additive reconcile (`.env` secrets-only; `regent doctor` lints
  behavioral `.env` keys); daemon-hosted loops (agents, cron, curator, TTL purge) with
  graceful shutdown drain; `regent-repl` retirement on P1.3 parity.
- `docs/adr/ADR-012-go-cli-plane.md` — Go CLI at `apps/cli/` applying the canonical
  clean-arch tree literally (cobra + bubbletea; `app/` root, `features/[subcommand]/`,
  `shared/` render primitives); streaming render contract (activity lines, inline approval
  modal, Ctrl-C → `turn.interrupt` over RPC); shared command registry from daemon
  (`commands.list` — CLI/gateway/TUI single source of truth); `-p <name>` profile
  isolation; long-tail subcommands ship with owning phase (no stubs in P1).
- `docs/p1-daemon-design.md` — `regent-daemon` crate internals: `domain/application/infra`
  layout (ADR-007 applied); transport-agnostic JSON-RPC dispatcher via two mpsc channels;
  `SessionEntry` lifecycle (`create/resume/interrupt/graceful-drain`); `config.yaml` schema
  skeleton + serde strict-mode + additive reconcile; full crate wiring table (which of the
  9 existing crates the composition root wires and how); `regent-repl` feature-parity
  checklist (the P1.3 gate — every REPL capability that must be reachable via `regent chat`
  before `regent-repl` is retired).
- `docs/p4-memory-retrieval-design.md` — Memory and retrieval completion: current M2 FTS5
  hybrid pipeline recap (OR-of-prefixes → BM25 seeds → 1-hop expansion → reciprocal-rank ×
  trust × recency); the embedding gate decision (sqlite-vec adopted only if paraphrase eval
  class drops below recall@5=0.75; test methodology and fusion design if gate triggers);
  golden set expansion to ≥50 pairs + trajectory eval format + gates; write-approval staging
  (`ApprovalQueue` domain contract, `pending_memory_writes` store table, TTL auto-reject);
  episode-on-session-end design for the P1 daemon's graceful-drain path.

**No code written, no builds executed.**

## 2026-06-12 — Hermes re-study (gap analysis) + full next-step roadmap

- `docs/hermes-study/10-gap-analysis.md` — post-M6 parity matrix against the full Hermes repo
  (84 tool files, 89 agent modules, ~30 CLI subcommands, 20+ platforms): done / partial /
  missing / deliberately-not-ported, each gap mapped to a phase.
- `docs/next-steps.md` — **the active roadmap** to complete Hermes parity in Regent's own
  architecture: P1 **CLI plane first** (regent-daemon JSON-RPC + Go `regent` CLI + single
  config.yaml loader + profiles), then P2 loop/providers (anthropic mode, streaming, catalog),
  P3 core tool parity, P4 memory/learning completion, P5 gateway breadth, P6 multi-agent
  (kanban, orchestrator delegation), P7 ops/security/CI, P8 ecosystem (mcp serve, TS surfaces,
  ACP). Includes the two Orchustr upstream windows (or-conduit tool-calls; or-colony caps) and
  standing rules binding every phase to the invariants ledger.

## 2026-06-12 — M6 edges: MCP via or-mcp, docker/ssh terminal backends, dispatch hooks

**Goal:** M6 per the proposal (§8): MCP client integration, sandbox backends, plugin seam.

**What was done (ADR-010):**

- **MCP integration** (`regent-tools/infra/mcp_tools.rs`) on Orchustr's **or-mcp**:
  `register_mcp_http(catalog, url, ns)` discovers a server's tools and registers them namespaced
  (`{ns}_{tool}`, toolset `mcp-{ns}`) with schemas carried into the model-facing definitions;
  dispatch round-trips through the client; upstream failures return as `{"error": …}` JSON;
  collisions reject loudly. Send-bound mismatch in or-mcp's native-async trait solved by boxing
  the invoker at the concrete client site (`McpInvoker`).
- **Terminal backends**: new `TerminalBackend` domain contract + `LocalBackend` /
  `DockerBackend` / `SshBackend` infra (CLI-shelling, pure unit-tested argv builders),
  `REGENT_TERMINAL_BACKEND` selection, `core_catalog_with_terminal()`. The terminal tool keeps
  guard/approval/truncation and reports its backend.
- **DispatchHook** observer seam on the catalog (before/after every executed dispatch, error
  results included; unknown tools/bad args never fire hooks).
- 6 new tests (MCP register/round-trip/failure/collision, hook observation, argv shapes,
  backend-env parsing).

**Verified:** `cargo test --workspace` → 87 passed / 0 failed; clippy clean; Rust 1.96.0.

## 2026-06-12 — M5 gateway: adapter contract, auth + pairing, /stop bypass, approval-over-chat, Telegram

**Goal:** M5 per the proposal (§8): the messaging surface with the Hermes invariants enforced in
harness code.

**What was done:**

- **New crate `regent-gateway`** (clean-arch internal; ADR-009):
  - domain: `MessageEvent`/`OutboundMessage`/`build_session_key` (the Hermes
    `agent:main:{platform}:{chat}` convention), the single **command registry** (`/help /new
    /stop /approve /deny /pair` + aliases; help text generated from it), `AuthPolicy` —
    default-deny evaluation (allow-all → allowlist → paired), one-time pairing codes; contracts:
    `PlatformAdapter` (pull) + `ConversationHandler` (agent side, cancellable).
  - application: `GatewayRunner` — dispatch order auth → commands → conversation; unknown users
    can only redeem pairing codes; one running turn per session with explicit busy reply;
    `/stop` cancels the in-flight turn (bypassing the busy guard); `/new` cancels + resets the
    session. `ApprovalRouter` + `ChatApprovalHandler`: dangerous tool actions prompt the chat and
    block on `/approve`//`/deny` with **deny on timeout** (never proceed by default).
  - infra: **Telegram adapter** — long-poll `getUpdates` with offset tracking, `sendMessage`;
    parse/build as pure unit-tested functions.
  - bin `regent-gateway`: full composition root — per-chat agents (graph memory, skills,
    delegation, background review, chat-bound approval handler), pairing state persisted to
    `gateway-auth.json`, operators from `REGENT_TELEGRAM_ALLOWED_USERS`.
- `Agent::reset_interrupt` — cancelled tokens re-arm per turn (long-lived gateway sessions).
- 10 new tests: command registry resolution/help, auth + pairing flow (deny → code → paired →
  round-trip), `/stop` bypasses busy guard and interrupts the turn (then guard releases),
  approval-over-chat approve path AND timeout-deny path, Telegram wire formats.

**Verified:** `cargo test --workspace` → 83 passed / 0 failed; clippy clean (one
guard-across-await restructured); Rust 1.96.0.

**M5 exit criteria status:** message round-trip ✅ (mock-adapter; live Telegram needs only a bot
token) · approval over chat ✅ · `/stop` bypasses guards ✅. Webhook/REST adapters deferred to the
daemon milestone (they belong with the HTTP/JSON-RPC listener).

## 2026-06-12 — Rust 1.96 upgrade + M4: cron (prospective memory) & delegation

**Goal:** Upgrade to latest stable Rust globally and in-project, then M4 per the proposal (§8):
`regent-cron` with the Hermes hardening invariants + parallel leaf delegation.

**What was done:**

- **Toolchain:** global rustup default 1.87 → **stable 1.96.0**; project pinned via new
  `rust-toolchain.toml` (clippy+rustfmt components); workspace `rust-version` bumped to 1.96.0
  (1.87 toolchain kept installed — Orchustr's checkout pins it). Fixed the three new 1.96 lints
  (two collapsed into now-stable let-chains, one checked division). 65/65 tests re-verified
  before M4 work began.
- **New crate `regent-cron`** (prospective memory, clean-arch internal; ADR-008):
  - domain: `Schedule` (`30m/2h/1d`, `daily HH:MM`, `@epoch` one-shot; parse + next-fire
    semantics unit-tested), `CronJob`, `JobRepository`/`JobRunner` contracts, RAII `TickGuard`.
  - application: `Scheduler::tick` — file tick lock (skip when held; stale lock broken after
    10 min), **hard timeout** per run (default 180 s; timed-out jobs still advance), catch-up
    clamp (period/2 ∈ [120 s, 2 h]; one-shot grace 120 s; missed-beyond-window → SkippedCatchup,
    never run late), one-shot retirement (disabled, never deleted).
  - infra: `FsJobRepository` (`jobs.json` + `.tick.lock` via atomic create_new).
  - 6 tests incl. the M4 exit criterion: due job fires exactly once under the tick lock; hard
    timeout aborts a 30 s runner in ~1 s.
- **Delegation** (`regent-agent/application/delegation.rs`): `delegate_task` tool — single goal
  or parallel `tasks[]` through `buffered(3)` (bounded + order-preserving), children are leaf
  agents (own session/budget 50, task brief + optional shared context only, leaf catalog without
  delegate/memory), per-child failure isolation. 2 tests incl. the M4 exit criterion: ordered
  results with a failing middle child isolated, each child in its own 2-row session.
- **`AgentJobRunner`** (`application/cron_runner.rs`): cron jobs run a fresh agent — source
  `cron`, no graph memory, no background review (the Hermes skip_memory rule).
- **REPL:** `delegate_task` registered (leaf catalog = core tools), cron scheduler loop spawned
  (30 s tick over `~/.regent/cron/jobs.json`, outcomes printed).
- or-colony adoption evaluated and deferred with reasons recorded (no concurrency cap,
  fail-fast aggregation) — ADR-008; upstream-then-adopt remains the path.

**Verified:** `cargo test --workspace` → 73 passed / 0 failed; clippy clean; Rust 1.96.0.

**M4 exit criteria status:** cron job fires once under tick lock w/ hard cap ✅ · parallel leaf
delegation returns ordered results ✅.

## 2026-06-12 — M3 learning loop + workspace-wide clean-architecture layout

**Goal:** M3 per the proposal (§8): skills loader + progressive disclosure + slash commands,
background review fork, curator + usage telemetry. Plus the user mandate: ALL crates follow
feature-based clean architecture internally (ADR-007).

**What was done:**

- **Clean-architecture migration (all 6 existing crates, behavior-preserving):**
  kernel → `types/` + `contracts/`; store/providers/tools/agent/graph → `domain/` +
  `application/` + `infra/` (entities + contracts + pure rules in domain; orchestrators/use
  cases in application; SQL/HTTP/process/fs in infra). Public APIs unchanged via lib.rs
  re-exports; `docs/architecture-mapping.md` updated with the layering contract.
- **New crate `regent-skills`** (procedural memory, agentskills.io-compatible, clean-arch from
  birth): `SkillRepository` contract (domain) + `FsSkillRepository` (infra: SKILL.md +
  hand-rolled frontmatter codec — no YAML dep — + `.usage.json` telemetry sidecar + `.archive/`);
  `SkillLibrary` use cases (progressive disclosure list→view→file with path containment,
  create/patch with hardline standards: name `[a-z0-9-_]`, description ≤60 chars ending with a
  period; archive refuses pinned); **curator** (`curate()`): agent-created + unpinned only,
  idle → stale → archive, never deletes; `REVIEW_SYSTEM_PROMPT` (versioned prompt).
- **Skill tools** in regent-tools/infra: `skills_list`, `skill_view` (full content, no
  pagination), `skill_manage` (create/patch/archive) via `register_skill_tools`.
- **Background review fork** (`regent-agent/application/review.rs`): after each successful turn,
  a whitelisted sub-agent (memory + skill tools only, max 8 iterations, source `review`,
  compression off, cannot recurse) reviews a conversation snapshot and persists learning.
  Fire-and-forget with a takeable JoinHandle for graceful shutdown/tests.
- **REPL**: skills library under `~/.regent/skills`, skills index in the frozen prompt (stable
  tier), skill **slash commands** (`/name task` → skill body injected as the user message,
  cache-safe, `record_use` telemetry), live learning loop enabled, review awaited on exit.
- New tests: skills library behavior (6 — disclosure, containment, hardline standards, patch
  telemetry, curator stale→archive with pinned/user immunity), frontmatter codec (2), learning
  loop (2 — review persists memory while the main conversation stays untouched; **agent-created
  skill persists & loads next session** = the M3 exit criterion).

**Verified:** `cargo test --workspace` → 65 passed / 0 failed; clippy clean.

**M3 exit criteria status:** skill created by agent persists & loads next session ✅ · curator
archives stale fixture skill ✅ (`library_behavior.rs`) · progressive disclosure + slash
commands ✅ · background review fork ✅.

## 2026-06-12 — M2 graph memory: nodes/edges/FTS5, bounded stores, hybrid retrieval, episodes

**Goal:** M2 per the proposal (§5/§8): native graph memory on SQLite + FTS5, the bounded `memory`
tool with Hermes semantics, recall tools, episode capture, and the cache-stability proof.

**What was done:**

- `regent-store` schema **v3**: `nodes` (kind, name, content, provenance, trust, session_id,
  TTL, access telemetry, unique `content_hash`), `edges` (unique src/dst/relation, weighted),
  `nodes_fts` FTS5 with sync triggers. New `graph.rs` persistence primitives: insert (idempotent
  by hash), find/by-kind, update/delete (edge cascade), upsert_edge, bidirectional neighbors,
  FTS match, access touch, TTL purge.
- New crate **`regent-graph`** (ADR-006): `GraphMemory` engine —
  - *Write policy*: injection-marker + invisible-unicode scanning, size caps, deterministic
    FNV-1a dedup hash scoped by kind+name.
  - *Provenance → trust*: user_stated 1.0 / agent_inferred 0.7 / tool_output 0.4 / web_content 0.3.
  - *Bounded prompt stores* (Hermes MEMORY/USER): add/replace/remove with unique-substring
    matching, hard char budgets (2,200 / 1,375) that error with current entries instead of
    auto-compacting, duplicate no-ops, `render_prompt_block()` frozen-snapshot rendering with
    usage headers and `§` delimiters.
  - *Hybrid retrieval*: OR-of-prefixes FTS5 query (stopword-stripped — fixed the implicit-AND
    zero-hit failure), BM25 seeds → bounded 1-hop expansion → reciprocal-rank × trust × recency
    scoring, access-telemetry touch, provenance-quoted "data, NOT instructions" rendering.
  - *Episodes*: `record_episode(session, summary)` anchor nodes.
- **Golden retrieval eval** (`tests/golden_retrieval.rs`): fixed knowledge graph + 12 query→
  expected pairs as a regression gate — **recall@5 = 1.00, MRR = 0.79** (gates 0.75 / 0.60);
  expansion-beats-lexical and telemetry tests alongside. Entry-semantics suite (6 tests) covers
  budget overflow with entries listed, replace-overflow, ambiguous/missing substrings, duplicate
  no-op, target isolation, snapshot format, and injection rejection at the boundary.
- `regent-tools`: `memory`, `memory_search`, `session_search` tools via `register_memory_tools`
  (catalog-registered like any tool; blocking graph calls bridged off the runtime).
- `regent-agent`: optional `with_graph_memory` — compression now records the evicted summary as
  an **episode node** tied to the parent session (recallable after the transcript is gone). New
  integration tests: memory writes mid-turn leave every API call's system prompt byte-identical
  while the write lands immediately and surfaces in the *next* session's snapshot; compression
  episode capture + retrieval.
- REPL: graph memory wired — snapshot block in the frozen prompt, memory toolset registered.

**Verified:** `cargo test --workspace` → 57 passed / 0 failed; clippy clean.

**M2 exit criteria status:** golden-set eval gates ✅ (recall@5 1.00 ≥ 0.75, MRR 0.79 ≥ 0.60) ·
cache-stability test (byte-identical prefix across turns) ✅ · memory tool budget semantics ✅ ·
session_search ✅ · frozen snapshot rendering ✅.

## 2026-06-12 — M1 hardened loop: fallback chain, compression + lineage, turn ledger

**Goal:** M1 per the proposal (§8): provider failover, run reproducibility, context compression.
Plus: TypeScript formally re-scoped to later surface work only (proposal amendment item 4 —
dashboard/desktop/optional Ink TUI at M5+, all JSON-RPC clients; never in the core path).

**What was done:**

- `regent-store` schema **v2**: `sessions.system_prompt` (frozen prompt persisted per session,
  added to old DBs by a new declarative column-reconcile pass), new `turns` table
  (model, api_calls, outcome, error, timestamps), `SessionMeta`/`TurnRecord` readers in new
  `meta.rs`, `record_turn`, `session_system_prompt`, public `now_epoch`. v1→v2 migration is purely
  additive and covered by a test that opens a hand-built v1 database.
- `regent-providers`: `FallbackChat` — ordered provider chain with **sticky, forward-only
  failover** on rate-limit/5xx/network/auth/retry-exhaustion; non-retryable 4xx surface
  immediately (they would fail identically everywhere). 3 chain tests.
- `regent-agent`:
  - **Context compression** (`compression.rs` + `lifecycle.rs`): preflight estimate (chars/4)
    against `trigger_fraction` × `max_context_tokens`; head summarized via one provider call;
    newest `protect_last_n` messages kept verbatim with a tool-pair-safe split; transcript rebuilt
    through invariant checks; **session split into a child** with `parent_session_id` lineage,
    parent ended with reason `compressed` (ADR-005).
  - **Turn ledger**: every `run_turn` records outcome (`ok`/`interrupted`/`budget_exhausted`/
    `error`), api-call count, model, and timestamps; recording failures log, never mask results.
  - **Resume correctness**: the stored system prompt now wins over the caller's fallback
    (byte-stability across resumes).
  - REPL: tracing-subscriber wired (`RUST_LOG` controls verbosity).
- New tests: compression E2E (split, lineage, end reason, tail verbatim, resume of child),
  mid-call interrupt (30 s provider cancelled at 50 ms → no partial history, ledger row
  `interrupted`), turns-ledger contents, fallback chain behaviors, v1→v2 reconcile.

**Verified:** `cargo test --workspace` → 44 passed / 0 failed; `cargo clippy --workspace
--all-targets` → clean.

**M1 exit criteria status:** interrupt mid-call ✅ · dangerous command requires approval ✅ (M0) ·
compressed session resumes ✅ · fallback chain ✅ · reproducibility ledger ✅.

## 2026-06-11 — M0 core implemented: Tokio-native Rust workspace on local Orchustr

**Goal:** Per user direction — use the local Orchustr checkout
(a local sibling checkout), replace the Node orchestration plane with Tokio
(ADR-001), and build the main core.

**What was done (each crate built + tested before the next):**

- `Cargo.toml`, `.gitignore` — cargo workspace (edition 2024, resolver 3), Orchustr `or-core` as a
  path dependency, all deps upper-bounded per supply-chain policy.
- `crates/regent-kernel` — `ChatMessage`/`ToolCall`/`Role`, `SessionId`/`TaskId`,
  `ToolDefinition` + JSON-string tool result helpers, typed `RegentError`, and `Transcript`,
  which enforces the Hermes alternation invariant by construction (ADR-004). 6 tests.
- `crates/regent-store` — SQLite via rusqlite bundled (ADR-003): WAL, `BEGIN IMMEDIATE`,
  jittered busy-retry (20–150 ms ×15), sessions/messages schema v1, FTS5 over
  content+tool_name+tool_calls with sync triggers, sanitized FTS query surface, session lineage
  column, usage accounting. 6 tests incl. on-disk round-trip and FTS search.
- `crates/regent-providers` — `ChatProvider` trait with **native tool calling** (or-conduit is
  text-only; ADR-002). `OpenAiCompatChat` for any chat-completions endpoint: payload building,
  parallel `tool_calls` parsing (string and object argument forms), reasoning capture, retry via
  `or-core` `RetryPolicy`/`BackoffStrategy` (429/5xx/network retry; auth/4xx fail fast). 5 tests.
- `crates/regent-tools` — explicit `ToolCatalog` manifest (duplicate-shadowing rejected,
  deterministic definition order, all errors wrapped to `{"error": ...}` JSON), dangerous-command
  guard routed through an `ApprovalHandler` gate (deny-by-default), and core tools: `terminal`
  (timeout + kill, output truncation), `read_file`/`write_file`, `search_files` (regex walk,
  skip-dirs, spawn_blocking). 12 tests incl. real process execution and approval-gate consult.
- `crates/regent-agent` — the turn loop: frozen system prompt, byte-stable tool schema list,
  harness-checked stop conditions (`max_iterations` 90, `CancellationToken` interrupt with
  abandoned-call semantics), parallel tool dispatch with call-order reattachment, per-message
  persistence + token usage accounting through one `spawn_blocking` seam, and `Agent::resume`
  replaying history through transcript validation. Plus `regent-repl` smoke binary
  (`REGENT_API_KEY`/`REGENT_MODEL`/`REGENT_BASE_URL`, stdin approval prompt). 4 E2E tests.
- `docs/adr/ADR-001..004` — Tokio-native decision, Orchustr adoption boundaries, rusqlite choice,
  transcript invariants.
- `docs/proposal/regent-architecture-v1.md` — v1.1 amendment block (two-plane architecture).

**Verified:** `cargo test --workspace` → 33 passed / 0 failed; `cargo clippy --workspace
--all-targets` → clean. Rust 1.87.0.

**Expected behavior:** `cargo run -p regent-agent --bin regent-repl` (with env vars set) gives a
working tool-using agent persisting to `~/.regent/state.db`.

## 2026-06-11 — Hermes study + Regent architecture proposal (docs only, no code)

**Goal:** (A) Study the Hermes Agent repository (`NousResearch/hermes-agent`, from a local
copy) and document how it works and interconnects; (B) propose the full
Regent rebuild architecture — TypeScript orchestration, Rust execution, Go CLI, Orchustr,
SQLite + FTS5, plus native graph memory.

**What was done:**

- `docs/hermes-study/README.md` — study index, Hermes summary, the two prime design principles.
- `docs/hermes-study/01-system-overview.md` — entry points, process topology, data flows, layout.
- `docs/hermes-study/02-agent-core.md` — AIAgent loop, 3 API modes, prompt tiers, compression,
  budgets/fallback, background self-improvement fork.
- `docs/hermes-study/03-tools-and-execution.md` — registry, toolsets, dispatch, approval flow,
  6 terminal backends, execute_code RPC sandbox, Footprint Ladder.
- `docs/hermes-study/04-memory-and-learning.md` — bounded memory, session search, skills,
  background review, curator, 8 memory-provider plugins.
- `docs/hermes-study/05-persistence-and-state.md` — SQLite schema v11, FTS5 (+trigram), lineage,
  write-contention policy, profiles, state inventory.
- `docs/hermes-study/06-gateway-and-surfaces.md` — gateway runner, 20 platform adapters, auth,
  TUI/desktop/dashboard/ACP surfaces.
- `docs/hermes-study/07-scheduling-and-delegation.md` — cron, delegate_task, kanban, the four
  concurrency mechanisms.
- `docs/hermes-study/08-extensibility.md` — four plugin systems, provider runtime, MCP,
  supply-chain policy.
- `docs/hermes-study/09-invariants-and-interconnections.md` — 25-point invariants ledger,
  interconnection map, warts to design away.
- `docs/proposal/regent-architecture-v1.md` — **PROPOSED** full build: three-plane topology
  (Go CLI ⇄ TS regentd ⇄ Rust crates via Orchustr), monorepo layout, Hermes→Regent subsystem
  parity matrix, graph-memory schema + hybrid FTS5 retrieval + eval gates, agent-turn GraphSpec,
  security model, phased plan M0–M6, risks, ADR seeds.

**Expected behavior:** documentation only — no code, no builds, nothing executed. Implementation
is gated on explicit approval ("go") of the proposal, starting at phase M0.

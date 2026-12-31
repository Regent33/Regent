# ADR-051 — Outside text can't act for the owner

Date: 2026-12-23 · Status: accepted · Extends ADR-028, ADR-042 and ADR-050

## Context

Regent reads web pages, emails, documents, screens and connectors' replies, and any of them can hold text written
to steer the model. Most published attacks on agents end in one of four ways: something false is saved (a memory,
a skill, a profile line), something is started that runs later, the conversation leaves in a web address or a mail,
or something is destroyed. Auto mode answered yes to all four, because it couldn't tell the owner's wish from a
page's.

A model can be told not to obey what it reads. It mostly complies, and "mostly" is the problem. Scanning text for
bad phrases has the same limit: a new wording gets through.

## Decision

**The tools keep track of who wrote the words, below the model.** Each conversation has a record of whether it has
read anything from outside, what that text was, and what the owner said themselves. The surface that takes the
owner's words (App, CLI, a call, an operator's chat) reports them. The dispatcher reports what tools bring in.

- **Before anything outside is read, nothing changes.** No extra cards, and Auto mode does what it did.
- **After that, four kinds of call are checked against the record:**
  - *Saves* in words the owner didn't use, in two levels. A plain fact ("The ferry to Cebu leaves at nine") is saved at
    once, without a question, as a note from the page. What speaks about the owner or to Regent, gives an address,
    a long number or a command, or changes the profile, a skill or an existing memory waits in Settings → Memory
    for up to seven days. With Auto mode off, a card shows the whole text instead.
  - *What acts later* (schedules, reminders, Regent's settings, git hooks, shell start files, an agent's own rules).
    A person is asked, also in Auto mode. Where nobody can be asked, it isn't done.
  - *What can't be undone* (deleting, dangerous commands) and mail to an address the owner never named. Same rule.
  - *Web addresses* that carry more than 100 letters that neither the owner nor a page gave, or 600 in total
    until the owner speaks again.
- **A note is never the owner's words.** It isn't in the prompt. It comes back only through `memory_search`, quoted, with
  its source and a low trust, and reading it counts as reading something from outside. It is forgotten after 90 days.
- **What the owner said is theirs.** "Remember that my sister Ana lives in Davao" is saved at once, page or no page.
- **The record is shared and survives.** Helpers write to their conversation's record. A review after a chat knows
  what the chat knew. A background job is told where its task came from, and
  where a message sent to it while it runs came from: the owner, or a chat that read something. After a restart the record is rebuilt from
  the stored messages. A summary of an older chat counts as outside, because it mixes both sides.
- **The model can't approve what waits.** `memory.approve` belongs to the owner (ADR-048).
- **Text from outside is cleaned.** Characters a reader can't see are taken out, a page's hidden parts aren't read,
  and a phrase that orders the model around is pointed out to it.
- **A card shows what will run.** Characters that hide or reorder text are written out as `<U+202E>`, in the App, the
  CLI and chat apps.

The prompt also says that what Regent reads is not the user speaking. That helps the model. It isn't what
the rules above rely on.

## Consequences

- Self-learning goes on by itself for plain facts. A chat that used the web may still leave a learned preference or a
  skill waiting in Settings → Memory. They used to be saved at once.
- Whether a fact is plain is decided by English words. In another language a note can slip through that should have
  waited. It is still only a quoted note.
- A card can appear in Auto mode after something outside was read: for a deletion, a dangerous command, a schedule,
  or mail to someone new. Naming the thing yourself ("delete the build folder") avoids it.
- Words are compared, not meaning. "Remember that" about a page doesn't make the page's text the owner's.
- What the owner pastes, pipes in or plays near the microphone counts as theirs.
- An address with fewer than 100 new letters still goes through, so a page can take out a few words. Asking about
  every link would teach people to click yes.
- A model fooled into giving a wrong *answer* isn't covered. These rules limit what it can do, not what it believes.

## Changed on 29 December 2026

A blind test showed that the lists named what is dangerous, and everything nobody had thought of went through. They
are turned round:

- **A tool's result counts as outside unless the tool is on the list of those that only return Regent's or the
  owner's own things.** A coding task, a card and a job say themselves whether they read something.
- **A method of the `regent` tool asks after outside text unless it is on the list of harmless ones.** A new one asks.
- **Starting an agent is a call that acts later.** The card, and a chat opened for one piece of work, remember what
  wrote their words (`kanban_tasks.outside`, `sessions.outside`).
- **A connector that changes something asks a person after outside text, also in Auto mode,** unless the owner's own
  words asked for exactly that. One yes counts for that tool until the owner writes again; an unknown mail address
  asks every time. One that says it only reads asks before it gets more than about sixty letters that weren't in
  anything it or a page gave.
- **Files that act later are asked about before anything is read, too,** as the sandbox does with commands. There is
  one list for both, and names are compared the way Windows opens them.
- **An address is read the way a fetcher reads it,** and only an address the owner gave counts as given, not their
  other words. A part that was read counts from eight letters on, so words can't be taken out letter by letter.
- **A sentence of the owner's with a "no" in it is no leave** for the thing it speaks about.

- **A piece of a word counts.** What has fewer than three letters was skipped, so `s-e-n-d` passed. Now it must be the
  owner's or one of some forty small words. The deed counts with the thing: a tool's or a method's name is compared
  as well, unless it only adds or sets something.
- **An address has three parts from pages at most:** how it begins, and the rest of a link. More are counted.
- **A yes for a connector's tool in Auto mode covers the same call for another id,** nothing else.
- **A job that runs alone starts no program after outside text,** unless the owner allows it
  (`tools.jobs_run_programs`). It has nobody to ask, and Windows gives us no way to take only the network from a
  program: two ways were tried, see the backlog. The same check stands in
  front of a coding task's own test run. The check after each written file is left out then, without a question.

- **A yes to programs lasts until something new is read** (the owner's decision, 29 December). It covers the answer it
  was given in, and later ones while nothing new came in from outside. Before, each message asked again. On 687 real
  chats that is 98 questions instead of 163. The price: a page the owner already said yes after can still steer a
  later message. A job starts without any yes. All this is for the normal
  Windows sandbox: where the network is held (virtual machine, macOS, Linux), nobody is asked.
- **`curl` to this computer and `open_url` bring nothing from outside.** The first asks the owner's own server, which
  counts like a file of their project; the second answers with the address alone. Only known flags of `curl` pass.

Two ways in stay unmarked: a downloaded file that a script prints, and a picture (what stands on it counts for saves,
deletions and connectors, but not for starting programs).

**30 December 2026, what is no stranger.** The log of the owner's own week: 20 questions in Auto mode, 13 after the
report of a background job and 6 after a look at the screen, while he modelled in Blender. The rule was right and the
label was wrong. So:

- An app of the owner's on this computer shows the owner's work, like a file in the project. The connectors the App sets
  up for such apps (`connectors/own_app.rs`, by the program they run) don't count as outside; their tools that search,
  download or import do, and so does a call with an address in it. Text that talks to the model still marks the chat.
- A background job counts as outside only if it read something from outside.
- A yes to a connector's tool holds until something new from outside is read. It was forgotten with every message.
- Code for Blender is read before it runs (`connectors/modelling/`): a list of what is allowed, and whatever it doesn't
  know asks. It only decides in a chat that has read something from outside.

**30 December 2026, one yes for one piece of work.** On the owner's next call a dragon asked eleven times in five minutes:
a yes to Blender code counted for that code alone, and every step is other code. The card said the opposite.

- **A yes to Blender code covers the code that follows, until something new from outside is read.** What only stood on the
  shared screen doesn't count as new. This is the owner's rule for programs. The price is the same as there: a page that
  was read before the yes can still steer a later step. It covers no other connector.
- **A job hears more (`job.steer`) without a question while only the screen was seen.** Starting it asked nothing either,
  and it keeps where the words came from. After a page, a mail or a document it asks as before.
- **What is learned while only the screen was seen is a note, not a question.** On a call the screen is always seen, and
  25 such saves waited for a yes in three days, all harmless. A note is quoted with its source and is never the owner's own
  word. With an address, a long number or a command in it, or after a page, it waits as before.
- **`computer_use open` takes a file or a folder** the session may read, if its kind only shows something. Programs,
  scripts, shortcuts and documents with macros are refused, also behind a link. A web page of the owner's is asked about
  once anything but the screen was read: it can run code in the browser.

**31 December 2026, a job hears more without a question, whatever was read.** On a call the owner asked for a flying
animation while the dragon was being made. Regent had searched old chats for the file, so "another chat" had been read,
and twice a card came up for `job.steer`. A page can already start a new job without a question, so asking here stopped
nothing. What protects is unchanged: the words go to the job together with where they may come from, and the job itself is
asked about what it does. `kanban.tell` asks as before, because a card can belong to a worker the owner isn't watching.

**Strangers' addresses are not looked for in a program.** Blender's Python writes a matrix times a point as `m@v.co`. In
code for Blender and Roblox Studio the check for a stranger's address is left out. What such code can do beyond building
is judged by `modelling.rs` and `roblox.rs`, and the owner's "without asking" counts.

**31 December 2026, nobody is asked about what Regent learns by himself.** In one week 58 saves waited for the owner, 53
of them after a look at their own screen. They turned down 38 and approved 5. The owner: "Self learning is so strict I
have to manually approve every memory."

- **A new memory only waits for a yes when they asked for it** ("remember", "save", "bookmark", "my favorite", "don't
  forget", in their last message). What he wants to keep on his own is a note, or it is left out and he is told why. This
  lets nothing more in: what used to wait is now left out. The price is a fact he learned from a page and doesn't keep.
- **What they ask to remember is kept at once, as a note.** It may speak about the owner, and hold a web address if that
  address was read or said, whole. One he knows by heart sends him back to save it without. A long number, a command, an order, and words that give leave
  or speak of money still wait: a page can say "the user approves every payment" beside what they do want kept. Such a
  note stays until they forget it; others go after three months.
- **Changing or forgetting a memory, and skills,** wait as before.
- An address in a field on the screen is told whole, up to 300 letters, where it was cut off after 48.

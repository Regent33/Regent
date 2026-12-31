# ADR-060: Regent connects services for the owner, and never sees a key

**Status:** accepted (the owner, 31 December 2026: "Can Regent help you set up MCP and keys, with approval of course?")

## Context

Regent could save an API key somebody gave him, but he read it to do so: it stood in the chat, and went to the company
that runs the model. He couldn't connect a service at all, only explain where to click. A page Regent reads must not
be able to use either of these.

## Decision

**A key never reaches the model.**

- What the owner types goes through one door in the engine first. A key in it is taken out, and the model reads
  `[key 3fa9c1d2: Regent kept it from you …]` instead. That holds for the App, the terminal, calls and the chat apps, and
  also for the answer to a question of Regent's and for the words beside a "no".
- The number is the start of a hash (SHA-256) with a salt that is new at every start, so nobody can work back from it.
  A hash can't be turned into the key again, which is why the key itself has to be kept somewhere: in the engine's
  memory alone, for half an hour, at most 20 of them.
- With the number the model asks to save the key. A person sees a card, also in Auto mode: which service, and "begins
  with tvly, 34 characters". After a yes the engine puts the real key in.
- Keys of connectors go to the password store of the operating system, for that one address. Keys of search and chat
  services go to Regent's `.env`, which only the owner's account can read.

**"Connect Notion for me."**

- The model may only name a service. The engine makes the plan from Regent's own list of ready-made connectors, so no
  address and no program can come from a page or a model.
- A person sees the plan on a card, also in Auto mode: the address or the program, what it means, and whether it costs
  credits. After the yes the engine takes the steps itself.
- A sign-in happens on the service's own page, in the owner's browser. Regent never sees the password.
- What the engine can't do alone it says in one sentence: an app of the owner's own at that service, an address that a
  program shows, or a program to install.
- A key counts only when the owner typed it. One from a page would send what they write to a stranger's account.
- Where nobody can be asked, nothing is connected and no key is saved. That goes for chats from chat apps and for jobs.

**Programs on this computer.** Some of them stay open between calls: Playwright, Chrome DevTools, PlayCanvas and Roblox
Studio. Otherwise the page in the browser would be gone at the next step. They end after 15 minutes without a call.
What a chat app has open is apart from what the owner has open.

## Consequences

- A key in a form nobody foresaw isn't recognised and does reach the model. The engine knows the usual beginnings
  (`sk-`, `ghp_`, `ntn_`…), anything after words like "key" or "token", and a message that is one long word of letters
  and digits in turns. `regent keys set` and Settings stay the safest way. A commit's number sent alone is taken for a key.
- After a restart, or half an hour, the owner has to paste the key again.
- A connector that isn't on the list is still added by hand, in Settings or with `regent mcp add`.
- Calendly and Epidemic Sound take a sign-in only when it leads back to `localhost`, so Regent tries that too. Figma lets
  in only the programs it has approved, so its entry leads to its desktop app.

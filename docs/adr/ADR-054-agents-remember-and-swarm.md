# ADR-054: agents remember their own work, and one number says how many work at once

**Status:** Accepted, 2026-12-26. Builds on [ADR-023](ADR-023-named-agents.md) and
[ADR-008](ADR-008-cron-and-delegation.md). Compared with Hermes Agent (commit `a6a705983d7`), whose board
workers keep notes of their own too, always in the prompt and without a review after the task; an attack
that plants a memory worked there in 46 of 56 cases ([arXiv 2607.05189](https://arxiv.org/abs/2607.05189)).

**Context.** A named agent took a card from the board, and its result was thrown away. Sending a card
back never started it again, and what you said was lost, so the agent made the same mistake next time.
One agent worked at a time, only while a switch was on that is off by default. The App said that each
agent has a memory. It never had one. A request could be shared out between agents, three at a time, a
number nobody could change, and agents of agents were not counted.

**Decision.**

1. **A card's run is a job.** The board loop claims a card, opens a run in the job ledger and ties the
   two together (`kanban_tasks.job_id`). Steps, result, error, Stop and "Regent was closed" are the
   ledger's, so every window and the terminal read the same. One card for each agent, several agents
   at a time. A card somebody started runs also while agents don't take cards by themselves. An engine
   that lives for one terminal command (`REGENT_ONE_COMMAND`) takes only the card started through it.
2. **An agent has notes, not a memory system.** At most 2,000 characters in all and 400 in one, always
   in its prompt before the values. They come from the owner, from the owner's words when a card comes
   back (kept as a quote about that card), and from the agent's own tool `remember`. No model call
   runs after a task to look for more. One-off agents of a chat have no memory.
3. **What came from outside waits for a yes.** If the agent read a page, a mail or a card a model
   wrote, its note waits and says where it came from, also after the yes. Only the owner may keep,
   forget, or let an agent read what Regent knows about them. Regent may propose a note.
4. **The swarm is a switch and a number** (`swarm.enabled`, `swarm.agents`, 2 to 20, 3 at first). On:
   Regent is told to share bigger requests out. The number holds in any case, for Ultra too, and for
   all levels together: an agent that starts agents waits for them, so they work in its place, one by
   one.

**Consequences.** Notes ride every task of an agent, about 700 tokens when full. When they are full,
nothing makes room by itself: the save is refused and says so. Two agents may work in the same folder
at once, and nothing keeps them off each other's files. Agents on the board have nobody to ask, so what
needs a yes is refused. Agents don't talk to each other. We don't know yet whether the notes make
results better: no source we found has measured it for this kind of agent, and our own test is still to
come.

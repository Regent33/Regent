# ADR-052 — A live voice model passes work on, it never does it

Date: 2026-12-24 · Status: accepted · Extends ADR-049 and ADR-051

## Context

A live AI model hears and speaks in one step, so it answers faster than listening, thinking and speaking one after
the other. Until now it could only talk: no screen, no tools, no memory, no diagrams, no pictures. Anyone who wanted
Regent to do something had to turn it off.

Giving the live model Regent's tools would be the short way. It would also hand every permission to a model that
listens to a room, runs at a provider, and reads back whatever a web page or a mail said. ADR-051 keeps outside text
from acting for the owner by comparing it with the owner's own words, and a live model's version of a request is not
the owner's own words.

## Decision

- **One way to act.** The live model gets one function, `hand_over`, without arguments. It says only "the caller
  wants something done". GPT-Live has its own word for the same thing, delegation.
- **The owner's words, not the model's.** Regent writes down the recording itself, with the listener that calls use
  anyway, and gives those words to its own agent in the call's own session. The agent acts under the rules it always
  has: approvals, Auto mode, hidden apps, the sandbox.
- **The answer comes back as information.** The live model says it in its own voice. It can ask once per turn, so an
  answer cannot start the next job.
- **Drawing is free.** `show_diagram` only puts a picture on the App's page. The App checks it like any diagram.
- **Pictures** go to the model as a small JPEG where the provider takes them. The file itself goes to the agent.
- **One conversation.** What the live model answered alone is added to Regent's conversation (`turn.record`), so the
  next request knows it and the call is kept.
- **A stop stops the work.** Cutting the reply off interrupts the agent too. If the line to the provider breaks while
  the agent works, the work is finished and this computer's voice says the answer.

## Consequences

- With an online live model, the answers of Regent's agent go to that provider, as they do with an online chat model.
- A request that needs work takes as long as it always did. The live model says a few words first.
- Each recording is written down once more on this computer. That is also the caption, which OpenAI and Alibaba
  otherwise charge for.
- Alibaba's legacy Qwen 3 model keeps the old, talk-only mode: its guide names neither functions nor pictures.
- A question card can only be tapped on a live call. Saying "yes" doesn't reach it yet.
- None of this was tried with a real account. The tests use a stand-in for each provider's messages.

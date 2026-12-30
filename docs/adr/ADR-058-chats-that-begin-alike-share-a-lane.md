# ADR-058: Chats that begin alike share a lane at OpenAI

**Status:** accepted · **Date:** 2026-12-28 · For models on a ChatGPT plan
(`regent-providers`, `infra/chatgpt/lanes.rs`).

## Context

OpenAI keeps what a request began with ready for the next one and reads it at a
twentieth of the price, but only on the computer that answered. Its page on
caching says that newer models need no help to get there. On a plan they did: of
88 steps that went on with a chat, 49 found all of it. The diagnosis OpenAI
gives with an answer named no reason, so nothing in the request had changed.

`prompt_cache_key` alone made no difference (six tasks each: 69% kept ready with
it, 78% without). OpenCode, which signs in the same way, sends a header
`session-id` and notes that the cache follows it. With that header all 31 steps of
four tasks did.

## Decision

- Each request on a plan carries `session-id`, and the same name as its
  `prompt_cache_key`.
- The name is not the chat's own. A new name leads to a computer that has never
  seen Regent's instructions: 9,500 tokens at the full price for a first word. The
  name is made from what the request begins with (model, tools, the instructions
  every chat has), as a number nothing can be read from.
- A chat that begins while another one is at work gets the next lane. Beyond some
  15 requests a minute OpenAI moves to other computers by itself. A chat stays on
  its lane for the 30 minutes that OpenAI keeps it.

## Consequences

- First requests found 92 of 100 tokens ready, with a name for each chat 62.
- Three of 33 steps still came to another computer. One name for each chat had none,
  but paid more for every first request.
- OpenAI can tell that two requests come from the same kind of chat. It could
  already, from their text.
- The header isn't in OpenAI's documentation for plans. If it stops working, the
  log line "answer from the plan" shows it: `cached` far below the `input` before.

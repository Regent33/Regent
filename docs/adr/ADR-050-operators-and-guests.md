# ADR-050 — Operators and guests

Date: 2026-12-22 · Status: accepted · Extends ADR-009 and ADR-030

## Context

A chat platform let someone in or kept them out, and that was all. Whoever was in could approve their own
actions, switch on Auto mode, pair other people, and talk to an agent that carried the owner's memory, persona
and connectors. A pairing code worked forever, trying codes cost nothing, and a revoked person came back at the
next restart, because the running gateway wrote its own copy over the file. Telegram fetched a stranger's file
and answered their voice note before it checked who they were.

An outside chat also lost its limits when the owner opened it in the App: it was resumed as the owner's own
session, stayed live that way, and the next message from the platform ran in it.

## Decision

- **Two roles.** An **operator** is on the allowlist, or used an operator code (`/pair operator`), or was named on
  this computer (`regent auth operator <platform:id>`). Everyone else who is let in is a **guest**, allow-all
  included. Only an operator may `/approve`, `/deny`, `/auto` and `/pair`.
- **One gate, `regent_gateway::admit`,** for the chat gateway, webhooks and Discord interactions. A stranger can
  try five codes a minute. A code is random, works once, and dies after ten minutes. A stranger who keeps writing
  gets silence, so they can't make Regent send messages. All strangers in one app get ten answers an hour together
  (since 2026-12-28), because one person can have thousands of numbers and a text message costs money.
- **An operator code is said in a private chat only** (since 2026-12-28). In a group anybody could use it first. Each
  app says whether a chat is private (`MessageEvent::private`).
- **An operator's name must be provable.** Email, SMS (Twilio), Jira and Azure DevOps sign the request but not the
  person in it, so whoever writes there is a guest, on the allowlist or not. WeChat without its message key signs
  only the address, not the words: there everyone is a guest too, and each address carries one message.
- **A request is good for five minutes** where the platform signs the time of the request (Slack, Feishu in encrypted
  mode, WeChat, WeCom, Discord interactions). Where it signs when the message was written, it is good for as long as
  the app goes on trying to deliver it: five minutes in Teams, a day in LINE, Jira and Trello, 36 hours in Messenger,
  seven days in WhatsApp, nine hours by email, one hour for an answer in a phone call.
- **Every message counts once** (`regent_gateway::Seen`, since 2026-12-28). A signature says who wrote it, not that
  it is new. `gateway-seen.log` keeps a short sum of the last 10,000 messages of each app: one every nine seconds,
  day and night, in at most a megabyte. Where a time is signed, whatever is older than what was dropped is refused,
  so a flood can't push a message out and play it again. SMS signs no time, but there each one costs the sender.
  Mattermost, Azure DevOps, Google Chat and Feishu without an encrypt key prove themselves with a word and don't sign
  the message. Whoever reads one whole request there can write their own, so protect the tunnel and its log.
- **The file is the truth.** `gateway-auth.json` is read for every message, so a revoke works at once.
- **The role is in the conversation key** (`slack:C1#guest`). The key already decides what an outside chat may do
  and is what is stored and resumed, so no caller can forget to pass the role along. In one group, operators and
  guests have separate conversations. The mark can only remove rights: a chat whose own id ends in it is a guest's.
- **A guest's session is built from a list of what it has,** not by taking things away: SYSTEM_PROMPT with the
  constitution, 23 tools, a folder of its own, and nobody to approve anything. No memory, persona, skills, keys,
  connectors, board, schedules, screen or shell.
- **An outside chat stays one.** Resumed anywhere, a session gets back the conversation it belongs to
  (`Store::conversation_of`, also for a session split from it), and it can't be given a folder.
- **`regent mcp serve` counts as outside.** The client gets the folder it was started in, no local shell, and none
  of the tools that use the screen, the camera or apps.

## Consequences

- People paired before this change are guests until the owner makes them operators. With only allow-all set, so is
  the owner; the refusal names the command that fixes it.
- `http.token` shorter than 16 characters is refused: with one, a guess is a way past every rule here.
- Background-job results no longer arrive in an outside chat. They wait for the owner's next message in the App or
  the CLI.
- Operators' chats still follow Auto mode, as before.
- Scheduled jobs run with the rights the person has when the job runs, not when it was made.

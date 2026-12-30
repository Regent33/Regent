# ADR-053: the gateway is the same engine, and the engine switches it

**Status:** Accepted, 2026-12-25. Replaces parts 1 and 2 of [ADR-015](ADR-015-gateway-cli-control.md)
and the separate composition root of [ADR-009](ADR-009-gateway-architecture.md).

**Context.** The gateway was a second program with its own copy of how a chat is put together: the
providers and fallbacks, the thinking effort, the tool lists, the prompts. The terminal had a third
copy of the providers. The copies drifted. A model picked in the App reached the messaging apps only
after a restart, some providers never did, and tools appeared in one place and not in the other. Only
the terminal could start and stop the gateway, by a process number in a file. The App had no switch,
and its "Gateway ready" only meant that the engine answered.

**Decision.**

1. **One engine.** `regent-deacon` and `regent-gateway` are two programs in one crate over the same
   `engine.rs`. A chat in a messaging app is an ordinary engine session with the key
   `platform:chat`, so model, fallbacks, key slot, effort, constitution, tools, memory and the
   follow-up on `config.yaml` and keys are the same code. The `regent-gateway` crate only knows the
   platforms.
2. **One setting for a difference.** `gateway.model: <provider>/<model>` gives those chats a model of
   their own. Without it they have the App's.
3. **The engine switches it.** `gateway.status` and `gateway.set {on, at_login}` start and stop the
   gateway of this Regent home. The App and `regent gateway …` both ask the engine, so they agree. The
   gateway holds a lock on `gateway.lock` while it lives and writes how it is doing, or why it ended,
   to `gateway.pid`. A process number counts only while that lock is held, so a number that was given
   to another program is never stopped.
4. **Web addresses belong to the gateway.** It serves `/webhook/<app>` at `http.bind` by itself.
   `http.enabled` and its token are only for the REST interface now.

**Consequences.** What changes for a chat in the App changes for messaging too; tests in
`tests/gateway_live` ask both the same and compare the requests. The gateway program is as large as the
engine. Two engines can run over one home at a time, as before: the store and the settings are made
for that. No App listens to the gateway, so it never puts a question on a card. A risky action is asked
about in the chat it came from, and refused where nobody can answer there: apps that take one answer in
the reply, and those that can't prove who is writing. With `http.enabled` the App's own engine may have
the web address while it is open; then those chats are answered by it, and the question is a card in the App.

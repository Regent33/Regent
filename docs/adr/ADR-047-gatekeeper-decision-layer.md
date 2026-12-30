# ADR-047 — Gatekeeper layer: an advisory System One decision layer in the deacon

Date: 2026-09-25 · Status: proposed · Plan: `docs/plans/regent-gatekeeper-plan.md`

## Context

Many turns spend seconds of LLM time on closed-answer decisions: which model,
which deferred tools, whether a group message needs a turn, whether a cron run
has work, which UI element is next. Weak models also stall instead of calling
`load_tools` (ADR-031/038). Jev (jev-1.13) answers typed Choice/Score/Noul
questions in about 0.1–0.5 s at $0.042 per million input tokens, but it is
cloud-only and text-only, cannot write, and does not treat state as hostile.

## Decision

- **A new crate, `regent-gatekeeper`, owned by the deacon.** It sits behind a
  `DecisionBackend` port with injected HTTP (`JsonHttp`), so the crate never
  touches the network itself.
- **`Gatekeeper::decide` enforces the deadline, breaker, budget, rate limit and
  cache.** It returns `Fallback` (today's behavior) on any failure,
  contradiction or doubt.
- **Backends:** `openrouter` is the primary (System One API) and `typesafe` is
  the standby. Since 2026-12-25 `local` is a third: a chat model served on this
  computer (loopback addresses only). It answers in fixed words that code turns
  into probabilities, needs no key and no consent, and an online standby joins
  it only when the owner names one.
- **Rollout:** off by default. Shadow mode needs the same consent as live mode.
  Each action goes live only after a measured net gain.
- **Amended 2026-12-22, by the owner's request: preloading tools is live** for
  people who turn the layer on. Jev is asked beside the turn's first model
  call, never before it. If it names a deferred tool group (at least 0.80 sure)
  while the model has said nothing, that call restarts once with the tools
  loaded. A group with a tool already in use in the conversation is left alone,
  so nothing restarts for its neighbours. The turn never waits, so a slow or
  unsure Jev costs nothing but its fee. Calls have their own switch (`decisions.turn_setup.calls`), off by
  default. Quick routing and prefetch stay shadow-only.

## Invariants

1. Outputs are closed types. They either choose among options code already
   allows or add an approval. They never remove an approval, widen the jail,
   pick a backend, or grant anything.
2. State reaches Jev only through the allowlisted, redacted `StateBuilder`.
3. Nothing is written to SPL Tier 0/1.
4. `gatekeeper.*` settings are owner-only (ADR-048).
5. Every decision is logged locally, with the model answered, probabilities
   and confidence.

## Consequences

- **Gains:** preloaded tools, fewer stuck turns, cheaper quick turns, and fast
  computer use under scoped grants.
- **Costs:** optional cloud egress, added latency on turns it does not change,
  recalibration per model version, one more crate, and a config-version
  downgrade note.
- **Rejected alternatives:**
  - A client-side SDK breaks ADR-001 and ADR-033.
  - A provider `kind` fails because Jev cannot chat, yet ADR-045 menus would
    offer it.
  - A sidecar adds a new runtime.
- **Verified by:** `cargo test -p regent-gatekeeper` (network-free), policy
  tests, the injection corpus, shadow-equivalence and SPL hash tests, and the
  go-live gate report.

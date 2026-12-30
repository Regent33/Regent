# ADR-048 — The agent's admin surface is default-deny

Date: 2026-09-25 · Status: accepted · Found as research finding 17 of the Gatekeeper plan.

## Context

The agent's in-process `regent` tool forwards a method name straight into the
deacon's JSON-RPC dispatcher, the one every client drives. It refused seven
lifecycle methods and allowed everything else, in every session, chat platforms
included. So each method added to the router became agent-reachable without
anyone deciding it should: `pty.*` shipped with a comment saying the agent could
not reach it. A failing test confirmed an injected message could set
`tools.hook_tool_start` (a shell spawned on every tool call, no approval), flip
`tools.auto_approve`, repoint a provider's `base_url`, answer an approval-channel
question, or write keys through the App's `env.*` surface.

## Decision

- **One table, default-deny.** `domain::admin_policy` classifies every router
  method: `Any` (read-only, no private data), `Trusted` (the owner's own
  sessions), or `Owner` (never the agent). An unlisted method is refused. A test
  reads the router's match arms and fails until a new method is classified — the
  ADR-045 rule applied to access.
- **Trust travels with the call.** The tool passes `ToolContext::is_untrusted()`
  (ADR-042). An untrusted session's agent may only read status.
- **Config is judged by what changes, not by the path.** For the agent,
  `config.set` diffs the parsed config before and after, inside the write lock
  (`owner_only_changes`). Hooks, `auto_approve`, `disabled`, `http`, every
  `base_url`, weight URLs, `memory.home`, and an existing provider's key var are
  owner-only in any edit shape. Adding a provider the documented way still works.
- **Child sessions inherit.** `explore` runs on the caller's context;
  `background_task` and `code_task` refuse in an untrusted session.
- **Keys follow trust too.** `manage_keys` has no approval gate by design, so
  in an untrusted session it may only list (masked), never set or delete.
- **The shell asks first.** A trusted session's terminal could reach the same
  settings without the RPC surface: through the offline `regent-deacon config`
  writer, `cmd /c regent config|keys …`, or a write to `~/.regent/config.yaml`
  or `.env`. The dangerous-command guard routes all of these to the approval
  prompt. This is best effort, like every pattern there: an encoded command
  evades any regex. The structural guarantee is the untrusted session, which
  has no local shell at all.

## Consequences

The owner loses nothing: the CLI and app are `Caller::Owner` and never refused.
The agent loses a few convenience writes. It now hands the user the exact
command instead. Each new RPC method costs one line of classification, and the
test makes forgetting it fail CI rather than become reachable by the agent.

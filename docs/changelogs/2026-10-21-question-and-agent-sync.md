# 21 October 2026 — Questions and live agent updates

- Plain questions collect real text instead of approval-button yes responses.
- Resumed App chats negotiate questionnaire support.
- Butler/pop-up answers resume their paused turn and preserve text/option IDs.
- Successful agent mutations notify the owning client, including agent admin calls.
- App agent views reconcile separate CLI/App processes every second.
- Agent editor drafts survive refresh and save-completion races; detected external
  conflicts require reloading the selected agent before saving.
- Credential reload does not overwrite keys derived by vision routing.
- Split affected oversized modules to retain focused files within 250 lines.
- Static code, UI and security reviews cover the changed paths; no live App or
  provider end-to-end test was performed.

Verification: 540 desktop tests, 84 voice tests, 17 key tests, 5 approval tests
and 3 agent-sync tests pass. TypeScript and the desktop build pass. Broader Rust
checks retain 15 failures; see [verification](2026-10-21-verification.md) for
all failing test names, results and build limits. Git staging/commit is blocked
by permission denied on .git/index.lock; changes are not installed.

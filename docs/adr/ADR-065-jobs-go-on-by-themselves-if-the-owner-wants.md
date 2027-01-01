# ADR-065: Jobs go on by themselves, if the owner wants that

**Status:** accepted (the owner, 1 January 2027: "I want it to be optional"). Changes one point of
[ADR-043](ADR-043-job-ledger-and-verified-completion.md): a job that was cut off can go on without being asked.

## Context

Since [ADR-064](ADR-064-work-goes-on-until-it-is-done.md) a job may take hours. In that time two things ended it for good:
Regent was closed or crashed, or the model couldn't be asked, because the plan's limit was reached or the connection was
gone. Codex, OpenCode and Claude Code go on by themselves in one or both of these cases.

## Decision

One switch, `tools.jobs_go_on`, **off** until the owner turns it on, because it spends with nobody there. In the App it is
under Settings, Safety: "Jobs go on by themselves". In the terminal it is `regent jobs auto on`. Regent can't turn it on
itself: it is on the list of settings that only the owner changes.

With the switch on:

1. **After Regent was closed,** a job goes on in its own session, from where it was. It keeps its tools, its folder, what it
   read from outside, and the rules on who may say yes. It is told to look first at the step that may be half done.
2. **When the model can't be asked,** the job waits and asks again: after 30 minutes when the plan's limit is reached (the
   refusal doesn't say when it starts over), and after 2, 4, 6 minutes and so on for a lost connection or a busy host. Its
   card says that it waits.

A wrong key, no credit or a request that is wrong in itself still ends the job at once. Waiting doesn't help there.

## Limits

- Within the 24 hours of the job, and ten times at most.
- Not a job that the owner stopped or paused, or that they were already told about.
- Not when other work has begun in the same folder.
- Only in a Regent that stays open. One that was started for a single terminal command would cut the job off again.
- After an emergency stop nothing starts.

## Consequences

- Only background jobs do this. A chat, a coding task in a chat, cards of named agents and scheduled jobs are as before.
- A Regent that crashed leaves its jobs to the next one after a minute, because others could still be at work.
- A coding task inside a job begins anew after a restart. Its files are there, and so is what was done to them.

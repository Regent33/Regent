# ADR-062: A job is compared with its task before it counts as done

**Status:** accepted (the owner, 31 December 2026). Changes one consequence of
[ADR-043](ADR-043-job-ledger-and-verified-completion.md): a job can now end as `succeeded`.

## Context

Since ADR-043 every job that ran to its end was "inconclusive", because nothing looked at its work. That was honest, and
it hid a lot. The owner's 48 jobs, read back:

| How they ended | How many | What was true |
| --- | --- | --- |
| The last step changed something in Blender, then "done" | 9 of the 10 Blender jobs that changed anything | Nobody looked at the result after that change. Once the owner had to say that it still looked the same |
| The last step wrote a program file, then "done" | 7 | Nothing ran after it |
| "I couldn't draw it, screen sharing is off" | 9 | Nothing was done, and it got the same word as a finished job |

## Decision

When a job gives its report, two questions decide whether it counts as done.

1. **Was anything looked at after the last change?** The engine answers this itself, from the steps in the chat, so it
   costs nothing. A change is a file edit or a connector's tool that doesn't only read. A look is a file read back, a
   command, a picture, a page. If the last change was never looked at, the worker is sent back once to look.
2. **Is all of the task done?** The separate check that `/goal` has answers this. It is one short model call that reads
   what the tools returned (6,000 tokens at most) and says MET, NOT MET or STUCK. If something is missing, the worker goes
   on with exactly that.

A job is sent back twice at most, in the same chat, within its 45 minutes (since
[ADR-064](ADR-064-work-goes-on-until-it-is-done.md): as long as it gets somewhere). Then its state follows from what is known:

| Looked after the last change | The check says | The job ends as |
| --- | --- | --- |
| yes | met | succeeded |
| no | met | inconclusive |
| any | not met, or stuck | failed; its report ends with what is open, and its card is under "Stuck" |
| any | no clear answer, or it failed | inconclusive, as before |

The worker is told at the start to look and to compare, so that most jobs need no second round.

A card's agent on the Board gets the first question too. The second one is the card's reviewer or the owner, as before.

## Why this is no return to the old mistake

ADR-043 removed two ways to "succeed" that trusted the report. This one doesn't read the report as proof: the first
question ignores it, and the second is asked of another call that is told to judge by what the tools returned. One test
lists every combination and allows a single one to succeed.

## Consequences

- One more model call for each job, and a round more for those that aren't done.
- The check sees no pictures. It takes the worker's word for what a picture showed, unless a result speaks against it.
- A text for people (`.md`, `.txt`) needs no second look. Nothing runs in it.
- A message that arrives during the check is reported as not done, like one that came as the job ended.
- Scheduled jobs are as they were. They have no worker to send back.
- `/btw` and `/goal` had a mistake that this found: in a chat that had been shortened, they read only the old half.

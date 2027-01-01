# ADR-064: Work goes on until it is done, and only what broke the tests is taken back

**Status:** accepted (the owner, 1 January 2027). Changes [ADR-027](ADR-027-regent-code-harness.md) (taking back) and
[ADR-062](ADR-062-a-job-is-compared-with-its-task.md) (twice at most, 45 minutes).

## Context

The owner wants to leave a big project to Regent and walk away. Three limits stood in the way, and the second made the
first one worse:

- A turn ends after 90 steps. Then the work stopped with "what remains", and nothing went on.
- When a coding task's tests stayed red after two repairs, all it had made was taken back. A big project that is half done
  has red tests for that alone. So had a project whose tests were red before.
- A job was stopped after 45 minutes, and `regent code` in the terminal gave up after 10.

## Decision

1. **Out of steps is not out of work.** When a turn of a job or a coding task ends for that reason, the next one starts by
   itself: "go on exactly where you stopped". It ends when the work ends, or after three turns in a row that did nothing
   but read.
2. **The owner's limits stay.** A turn that reached the token limit isn't continued, and neither is one that the loop guard
   stopped.
3. **A job is sent back as long as it gets somewhere,** up to ten times like `/goal`, instead of twice.
4. **A job may take 24 hours.** That is no goal, only the end of one that neither finishes nor gets stuck.
5. **Only work that broke the tests goes.** When they stay red, the folder is put back as it was, and the tests run once
   more. If they pass now, the work broke them: it stays out, and git keeps it (`regent/kept-…`). If they don't, or there
   are none, the work is put back, and the report says that they are red.

## Why the old tests run last, and not first

Run before each task, they would cost a whole test run every time. Now they cost one only when the work ends red. The
price: for that one run, the work is out of the folder. So it has a task of its own that also ends when the run is stopped,
and the work is in git the whole time.

## Consequences

- A long job uses more of the owner's plan. They said yes to that.
- If Regent itself ends during that one test run, the work is only in git, under `refs/regent/`. The next stage, going on
  after a restart, has to look there.
- In a project without git nothing was ever taken back, and that stays so.
- A chat is as before: after 90 steps it says what remains, and the person decides.
- Cards that a named agent works on, and scheduled jobs, keep their 45 minutes.

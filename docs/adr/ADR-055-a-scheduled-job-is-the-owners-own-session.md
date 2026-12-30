# ADR-055: A scheduled job is a session of the owner's own

**Status:** Accepted, 26 December 2026. Changes the part of
[ADR-008](ADR-008-cron-and-delegation.md) about how a job runs.

**Context:** "Using Regent anywhere, can you schedule a task and all types of task without
permission issues?" Setting a job up was never the problem. Running it was: a job got the few core
tools (no connectors, no apps, no screen, no board), a "no" to everything that asks for permission,
in Auto mode too, and three minutes. Jobs also ran one after the other, so a long one held up a
reminder. On the chat platforms a job already ran as a turn of the chat that made it.

**Decision:**

- A due job runs as a new session of the owner's own (`ScheduledJobs`, source `cron`): the tools,
  connectors, skills, model and switches they have at that moment. It has no `ask_user` and no
  `background_task`, whose result nobody would hear.
- **Permission follows Auto mode.** On: the job may do what a chat may do. Off: what would ask is
  not done, the model is told why, and the answer says what was left out.
- What Auto mode never covers stays that way: money needs a person's yes, "ask before what can't be
  undone" means no, and after reading something from outside, what could act for the owner waits for
  their yes ([ADR-051](ADR-051-outside-text-cannot-act-for-the-owner.md)).
- It knows what Regent knows of the owner, and adds nothing to it by itself.
- Each due job is taken from the schedule first (moved on to its next time), then runs on its own,
  five at a time, for up to 45 minutes like a background job.

**Consequences:**

- A job can use the mouse and keyboard while someone is at the computer. It waits for their hands
  like every other session does, and the emergency stop ends it.
- An engine that is closed during a job loses that run. The job's history says it was stopped, and a
  recurring job runs again at its next time. A one-off job does not come back by itself.

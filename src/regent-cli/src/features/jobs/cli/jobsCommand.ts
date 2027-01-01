// `regent jobs` and its verbs (show, diff, undo, steer, pause, resume, cancel, auto):
// the background-job ledger's control surface (W9).
//
// The ledger has recorded jobs durably since W1 and has always been able to
// cancel one; nothing called it. A background task the user was told would
// "report back" ran its full 45-minute deadline with no way to stop it, and no
// way to even list what was running — job state only ever arrived bolted onto
// the user's next turn.
import { onOff } from "@app/cli/onOff.ts";
import { out, printError } from "@app/cli/runtime.ts";
import { isJobVerb, jobsAsk, stateLabel } from "@features/jobs/cli/jobsAsk.ts";
import { jobsShow } from "@features/jobs/cli/jobsShow.ts";
import { jobsDiff, jobsUndo } from "@features/jobs/cli/jobsUndo.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";
import { renderTable } from "@shared/ui/table.ts";
import { fmtTime } from "@shared/ui/time.ts";

interface JobRow {
  id: string;
  kind: string;
  label: string;
  state: string;
  session_id: string | null;
  deadline_at: number | null;
  cancel_requested: boolean;
  pause_requested?: boolean;
  paused?: boolean;
  created_at: number;
}

const GO_ON = {
  command: "regent jobs auto",
  path: "tools.jobs_go_on",
  title: "Jobs go on by themselves",
  on: "Cut off when Regent was closed, a job goes on when Regent is open again. At your plan's limit, or without a connection, it waits. That uses your plan while you are away.",
  off: "A job that is cut off waits for you, and one that reaches your plan's limit ends.",
} as const;

export async function jobsCommand(client: IRpcClient, args: string[]): Promise<number> {
  if (args[0] === "show") return jobsShow(client, args[1]);
  if (args[0] === "diff") return jobsDiff(client, args[1]);
  if (args[0] === "undo") return jobsUndo(client, args[1]);
  if (args[0] === "auto") return onOff(client, GO_ON, args.slice(1));
  if (isJobVerb(args[0])) return jobsAsk(client, args[0], args[1], args.slice(2));

  // `--all` adds the last 20 finished jobs, so one you already heard about
  // can still be found by id.
  const all = args.includes("--all");
  const res = await client.call<JobRow[]>("job.list", all ? { all: true } : {}, 30_000);
  if (!res.ok) {
    printError(res.error.message);
    return 1;
  }
  if (res.value.length === 0) {
    out(style.grey("no jobs running"));
    return 0;
  }
  // `job.list` also carries jobs that have FINISHED but whose result has not
  // reached the user yet (the replay source every client reads). Listing those
  // under a bare "Background jobs" header read as if they were still running,
  // so the two groups are counted separately.
  const live = res.value.filter((j) => j.state === "queued" || j.state === "running");
  const done = res.value.length - live.length;
  out(
    style.heading(
      done > 0
        ? `Background jobs: ${live.length} running, ${done} ${all ? "finished recently" : "finished, not yet reported"}`
        : `Background jobs: ${live.length} running`,
    ),
  );
  for (const line of renderTable(res.value, [
    { header: "JOB", get: (j) => j.id, paint: (c) => style.teal(c) },
    { header: "KIND", get: (j) => j.kind },
    { header: "LABEL", get: (j) => j.label, flex: true },
    { header: "STATE", get: stateLabel },
    { header: "STARTED", get: (j) => fmtTime(j.created_at), paint: (c) => style.grey(c) },
    {
      header: "DEADLINE",
      get: (j) => (j.deadline_at ? fmtTime(j.deadline_at) : "-"),
      paint: (c) => style.grey(c),
    },
  ])) {
    out(line);
  }
  return 0;
}

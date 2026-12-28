// `regent cron list`: every job with when it runs, then what came of the last runs.
import { style } from "@shared/ui/style.ts";
import { renderTable } from "@shared/ui/table.ts";
import { fmtTime } from "@shared/ui/time.ts";
import { inTerminal } from "@shared/utils/inTerminal.ts";

export interface CronJob {
  readonly id: string;
  readonly name: string;
  readonly prompt: string;
  readonly enabled: boolean;
  readonly next_run_at: number;
  /** As `--schedule` takes it. */
  readonly schedule?: string;
  readonly last_run?: {
    readonly id: string;
    readonly state: "running" | "done" | "failed" | "timed_out" | "stopped";
    readonly error?: string | null;
    readonly started_at: number;
    readonly ended_at: number;
  } | null;
}

const when = (job: CronJob): string =>
  job.schedule?.startsWith("@") ? "once" : (job.schedule ?? "");

function lastRun(job: CronJob): string[] {
  const run = job.last_run;
  if (!run) return [];
  if (run.state === "running") {
    return [`  ${style.teal("…")} ${job.name}  running since ${fmtTime(run.started_at)}`];
  }
  if (run.state === "done") {
    const answer = style.grey(`regent jobs show ${run.id}`);
    return [`  ${style.pass("✓")} ${job.name}  done ${fmtTime(run.ended_at)}: ${answer}`];
  }
  const what = { failed: "failed", timed_out: "took too long", stopped: "was cut off" }[run.state];
  const why = run.error ? `: ${inTerminal(run.error).replace(/\s+/g, " ").trim()}` : "";
  return [`  ${style.fail("✗")} ${job.name}  ${what} ${fmtTime(run.ended_at)}${why}`];
}

export function cronLines(jobs: readonly CronJob[]): string[] {
  const table = renderTable(jobs, [
    { header: "ID", get: (j) => j.id, paint: (c) => style.teal(c) },
    { header: "NAME", get: (j) => (j.name.length > 30 ? `${j.name.slice(0, 29)}…` : j.name) },
    { header: "WHEN", get: when },
    {
      header: "NEXT RUN",
      get: (j) => (j.enabled ? fmtTime(j.next_run_at) : "off"),
      paint: (c, j) => (j.enabled ? c : style.grey(c)),
    },
    { header: "PROMPT", get: (j) => j.prompt, flex: true, paint: (c) => style.grey(c) },
  ]);
  const runs = jobs.flatMap(lastRun);
  return [
    style.heading(`Cron: ${jobs.length} job(s)`),
    ...table,
    ...(runs.length > 0 ? [style.heading("Last runs"), ...runs] : []),
  ];
}

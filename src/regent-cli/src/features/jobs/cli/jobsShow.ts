// `regent jobs show <id>`: one job's whole row, from `job.get` (which takes a
// full id or a unique prefix). Prints the FULL id: the model shortened ids in
// its replies, so a short id was often the only one people had to go on.
import { out, printError } from "@app/cli/runtime.ts";
import { stateLabel } from "@features/jobs/cli/jobsAsk.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";
import { fmtTime } from "@shared/ui/time.ts";
import { inTerminal } from "@shared/utils/inTerminal.ts";

export interface JobDetail {
  readonly id: string;
  readonly kind: string;
  readonly label: string;
  readonly state: string;
  readonly cancel_requested?: boolean;
  readonly pause_requested?: boolean;
  readonly paused?: boolean;
  readonly step?: number;
  readonly last_activity?: string | null;
  readonly session_id?: string | null;
  readonly parent_session_id?: string | null;
  readonly workspace?: string | null;
  readonly created_at: number;
  readonly updated_at?: number;
  readonly result?: string | null;
  readonly error?: string | null;
  readonly artifacts?: readonly string[];
}

/** The detail view as plain lines (styled by the caller). */
export function jobDetailLines(job: JobDetail): string[] {
  const row = (name: string, value: string | number | null | undefined): string[] =>
    value === null || value === undefined || value === "" ? [] : [`${name.padEnd(10)} ${value}`];
  const lines = [
    ...row("job", job.id),
    ...row("label", job.label),
    ...row("kind", job.kind),
    ...row("state", stateLabel(job)),
    ...row("steps", job.step),
    ...row("last", job.last_activity),
    ...row("started", fmtTime(job.created_at)),
    ...row("updated", job.updated_at === undefined ? undefined : fmtTime(job.updated_at)),
    ...row("chat", job.parent_session_id),
    ...row("worker", job.session_id),
    ...row("folder", job.workspace),
  ];
  const files = job.artifacts ?? [];
  if (files.length > 0) lines.push(`files      ${files.length}`, ...files.map((f) => `  ${f}`));
  if (job.result) lines.push("result", ...job.result.split("\n").map((l) => `  ${l}`));
  if (job.error)
    lines.push(
      "error",
      ...inTerminal(job.error)
        .split("\n")
        .map((l) => `  ${l}`),
    );
  return lines;
}

export async function jobsShow(client: IRpcClient, id: string | undefined): Promise<number> {
  if (!id) {
    printError("usage: regent jobs show <job-id>");
    return 1;
  }
  const res = await client.call<JobDetail>("job.get", { id }, 30_000);
  if (!res.ok) {
    printError(res.error.message);
    return 1;
  }
  const [first, ...rest] = jobDetailLines(res.value);
  if (first) out(style.teal(first));
  for (const line of rest) out(line);
  return 0;
}

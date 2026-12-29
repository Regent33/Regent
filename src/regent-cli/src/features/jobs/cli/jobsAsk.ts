// `regent jobs cancel | pause | resume | steer <id>`: asks a running worker
// for something. The worker acts between two of its steps, so each prints
// what the deacon says will happen, never that it already has.
import { out, printError } from "@app/cli/runtime.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";

const VERBS = ["cancel", "pause", "resume", "steer"] as const;
export type JobVerb = (typeof VERBS)[number];

export const isJobVerb = (word: string | undefined): word is JobVerb =>
  VERBS.some((verb) => verb === word);

export async function jobsAsk(
  client: IRpcClient,
  verb: JobVerb,
  id: string | undefined,
  words: readonly string[] = [],
): Promise<number> {
  const text = words.join(" ").trim();
  if (!id || (verb === "steer" && text === "")) {
    printError(`usage: regent jobs ${verb} <job-id>${verb === "steer" ? " <message>" : ""}`);
    return 1;
  }
  const res = await client.call<{ requested: boolean; note: string }>(
    `job.${verb}`,
    verb === "steer" ? { id, text } : { id },
    30_000,
  );
  if (!res.ok) {
    printError(res.error.message);
    return 1;
  }
  const { requested, note } = res.value;
  out(requested ? style.teal(note) : style.grey(note));
  return requested ? 0 : 1;
}

/** The state column: what was asked of a live job, next to its state. */
export function stateLabel(job: {
  readonly state: string;
  readonly cancel_requested?: boolean;
  readonly pause_requested?: boolean;
  readonly paused?: boolean;
}): string {
  if (job.cancel_requested) return `${job.state} (cancelling)`;
  if (job.paused) return "paused";
  return job.pause_requested ? `${job.state} (pausing)` : job.state;
}

// What finished while nobody was listening. The push for it is best-effort and
// lives only in this process, so a restart (the most likely thing to happen to a
// CLI) silently dropped the completion the agent had promised to report. The
// ledger keeps it until a turn carries it, so this ends by itself.
import type { ChatPort } from "@features/chat/domain/chatPort.ts";
import { firstSighting } from "@features/chat/domain/jobSightings.ts";
import { jobEnd } from "../../../../../shared/contracts/jobEnd.ts";

/** Tells `say` about each finished job this chat hasn't heard of. */
export async function missedJobs(
  port: ChatPort,
  say: (params: Record<string, unknown>) => void,
): Promise<void> {
  const res = await port.unreportedJobs();
  if (!res.ok || !Array.isArray(res.value)) return;
  for (const job of res.value) {
    if (job.delivered !== false) continue;
    if (job.state === "queued" || job.state === "running") continue;
    if (typeof job.label !== "string" || job.label === "") continue;
    if (!firstSighting(job.id)) continue;
    say({ label: job.label, state: jobEnd(job.state), job_id: job.id });
  }
}

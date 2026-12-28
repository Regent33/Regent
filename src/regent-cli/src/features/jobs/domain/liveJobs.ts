// Which background jobs are running right now, for the chat status line's
// "⟳ 1 job" (workers T3). Pure: the deacon's `job.started` / `job.finished`
// events move the set, and `job.list` seeds it.

const isLive = (state: unknown): boolean => state === "queued" || state === "running";

/** The live set after one deacon event; the same set when nothing changed. */
export function trackJobs(
  live: ReadonlySet<string>,
  method: string,
  params: Record<string, unknown>,
): ReadonlySet<string> {
  const id = params.job_id;
  if (typeof id !== "string" || id === "") return live;
  if (method === "job.started" && !live.has(id)) return new Set([...live, id]);
  if (method === "job.finished" && live.has(id)) {
    const next = new Set(live);
    next.delete(id);
    return next;
  }
  return live;
}

/** The live jobs in a `job.list` reply. */
export function liveFromList(
  rows: readonly { readonly id?: string; readonly state?: string }[],
): ReadonlySet<string> {
  return new Set(rows.flatMap((r) => (typeof r.id === "string" && isLive(r.state) ? [r.id] : [])));
}

/** What the status line shows: nothing when idle. */
export function statusLabel(count: number): string {
  if (count <= 0) return "";
  return count === 1 ? "⟳ 1 job" : `⟳ ${count} jobs`;
}

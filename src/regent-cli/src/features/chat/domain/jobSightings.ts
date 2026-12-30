// Which finished background jobs this process has already announced.
// Split from useChat (file-size rule).

// Job ids already announced in this process. The live push and the replay are
// two routes to the same news, and a job finishing inside the one-round-trip
// window between subscribing and `job.list` returning arrives on BOTH — the
// reducer has no dedup of its own. Not the durable guard; that is the ledger's
// `delivered_at`, which stops the replay once a turn has carried the result.
const announced = new Set<string>();

/** True the first time this job id is seen, false every time after. */
export function firstSighting(id: unknown): boolean {
  if (typeof id !== "string" || id === "") return true;
  if (announced.has(id)) return false;
  announced.add(id);
  return true;
}

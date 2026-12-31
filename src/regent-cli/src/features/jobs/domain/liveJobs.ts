// Which background jobs are at work right now, for the lines above the status
// line, from the engine's `job.list`.

export interface JobRow {
  readonly id?: string;
  readonly label?: string;
  readonly state?: string;
  readonly step?: number | null;
  /** Seconds since 1970. */
  readonly created_at?: number;
}

export interface LiveJob {
  readonly id: string;
  readonly label: string;
  readonly step: number;
  readonly began: number;
}

const isLive = (state: unknown): boolean => state === "queued" || state === "running";

export function liveFromList(rows: readonly JobRow[]): readonly LiveJob[] {
  return rows.flatMap(({ id, label, state, step, created_at }) =>
    typeof id === "string" && isLive(state)
      ? [{ id, label: label || "a job", step: step ?? 0, began: created_at ?? 0 }]
      : [],
  );
}

/** `job, step 12, 4 min`. */
export function progress(job: LiveJob, now: number): string {
  const minutes = job.began > 0 ? Math.floor((now / 1000 - job.began) / 60) : 0;
  const time =
    minutes < 60 ? `${minutes} min` : `${Math.floor(minutes / 60)} h ${minutes % 60} min`;
  return ["job", job.step > 0 ? `step ${job.step}` : "", minutes > 0 ? time : ""]
    .filter(Boolean)
    .join(", ");
}

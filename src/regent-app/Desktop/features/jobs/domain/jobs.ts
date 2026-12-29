// The background jobs the app shows (workers T3), built from `job.list` plus
// the deacon's three job events. Pure, so the card, the sidebar spinner and
// the header chip all read one list and a test can drive it without a window.
//
// Only live work lives here. A finished job leaves the list at once; the chat
// already announces the outcome (useJobNotices), and the ledger keeps the row.
import { t } from '@/shared/i18n/t';
import type { Questionnaire } from '@/shared/kernel/questionnaire';

export interface JobView {
  readonly id: string;
  readonly label: string;
  /** `queued` | `running`; anything else has left the list. */
  readonly state: string;
  /** Tool calls the worker has made, from the ledger. */
  readonly step: number;
  /** Its latest tool call, e.g. `write_file src/play.tsx`. */
  readonly lastActivity?: string;
  /** The chat that started it: where its card and spinner belong. */
  readonly parentSessionId?: string;
  /** Epoch seconds, for the elapsed time. */
  readonly createdAt: number;
  readonly cancelRequested: boolean;
  /** Asked to pause: it does so after the step it is on. */
  readonly pauseRequested: boolean;
  /** Holding still right now. */
  readonly paused: boolean;
  /** The question it waits on. No open chat shows it, so its card does. */
  readonly asks?: JobAsk;
}

export interface JobAsk {
  /** The worker's own session, which waits for the answer. */
  readonly sessionId: string;
  readonly card?: string;
  /** A question with answers to choose from, else a permission in words. */
  readonly questionnaire?: Questionnaire;
  readonly action: string;
  readonly reason: string;
}

type Params = Readonly<Record<string, unknown>>;

export type JobEvent =
  | { readonly type: 'listed'; readonly rows: readonly unknown[] }
  | { readonly type: 'started'; readonly params: Params; readonly now: number }
  | { readonly type: 'progress'; readonly params: Params }
  | { readonly type: 'finished'; readonly params: Params }
  | { readonly type: 'cancelling'; readonly id: string }
  /** Someone pressed Pause (or Resume) here. */
  | { readonly type: 'pausing'; readonly id: string; readonly pause: boolean }
  /** The worker says it now holds still, or goes on. */
  | { readonly type: 'held'; readonly params: Params; readonly held: boolean };

const isLive = (state: string): boolean => state === 'queued' || state === 'running';
const text = (value: unknown): string | undefined =>
  typeof value === 'string' && value !== '' ? value : undefined;
const count = (value: unknown): number =>
  typeof value === 'number' && Number.isFinite(value) ? value : 0;

function asksOf(value: unknown): JobAsk | undefined {
  if (typeof value !== 'object' || value === null) return undefined;
  const v = value as Params;
  const sessionId = text(v.session_id);
  if (sessionId === undefined) return undefined;
  const q = v.questionnaire as Partial<Questionnaire> | undefined;
  const questionnaire = typeof q?.id === 'string' && Array.isArray(q.questions) ? (q as Questionnaire) : undefined;
  return {
    sessionId, card: text(v.card), questionnaire,
    action: [text(v.tool)?.replace(/_+/g, ' '), text(v.action)].filter(Boolean).join(': '), reason: text(v.reason) ?? '',
  };
}

/** One `job.list` row, or undefined when it is not a usable live job. */
function fromRow(row: unknown): JobView | undefined {
  if (typeof row !== 'object' || row === null) return undefined;
  const r = row as Params;
  const id = text(r.id);
  const state = text(r.state) ?? '';
  if (id === undefined || !isLive(state)) return undefined;
  return {
    id,
    label: text(r.label) ?? id,
    state,
    step: count(r.step),
    lastActivity: text(r.last_activity),
    parentSessionId: text(r.parent_session_id),
    createdAt: count(r.created_at),
    cancelRequested: r.cancel_requested === true,
    pauseRequested: r.pause_requested === true,
    paused: r.paused === true,
    asks: asksOf(r.asks),
  };
}

export function reduceJobs(jobs: readonly JobView[], event: JobEvent): readonly JobView[] {
  switch (event.type) {
    case 'listed':
      return event.rows.flatMap((row) => fromRow(row) ?? []);
    case 'started': {
      const id = text(event.params.job_id);
      if (id === undefined || jobs.some((j) => j.id === id)) return jobs;
      const job: JobView = {
        id,
        label: text(event.params.label) ?? id,
        state: 'running',
        step: 0,
        parentSessionId: text(event.params.parent_session_id),
        createdAt: event.now,
        cancelRequested: false,
        pauseRequested: false,
        paused: false,
      };
      return [...jobs, job];
    }
    case 'progress': {
      const id = text(event.params.job_id);
      return jobs.map((j) =>
        j.id === id
          ? { ...j, step: count(event.params.step), lastActivity: text(event.params.last_activity) ?? j.lastActivity }
          : j,
      );
    }
    case 'finished': {
      const id = text(event.params.job_id);
      return jobs.filter((j) => j.id !== id);
    }
    case 'cancelling':
      return jobs.map((j) => (j.id === event.id ? { ...j, cancelRequested: true } : j));
    // Only what was asked. Whether it holds still is the worker's to say.
    case 'pausing':
      return jobs.map((j) => (j.id === event.id ? { ...j, pauseRequested: event.pause } : j));
    case 'held': {
      const id = text(event.params.job_id);
      return jobs.map((j) => (j.id === id ? { ...j, pauseRequested: event.held, paused: event.held } : j));
    }
  }
}

/** What the card says about a pause, or undefined when nobody asked for one. */
export const pauseText = (job: JobView): string | undefined =>
  job.pauseRequested ? (job.paused ? t().jobs.paused : t().jobs.pausing) : undefined;

export const liveCount = (jobs: readonly JobView[]): number => jobs.length;

/** Chats with work running for them: the sidebar's spinner set. */
export const runningParents = (jobs: readonly JobView[]): ReadonlySet<string> =>
  new Set(jobs.flatMap((j) => (j.parentSessionId === undefined ? [] : [j.parentSessionId])));

export const jobsFor = (jobs: readonly JobView[], sessionId: string | undefined): readonly JobView[] =>
  sessionId === undefined ? [] : jobs.filter((j) => j.parentSessionId === sessionId);

/** What closing the app says while jobs run, or undefined when none do: the
 * jobs live in this window's deacon, so closing it stops them (T7). */
export const closeWarning = (running: number): string | undefined =>
  running > 0 ? t().jobs.closeWarning(running) : undefined;

/** The OS notification for `job.finished`, worded by the job's real end. */
export const jobNotification = (label: string, state: string): { title: string; body: string } => ({
  title: t().jobs.notifyTitle(state),
  body: label,
});


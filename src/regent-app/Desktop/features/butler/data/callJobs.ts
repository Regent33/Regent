// The background jobs that a call began: what they are doing now, the question one
// waits on, and the news when it is over. All of it went to nobody. "Regent
// anywhere didn't even update me" (owner, 2026-12-29): the job had stopped a
// quarter of an hour before Regent said so.
import { SPEECH_URL } from '@/shared/infrastructure/voice/ensure';
import { callHeaders } from '@/features/butler/data/speechClient';
import { CALL_NEWS } from '@/shared/kernel/promptDecorations';
import { isQuestionnaire } from '@/features/butler/data/turnLine';
import { notifyIfAway } from '@/shared/infrastructure/notify';
import { t } from '@/shared/i18n/t';
import type { Questionnaire } from '@/shared/kernel/questionnaire';
import { jobEnd } from '../../../../../shared/contracts/jobEnd';

export interface CallJob {
  readonly id: string;
  readonly label: string;
  readonly state: string;
  readonly step: number;
  /** Its latest tool call, e.g. `blender__execute_blender_code`. */
  readonly doing: string;
  readonly question: Questionnaire | null;
}

export const atWork = (job: CallJob): boolean => job.state === 'queued' || job.state === 'running';

const text = (value: unknown): string => (typeof value === 'string' ? value : '');

export function toJobs(body: unknown): CallJob[] {
  const rows = (body as { jobs?: unknown } | null)?.jobs;
  if (!Array.isArray(rows)) return [];
  return rows.flatMap((row: Record<string, unknown> | null) => {
    const id = text(row?.id);
    if (!row || id === '') return [];
    return [{
      id, label: text(row.label) || id, state: text(row.state), step: typeof row.step === 'number' ? row.step : 0,
      doing: text(row.doing), question: isQuestionnaire(row.question) ? row.question : null,
    }];
  });
}

async function ask(): Promise<CallJob[]> {
  const reply = await fetch(`${SPEECH_URL}/call/jobs`, { method: 'POST', headers: await callHeaders(), signal: AbortSignal.timeout(5000) });
  if (!reply.ok) throw new Error(String(reply.status));
  return toJobs(await reply.json());
}

export interface JobSinks {
  /** A call is open: only then is anything asked, or while a job still works. */
  readonly open: () => boolean;
  /** The jobs at work now. */
  readonly onJobs: (jobs: readonly CallJob[]) => void;
  /** Says it aloud. False: not now, somebody talks. */
  readonly tell: (text: string) => boolean;
  /** The call is over: the news of this one goes to the desktop. */
  readonly away: (job: CallJob) => void;
}

/** How often one job's news is said aloud, when the turn that said it failed. */
const TRIES = 2;

/** One look. `seen` is kept from look to look. */
export function jobWatcher(sinks: JobSinks, look: () => Promise<CallJob[]> = ask) {
  let working = false;
  const told = new Map<string, number>();
  const asked = new Set<string>();
  return async (): Promise<void> => {
    if (!sinks.open() && !working) return;
    const jobs = await look().catch(() => null);
    if (jobs === null) return;
    const now = jobs.filter(atWork);
    working = now.length > 0;
    sinks.onJobs(now);
    const times = (job: CallJob) => told.get(job.id) ?? 0;
    // Until a turn has carried it, the engine lists what is over.
    const over = jobs.filter((job) => !atWork(job) && times(job) < TRIES);
    if (sinks.open()) {
      if (over.length > 0 && sinks.tell(CALL_NEWS)) for (const job of over) told.set(job.id, times(job) + 1);
      return;
    }
    for (const job of over) {
      if (times(job) === 0) sinks.away(job);
      told.set(job.id, TRIES);
    }
    for (const job of now) {
      if (!job.question || asked.has(job.question.id)) continue;
      asked.add(job.question.id);
      sinks.away(job);
    }
  };
}

/** On the desktop, once the call is over: Regent is stuck, done, or asks. */
export function jobAway(job: CallJob): void {
  const s = t().jobs;
  const asks = job.question?.questions[0]?.prompt;
  if (asks !== undefined) return notifyIfAway(s.needsYou, `${job.label}: ${asks.slice(0, 160)}`);
  notifyIfAway(s.notifyTitle(jobEnd(job.state)), job.label);
}

const EVERY_MS = 2500;

/** Looks until it is stopped. */
export function watchJobs(sinks: JobSinks): () => void {
  const look = jobWatcher(sinks);
  let busy = false;
  const timer = setInterval(() => {
    if (busy) return;
    busy = true;
    void look().finally(() => { busy = false; });
  }, EVERY_MS);
  return () => clearInterval(timer);
}

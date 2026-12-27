// A scheduled job as the engine lists it (`cron.list`), and what can be told from it.
export interface LastRun {
  /** The run itself: `job.get` has its whole answer. */
  readonly id: string;
  readonly state: 'running' | 'done' | 'failed' | 'timed_out' | 'stopped';
  readonly error?: string;
  /** When it ended, in seconds. */
  readonly at: number;
}

export interface CronJobRow {
  readonly id: string;
  readonly name: string;
  readonly prompt: string;
  readonly enabled: boolean;
  /** "daily 07:30", "15m", "@<seconds>" or a cron line (domain/plan). */
  readonly schedule?: string;
  /** The chat app it answers in, as "telegram:123". None: here. */
  readonly target?: string;
  readonly nextRunAt?: number;
  readonly lastRunAt?: number;
  readonly lastRun?: LastRun;
}

const text = (value: unknown) => (typeof value === 'string' && value !== '' ? value : undefined);
const number = (value: unknown) => (typeof value === 'number' ? value : undefined);

function readRun(value: unknown): LastRun | undefined {
  const v = Object(value) as Record<string, unknown>;
  const [id, state, at] = [text(v.id), text(v.state), number(v.ended_at)];
  if (id === undefined || state === undefined || at === undefined) return undefined;
  return { id, state: state as LastRun['state'], error: text(v.error), at };
}

export function readJobs(value: unknown): CronJobRow[] {
  return (Array.isArray(value) ? value : []).flatMap((one) => {
    const v = Object(one) as Record<string, unknown>;
    const id = text(v.id);
    if (id === undefined) return [];
    return [{
      id, name: text(v.name) ?? text(v.prompt) ?? id, prompt: text(v.prompt) ?? '', enabled: v.enabled === true, schedule: text(v.schedule), target: text(v.target),
      nextRunAt: number(v.next_run_at), lastRunAt: number(v.last_run_at), lastRun: readRun(v.last_run),
    }];
  });
}

/** After this long nobody is coming for a job that is due: whoever runs it is off. */
const LATE = 300;

export type Standing = 'planned' | 'starting' | 'running' | 'late' | 'off' | 'over';

/** `now` in seconds. `over`: it was to run once, and did. */
export function standing(job: CronJobRow, now: number): Standing {
  if (job.lastRun?.state === 'running') return 'running';
  if (!job.enabled) return job.schedule?.startsWith('@') && Number(job.schedule.slice(1)) <= now ? 'over' : 'off';
  const due = now - (job.nextRunAt ?? now + 1);
  return due < 0 ? 'planned' : due < LATE ? 'starting' : 'late';
}

const NAME_LENGTH = 40;

/** A name for a job nobody named: the beginning of what is asked. */
export function nameFrom(prompt: string): string {
  const line = prompt.trim().split('\n')[0]!.trim();
  const part = line.split(/[.!?:;,](?:\s|$)|[。！？：；，、]/)[0]!.trim();
  const cut = part.length <= NAME_LENGTH ? part : (/^.{1,40}(?=\s)/u.exec(part)?.[0] ?? part.slice(0, NAME_LENGTH)).trim();
  return cut.charAt(0).toLocaleUpperCase() + cut.slice(1);
}

export type Reason = 'credit' | 'key' | 'busy' | 'fault' | 'slow' | 'offline' | 'closed';

const REASONS: readonly (readonly [Reason, RegExp])[] = [
  ['credit', /\b402\b|insufficient (credit|funds|quota)|more credits/i],
  ['key', /\b(401|403)\b|invalid api key|unauthorized/i],
  ['busy', /\b429\b|rate.?limit|overloaded/i],
  ['fault', /\bHTTP 5\d\d\b/],
  ['slow', /deadline|timed out|timeout/i],
  ['offline', /error sending request|connection (refused|reset)|dns/i],
];

/** Why a run failed, if it is one of the usual reasons. */
export function reasonOf(run: LastRun): Reason | undefined {
  if (run.state === 'stopped') return 'closed';
  if (run.state === 'timed_out') return 'slow';
  return REASONS.find(([, known]) => known.test(run.error ?? ''))?.[0];
}

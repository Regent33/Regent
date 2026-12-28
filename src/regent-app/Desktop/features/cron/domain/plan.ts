// When a job runs, as the form has it, and as the engine takes and gives it:
// "daily 07:30", "15m", "@<seconds>" for once, or a cron line.
import { nextByLine } from './cronLine';

export const KINDS = ['daily', 'weekdays', 'days', 'every', 'once', 'custom'] as const;
export type Kind = (typeof KINDS)[number];

/** Every field of the form, so that switching the kind and back loses nothing. */
export interface Plan {
  readonly kind: Kind;
  /** "07:30" */
  readonly time: string;
  /** Sunday is 0. */
  readonly days: readonly number[];
  readonly count: string;
  readonly unit: 'm' | 'h';
  /** "2026-12-27" */
  readonly date: string;
  readonly line: string;
}

const SECONDS = { s: 1, m: 60, h: 3600, d: 86_400 } as const;
const two = (n: number) => String(n).padStart(2, '0');
const clock = (at: Date) => `${two(at.getHours())}:${two(at.getMinutes())}`;
const day = (at: Date) => `${at.getFullYear()}-${two(at.getMonth() + 1)}-${two(at.getDate())}`;

/** What an empty form offers. */
export function firstPlan(now: Date): Plan {
  const tomorrow = new Date(now.getFullYear(), now.getMonth(), now.getDate() + 1);
  return { kind: 'daily', time: '07:30', days: [1], count: '30', unit: 'm', date: day(tomorrow), line: '' };
}

/** A fixed period in seconds: "15m", "2h". */
export function period(schedule: string): number | undefined {
  const [, count, unit] = /^(\d+)([smhd])$/.exec(schedule) ?? [];
  const seconds = Number(count) * SECONDS[unit as keyof typeof SECONDS];
  return seconds > 0 ? seconds : undefined;
}

export function toSchedule(plan: Plan): string | undefined {
  const [, hour, minute] = /^(\d\d):(\d\d)/.exec(plan.time) ?? [];
  const at = `${Number(minute)} ${Number(hour)} * *`;
  if (plan.kind === 'every') return /^\d+$/.test(plan.count) && Number(plan.count) > 0 ? `${Number(plan.count)}${plan.unit}` : undefined;
  if (plan.kind === 'custom') return plan.line.trim().replace(/\s+/g, ' ') || undefined;
  if (hour === undefined) return undefined;
  switch (plan.kind) {
    case 'daily':
      return `daily ${hour}:${minute}`;
    case 'weekdays':
      return `${at} 1-5`;
    case 'days':
      return plan.days.length === 0 ? undefined : `${at} ${[...plan.days].sort((a, b) => a - b).join(',')}`;
    case 'once': {
      const [year, month, date] = plan.date.split('-').map(Number);
      if (!year || !month || !date) return undefined;
      return `@${new Date(year, month - 1, date, Number(hour), Number(minute)).getTime() / 1000}`;
    }
  }
}

export function fromSchedule(schedule: string, now: Date): Plan {
  const plan = firstPlan(now);
  const daily = /^daily (\d\d:\d\d)$/.exec(schedule)?.[1];
  if (daily !== undefined) return { ...plan, kind: 'daily', time: daily };
  if (schedule.startsWith('@')) {
    const at = new Date(Number(schedule.slice(1)) * 1000);
    return { ...plan, kind: 'once', time: clock(at), date: day(at) };
  }
  const seconds = period(schedule);
  if (seconds !== undefined && seconds % 60 === 0) {
    const unit = seconds % 3600 === 0 ? 'h' : 'm';
    return { ...plan, kind: 'every', count: String(seconds / SECONDS[unit]), unit };
  }
  const [, minute, hour, days = ''] = /^(\d+) (\d+) \* \* (\*|1-5|[0-6](?:,[0-6])*)$/.exec(schedule) ?? [];
  if (minute === undefined) return { ...plan, kind: 'custom', line: schedule };
  const time = `${two(Number(hour))}:${two(Number(minute))}`;
  if (days === '*') return { ...plan, kind: 'daily', time };
  if (days === '1-5') return { ...plan, kind: 'weekdays', time };
  return { ...plan, kind: 'days', time, days: days.split(',').map(Number) };
}

/** When it runs next. None: it is over, or nobody can read it. */
export function nextRun(schedule: string, now: Date): Date | undefined {
  const later = (at: Date) => (at > now ? at : undefined);
  const seconds = period(schedule);
  if (seconds !== undefined) return later(new Date(now.getTime() + seconds * 1000));
  if (/^@\d+(\.\d+)?$/.test(schedule)) return later(new Date(Number(schedule.slice(1)) * 1000));
  const [, hour, minute] = /^daily (\d\d):(\d\d)$/.exec(schedule) ?? [];
  return nextByLine(hour === undefined ? schedule : `${Number(minute)} ${Number(hour)} * * *`, now);
}

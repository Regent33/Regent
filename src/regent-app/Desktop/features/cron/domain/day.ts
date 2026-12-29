// Today as 48 half hours, with the jobs that ran or will run in each.
import type { CronJobRow } from '@/features/cron/domain/job';

export interface HalfHour {
  readonly past: boolean;
  readonly jobs: readonly string[];
}

export function halfHour(at: Date): number {
  return at.getHours() * 2 + Math.floor(at.getMinutes() / 30);
}

export function halfHours(jobs: readonly CronJobRow[], now: Date): HalfHour[] {
  const names = Array.from({ length: 48 }, (): Set<string> => new Set());
  for (const job of jobs) {
    if (!job.enabled) continue;
    for (const seconds of [job.lastRunAt, job.nextRunAt]) {
      if (seconds === undefined) continue;
      const at = new Date(seconds * 1000);
      if (at.toDateString() === now.toDateString()) names[halfHour(at)]!.add(job.name);
    }
  }
  return names.map((set, i) => ({ past: i < halfHour(now), jobs: [...set] }));
}

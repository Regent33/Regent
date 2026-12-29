'use client';
// Today as a row of dots, one for each half hour. A job is a large teal one, and
// a bar stands where the day is now.
import { Fragment } from 'react';
import { t } from '@/shared/i18n/t';
import { halfHour, halfHours } from '@/features/cron/domain/day';
import { timeText } from '@/shared/utils/when';
import type { CronJobRow } from '@/features/cron/domain/job';
import { useNow } from '@/features/cron/viewmodels/useNow';

const clock = (half: number) => timeText(new Date(2000, 0, 1, 0, half * 30));

export function DayStrip({ jobs }: { jobs: readonly CronJobRow[] }) {
  const s = t().cron;
  const now = useNow(60_000);
  const day = halfHours(jobs, now);
  const busy = day.flatMap((half, i) => (half.jobs.length === 0 ? [] : `${half.jobs.join(', ')} ${clock(i)}`));
  return (
    <div role="img" aria-label={s.today(busy)} className="card-paper rounded-xl px-5.5 pt-3.5 pb-3.25">
      <div className="flex h-12 items-center justify-between">
        {day.map((half, i) => (
          <Fragment key={i}>
            {i === halfHour(now) && <span className="h-10.5 w-0.75 flex-none rounded-full bg-text-primary" />}
            <span
              title={half.jobs.length === 0 ? undefined : `${half.jobs.join(', ')}, ${clock(i)}`}
              className={`flex-none rounded-full ${
                half.jobs.length === 0
                  ? `size-1.25 bg-text-primary ${half.past ? 'opacity-13' : 'opacity-34'}`
                  : `-mx-1.75 size-4.75 bg-accent ${half.past ? 'opacity-30' : ''}`
              }`}
            />
          </Fragment>
        ))}
      </div>
      <div className="mt-1.5 flex justify-between text-xs text-text-tertiary tabular-nums">
        {[0, 12, 24, 36, 48].map((half) => (
          <span key={half}>{clock(half)}</span>
        ))}
      </div>
    </div>
  );
}

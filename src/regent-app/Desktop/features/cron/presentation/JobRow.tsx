'use client';
// One job: how often it runs and when next, what came of the last time, and
// what can be done with it.
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { PencilIcon } from '@/shared/ui/iconsShell';
import { BinIcon, RunIcon } from '@/shared/ui/iconsPages';
import { Switch } from '@/shared/ui/Switch';
import { type CronJobRow, reasonOf, standing } from '@/features/cron/domain/job';
import { appOf, whenInText, scheduleText } from '@/features/cron/domain/words';

export interface JobActions {
  readonly onChange: () => void;
  readonly onRun: () => void;
  readonly onRemove: () => void;
  readonly onAnswer: () => void;
  readonly onSwitch: (on: boolean) => void;
}

const LINK = 'shrink-0 cursor-pointer rounded-sm text-text-primary underline decoration-stroke-primary underline-offset-3 hover:decoration-current';

/** How the last run went; what is going on now takes its place. */
function Last({ job, going, now, onAnswer }: { job: CronJobRow; going: string | undefined; now: Date; onAnswer: () => void }) {
  const s = t().cron;
  const run = job.lastRun;
  if (going !== undefined) return <span className="text-accent-hover">{going}</span>;
  if (run === undefined) return job.lastRunAt === undefined ? s.neverRan : s.lastRun(whenInText(new Date(job.lastRunAt * 1000), now));
  const at = new Date(run.at * 1000);
  if (run.state === 'done') {
    return (
      <>
        <span className="truncate">{s.lastRun(whenInText(at, now))}</span>
        <button type="button" className={LINK} onClick={onAnswer}>
          {s.seeAnswer}
        </button>
      </>
    );
  }
  const reason = reasonOf(run);
  return (
    <>
      <span className="truncate text-danger">
        {s.failed(whenInText(at, now))} {reason !== undefined && s.why[reason]}
      </span>
      <button type="button" className={LINK} onClick={onAnswer}>
        {s.seeWhy}
      </button>
    </>
  );
}

export function JobRow({ job, now, actions }: { job: CronJobRow; now: Date; actions: JobActions }) {
  const s = t().cron;
  const state = standing(job, now.getTime() / 1000);
  const next = job.nextRunAt === undefined ? undefined : whenInText(new Date(job.nextRunAt * 1000), now);
  const app = appOf(job.target);
  const plan = [
    job.schedule === undefined ? undefined : scheduleText(job.schedule, now),
    state === 'off' ? s.off : state === 'over' ? s.over : next === undefined || state === 'starting' || state === 'running' || job.schedule?.startsWith('@') ? undefined : state === 'late' ? s.late(next) : s.next(next),
    app === undefined ? undefined : s.answersIn(app),
  ].filter((part) => part !== undefined);
  const button = (label: string, icon: React.ReactNode, onClick: () => void) => (
    <Button variant="ghost" size="iconSm" title={label} aria-label={`${label}: ${job.name}`} onClick={onClick}>
      {icon}
    </Button>
  );
  return (
    <li className="on-paper flex items-center gap-4.5 px-1 py-3">
      <div className="min-w-0 flex-1 text-[13px] text-text-secondary">
        <p className="truncate text-[13.5px] font-semibold text-text-primary" title={job.prompt}>
          {job.name}
        </p>
        <p className="flex min-w-0 gap-x-3.5">
          {plan.map((part) => (
            <span key={part} className="truncate">
              {part}
            </span>
          ))}
        </p>
        <div role="status" className="flex min-w-0 gap-2">
          <Last job={job} going={state === 'running' ? s.running : state === 'starting' ? s.starting : undefined} now={now} onAnswer={actions.onAnswer} />
        </div>
      </div>
      <div className="flex shrink-0 items-center gap-1">
        {button(s.runNow, <RunIcon className="size-4" />, actions.onRun)}
        {button(s.change, <PencilIcon className="size-4" />, actions.onChange)}
        {button(s.remove, <BinIcon className="size-4" />, actions.onRemove)}
      </div>
      {/* One that was to run once and did has nothing to switch on: it needs a new time. */}
      <Switch checked={job.enabled} disabled={state === 'over'} label={job.name} onChange={actions.onSwitch} />
    </li>
  );
}

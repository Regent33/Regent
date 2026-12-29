'use client';
// What stands in the form of a job, and what it comes to: the schedule for the
// engine, a line that says it in words, or what is still missing.
import { useState } from 'react';
import { letGo, useKept } from '@/shared/ui/useKept';
import { t } from '@/shared/i18n/t';
import { type CronJobRow, nameFrom } from '@/features/cron/domain/job';
import { type Plan, firstPlan, fromSchedule, nextRun, toSchedule } from '@/features/cron/domain/plan';
import { whenInText, scheduleText } from '@/features/cron/domain/words';
import type { JobWords } from '@/features/cron/viewmodels/useCronJobs';
import { useNow } from '@/features/cron/viewmodels/useNow';

const KEYS = ['kind', 'time', 'days', 'count', 'unit', 'date', 'line'] as const;

/** The schedule and its next time; for once those are the same. */
function inWords(schedule: string, next: Date, now: Date): string {
  const when = scheduleText(schedule, now);
  return schedule.startsWith('@') ? when : t().cron.form.says(when, t().cron.next(whenInText(next, now)));
}

/** Why there is no next time. `quiet`: not begun yet, so no fault. */
function missing(plan: Plan, schedule: string | undefined): { text: string; quiet: boolean } {
  const s = t().cron.form;
  switch (plan.kind) {
    case 'every':
      return { text: s.needNumber, quiet: plan.count === '' };
    case 'custom':
      return schedule === undefined ? { text: s.needLine, quiet: true } : { text: s.badLine, quiet: schedule.split(' ').length < 5 };
    case 'days':
      return plan.time === '' ? { text: s.needTime, quiet: true } : { text: s.needDay, quiet: true };
    case 'once':
      return schedule === undefined ? { text: s.needTime, quiet: true } : { text: s.needLater, quiet: false };
    default:
      return { text: s.needTime, quiet: true };
  }
}

export function useJobForm(job: CronJobRow | undefined, save: (words: JobWords, id?: string) => Promise<string | undefined>) {
  const now = useNow(10_000);
  const fresh = (field: string) => (job === undefined ? `job.${field}` : undefined);
  const [prompt, setPrompt] = useKept(fresh('prompt'), job?.prompt ?? '');
  const [ownName, setOwnName] = useKept(fresh('name'), job?.name);
  const [before] = useState(() => (job?.schedule === undefined ? firstPlan(now) : fromSchedule(job.schedule, now)));
  const [plan, setPlan] = useKept(fresh('plan'), before);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string>();
  /** A step in the form: what was refused is being put right. */
  const edit = <T,>(set: (value: T) => void) => (value: T) => {
    setError(undefined);
    set(value);
  };

  // As long as only its words change, a job keeps its time to the second, and one
  // that has run its time that is over.
  const untouched = job !== undefined && KEYS.every((key) => plan[key] === before[key]);
  const schedule = untouched ? job.schedule : toSchedule(plan);
  const next = schedule === undefined ? undefined : nextRun(schedule, now);
  const name = ownName ?? nameFrom(prompt);
  const ready = prompt.trim() !== '' && (next !== undefined || untouched);

  return {
    prompt, name, plan, busy, error, ready,
    setPrompt: edit(setPrompt),
    setName: edit(setOwnName),
    /** An emptied name fills itself in again. */
    nameLeft: () => ownName?.trim() === '' && setOwnName(undefined),
    pick: edit((more: Partial<Plan>) => setPlan({ ...plan, ...more })),
    says: next !== undefined && schedule !== undefined ? inWords(schedule, next, now) : undefined,
    /** For asking in a chat instead: what was filled in goes along. */
    asked: prompt.trim() === '' || next === undefined || schedule === undefined ? t().cron.draft + prompt.trim() : `${scheduleText(schedule, now)}, ${prompt.trim()}`,
    lacks: next === undefined ? { ...missing(plan, schedule), ...(untouched && { quiet: true }) } : undefined,
    /** True when it is saved. */
    submit: async (): Promise<boolean> => {
      if (!ready || busy) return false;
      setBusy(true);
      setError(undefined);
      const whole = { name: name.trim() || nameFrom(prompt) || prompt.trim(), prompt: prompt.trim(), schedule };
      const why = await save(job === undefined ? whole : { ...whole, schedule: untouched ? undefined : schedule }, job?.id);
      setBusy(false);
      setError(why);
      if (why === undefined && job === undefined) letGo('job');
      return why === undefined;
    },
  };
}

export type JobFormState = ReturnType<typeof useJobForm>;

'use client';
// The scheduled jobs as the engine has them (`cron.*`), and what can be done with
// one. The terminal, a chat or another window may change them too, and a job runs
// by itself: the list is read again every moment, and at once after our own steps.
import { useCallback, useEffect, useRef, useState } from 'react';
import { AGENTS_REFRESH_MS } from '@/app/config/refresh';
import { t } from '@/shared/i18n/t';
import { deaconRequest, deaconRequestRetry, isTauri } from '@/shared/infrastructure/rpc/client';
import { recall, remember } from '@/shared/infrastructure/rpc/remembered';
import { watchQuery } from '@/shared/infrastructure/rpc/watchQuery';
import { subscribe } from '@/shared/state/deaconBus';
import { type CronJobRow, readJobs } from '@/features/cron/domain/job';

/** What the form fills in. A job being changed sends only what is different. */
export interface JobWords {
  readonly name?: string;
  readonly prompt?: string;
  readonly schedule?: string;
}

export interface CronJobsState {
  readonly jobs: readonly CronJobRow[];
  readonly loading: boolean;
  readonly error?: string;
  /** A new job, or another version of the one with this id. Answers with why not. */
  readonly save: (words: JobWords, id?: string) => Promise<string | undefined>;
  readonly setEnabled: (id: string, enabled: boolean) => void;
  readonly runNow: (id: string) => void;
  readonly remove: (id: string) => void;
}

const same = (a: readonly CronJobRow[], b: readonly CronJobRow[]) => JSON.stringify(a) === JSON.stringify(b);

/** The engine's two refusals in plain words; anything else as it is. */
function plainly(why: string): string {
  const s = t().cron.form;
  if (/in the past/.test(why)) return s.needLater;
  return s.notSaved(/invalid schedule/i.test(why) ? s.badLine : why);
}

export function useCronJobs(): CronJobsState {
  const [before] = useState(() => recall('cron.list', {})?.value);
  const [jobs, setJobs] = useState<readonly CronJobRow[]>(() => readJobs(before));
  const [loading, setLoading] = useState(before === undefined);
  const [readError, setReadError] = useState<string>();
  const [stepError, setStepError] = useState<string>();
  const feed = useRef<{ refresh: () => void }>(undefined);

  useEffect(() => {
    if (!isTauri()) return setLoading(false);
    const query = watchQuery(
      () => deaconRequestRetry('cron.list', {}),
      (result) => {
        setLoading(false);
        setReadError(result.ok ? undefined : result.error.message);
        if (!result.ok) return;
        remember('cron.list', {}, result.value);
        const read = readJobs(result.value);
        setJobs((now) => (same(now, read) ? now : read));
      },
      // A chat may just have made one.
      (refresh) => subscribe({ method: 'turn.complete' }, refresh),
      AGENTS_REFRESH_MS,
    );
    feed.current = query;
    return query.close;
  }, []);

  /** Shows the step at once, and drops a list that was read before it. */
  const step = useCallback((method: string, params: Record<string, unknown>, show: (now: readonly CronJobRow[]) => readonly CronJobRow[]) => {
    setStepError(undefined);
    setJobs(show);
    void deaconRequest(method, params).then((result) => {
      if (!result.ok) setStepError(result.error.message);
      feed.current?.refresh();
    });
    feed.current?.refresh();
  }, []);

  const save = useCallback(async (words: JobWords, id?: string) => {
    const result = await deaconRequest<{ updated?: boolean }>(id === undefined ? 'cron.add' : 'cron.edit', { ...words, id });
    feed.current?.refresh();
    if (!result.ok) return plainly(result.error.message);
    return result.value?.updated === false ? t().cron.form.gone : undefined;
  }, []);

  const change = (id: string, more: Partial<CronJobRow>) => (now: readonly CronJobRow[]) => now.map((job) => (job.id === id ? { ...job, ...more } : job));
  return {
    jobs,
    loading,
    error: stepError ?? readError,
    save,
    setEnabled: (id, enabled) => step('cron.set_enabled', { id, enabled }, change(id, { enabled })),
    // The engine switches a job on that is run, and picks it up within moments.
    runNow: (id) => step('cron.run', { id }, change(id, { enabled: true, nextRunAt: Date.now() / 1000 })),
    remove: (id) => step('cron.remove', { id }, (now) => now.filter((job) => job.id !== id)),
  };
}

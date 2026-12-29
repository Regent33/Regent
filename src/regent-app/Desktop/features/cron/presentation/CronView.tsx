'use client';
// Schedule: what Regent does on its own. Today as a row of dots, then the jobs.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ConfirmDialog } from '@/shared/ui/ConfirmDialog';
import { EmptyState } from '@/shared/ui/EmptyState';
import { ErrorState } from '@/shared/ui/ErrorState';
import { AddIcon } from '@/shared/ui/iconsPages';
import { PageFrame, Skeleton } from '@/shared/ui/PageFrame';
import { usePresence } from '@/shared/ui/usePresence';
import { AnswerSheet } from '@/features/cron/presentation/AnswerSheet';
import { DayStrip } from '@/features/cron/presentation/DayStrip';
import { JobForm } from '@/features/cron/presentation/JobForm';
import { JobRow } from '@/features/cron/presentation/JobRow';
import type { CronJobRow, LastRun } from '@/features/cron/domain/job';
import { useCronJobs } from '@/features/cron/viewmodels/useCronJobs';
import { useNow } from '@/features/cron/viewmodels/useNow';

/** What stands before the page. The run that was opened stays, whatever runs meanwhile. */
type Open = { readonly form: CronJobRow | 'new' } | { readonly job: CronJobRow; readonly run: LastRun };

export function CronView() {
  const s = t().cron;
  const vm = useCronJobs();
  const now = useNow(5_000);
  const [open, setOpen] = useState<Open>();
  const [removing, setRemoving] = useState<CronJobRow>();
  const { shown, closing } = usePresence(open);
  const close = () => setOpen(undefined);
  return (
    <PageFrame
      title={s.title}
      about={s.about}
      action={
        <Button onClick={() => setOpen({ form: 'new' })}>
          <AddIcon className="size-4" />
          {s.newJob}
        </Button>
      }
    >
      {vm.error !== undefined && <ErrorState compact description={vm.error} />}
      <DayStrip jobs={vm.jobs} />
      {vm.loading && vm.jobs.length === 0 ? (
        <div className="mt-4 grid gap-2">
          {[0, 1, 2].map((i) => (
            <Skeleton key={i} className="h-16" />
          ))}
        </div>
      ) : vm.jobs.length === 0 ? (
        vm.error === undefined && (
          <div className="on-paper alone mx-auto mt-10 w-max max-w-full">
            <EmptyState title={s.empty} hint={s.emptyHint} />
          </div>
        )
      ) : (
        <ul className="mt-4">
          {vm.jobs.map((job) => (
            <JobRow
              key={job.id}
              job={job}
              now={now}
              actions={{
                onChange: () => setOpen({ form: job }),
                onRun: () => vm.runNow(job.id),
                onRemove: () => setRemoving(job),
                onAnswer: () => job.lastRun !== undefined && setOpen({ job, run: job.lastRun }),
                onSwitch: (on) => vm.setEnabled(job.id, on),
              }}
            />
          ))}
        </ul>
      )}
      {shown !== undefined && 'form' in shown && <JobForm job={shown.form === 'new' ? undefined : shown.form} save={vm.save} closing={closing} onClose={close} />}
      {shown !== undefined && 'run' in shown && (
        <AnswerSheet
          job={shown.job}
          run={shown.run}
          closing={closing}
          onAgain={() => {
            vm.runNow(shown.job.id);
            close();
          }}
          onClose={close}
        />
      )}
      {removing !== undefined && (
        <ConfirmDialog
          title={s.removeTitle}
          description={s.removeAbout(removing.name)}
          confirmLabel={s.remove}
          cancelLabel={t().profiles.cancel}
          onCancel={() => setRemoving(undefined)}
          onConfirm={() => {
            vm.remove(removing.id);
            setRemoving(undefined);
          }}
        />
      )}
    </PageFrame>
  );
}

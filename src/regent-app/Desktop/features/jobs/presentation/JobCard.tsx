'use client';
// One background job, in the chat that started it: what it is, how far it
// has got, what it did last, and how long it has run. "View work" opens the
// worker's transcript read-only; "Tell it" sends the worker a line it reads
// before its next step; "Pause" holds it there; "Stop" asks the deacon to
// cancel it, which lands within 15 s and then reports itself through
// `job.finished`.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { type JobView, pauseText } from '@/features/jobs/domain/jobs';
import { cancelJob, pauseJob } from '@/features/jobs/viewmodels/useJobs';
import { JobAsks } from '@/features/jobs/presentation/JobAsks';
import { JobSpinner } from '@/features/jobs/presentation/JobSpinner';
import { JobTell } from '@/features/jobs/presentation/JobTell';
import { JobWork } from '@/features/jobs/presentation/JobWork';
import { useAge } from '@/features/jobs/viewmodels/useAge';

export function JobCard({ job }: { job: JobView }) {
  const s = t().jobs;
  const age = useAge(job.createdAt);
  const [viewing, setViewing] = useState(false);
  /** Undefined until it was opened once: closing gives "Tell it" the focus back. */
  const [telling, setTelling] = useState<boolean>();
  /** What came of telling it something, shown until its next step. */
  const [reply, setReply] = useState<{ readonly text: string; readonly step: number }>();
  const news = reply?.step === job.step ? reply.text : pauseText(job);

  return (
    <div
      role="group"
      aria-label={s.cardLabel(job.label)}
      title={s.undoNote(job.id)}
      className="@container glass-bar flex flex-wrap items-center gap-x-3 gap-y-1 rounded-2xl py-2 pr-2 pl-3.5"
    >
      <JobSpinner className="size-3.5" still={job.paused && job.pauseRequested} />
      <div className="min-w-24 flex-1">
        <p className="truncate text-[13px] font-medium text-text-primary">{job.label}</p>
        <p className="flex min-w-0 items-baseline gap-1.5 text-[11px] text-text-tertiary">
          <span role="status" className="max-w-full shrink-0 truncate empty:-mr-1.5">
            {news}
          </span>
          {news === undefined && <span className="shrink-0">{job.step === 0 ? s.starting : s.step(job.step)}</span>}
          {job.lastActivity !== undefined && (
            <span className="truncate font-mono" title={job.lastActivity}>
              {job.lastActivity}
            </span>
          )}
        </p>
      </div>
      {telling === true ? (
        <JobTell
          job={job}
          onClose={() => setTelling(false)}
          onSent={(told) => {
            setReply({ text: told ? s.told : s.tellFailed, step: job.step });
            if (told) setTelling(false);
          }}
        />
      ) : (
        // In a narrow chat the clock goes first, then the buttons take a row.
        <div className="ml-auto flex shrink-0 items-center">
          <span className="shrink-0 text-[11px] @max-md:hidden tabular-nums text-text-tertiary" aria-live="off">
            {s.elapsed(age)}
          </span>
          <Button
            variant="ghost"
            size="sm"
            autoFocus={telling === false}
            disabled={job.cancelRequested}
            aria-label={s.tellLabel(job.label)}
            onClick={() => setTelling(true)}
          >
            {s.tell}
          </Button>
          <Button
            variant="ghost"
            size="sm"
            disabled={job.cancelRequested}
            aria-label={job.pauseRequested ? s.resumeLabel(job.label) : s.pauseLabel(job.label)}
            onClick={() => void pauseJob(job.id, !job.pauseRequested)}
          >
            {job.pauseRequested ? s.resume : s.pause}
          </Button>
          <Button variant="ghost" size="sm" onClick={() => setViewing(true)}>
            {s.view}
          </Button>
          <Button
            variant="ghost"
            size="sm"
            disabled={job.cancelRequested}
            aria-label={job.cancelRequested ? s.cancelling : s.cancelLabel(job.label)}
            onClick={() => cancelJob(job.id)}
          >
            {job.cancelRequested ? s.cancelling : s.cancel}
          </Button>
        </div>
      )}
      {job.asks && <JobAsks key={job.asks.card ?? job.asks.questionnaire?.id} asks={job.asks} />}
      {viewing && <JobWork job={job} onClose={() => setViewing(false)} />}
    </div>
  );
}

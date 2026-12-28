'use client';
// What came of a job's last run: Regent's whole answer, or why there is none.
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { Markdown } from '@/shared/ui/Markdown';
import { Overlay } from '@/shared/ui/Overlay';
import { Skeleton } from '@/shared/ui/PageFrame';
import { useEscape } from '@/shared/ui/useEscape';
import { type CronJobRow, type LastRun, reasonOf } from '@/features/cron/domain/job';
import { whenInText } from '@/features/cron/domain/words';
import { useAnswer } from '@/features/cron/viewmodels/useAnswer';

export function AnswerSheet({ job, run, closing, onAgain, onClose }: {
  job: CronJobRow;
  run: LastRun;
  closing: boolean;
  onAgain: () => void;
  onClose: () => void;
}) {
  const s = t().cron;
  const answer = useAnswer(run.id);
  useEscape(onClose);
  const [at, now] = [new Date(run.at * 1000), new Date()];
  const good = run.state === 'done';
  const reason = reasonOf(run);
  const error = answer?.error ?? run.error;
  return (
    <Overlay small label={job.name} closeLabel={s.form.close} closing={closing} onClose={onClose}>
      <div data-autofocus tabIndex={-1} className="min-h-0 overflow-y-auto px-7 pt-5.5 pb-6 outline-none!">
        <h2 className="pr-10 text-xl font-[640] tracking-[-0.018em] text-pretty wrap-anywhere">{job.name}</h2>
        <p className={`mt-1 text-[13px] ${good ? 'text-text-secondary' : 'text-danger'}`}>{good ? s.lastRun(whenInText(at, now)) : s.failed(whenInText(at, now))}</p>
        {good ? (
          <div className="mt-4 text-[13.5px] wrap-anywhere">
            {answer === undefined ? <Skeleton className="h-24" /> : answer.text !== undefined ? <Markdown text={answer.text} /> : <p className="text-text-secondary">{answer.error ?? s.noAnswer}</p>}
          </div>
        ) : (
          <>
            {reason !== undefined && <p className="mt-4">{s.why[reason]}</p>}
            {error !== undefined && <p className="mt-3 max-h-60 overflow-y-auto rounded-lg bg-well px-4 py-3 font-mono text-xs whitespace-pre-wrap wrap-anywhere text-text-secondary select-text">{error}</p>}
          </>
        )}
        <div className="mt-5">
          <Button variant={good ? 'secondary' : 'default'} onClick={onAgain}>
            {s.runNow}
          </Button>
        </div>
      </div>
    </Overlay>
  );
}

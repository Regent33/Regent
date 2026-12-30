'use client';
// Under the pill: what a background job is doing right now, and the question it
// waits on. A job works unseen, so without this a call only said "still running".
import type { CallJob } from '@/features/butler/data/callJobs';
import { AskCard } from '@/features/companion/presentation/AskCard';
import { GLASS } from '@/features/companion/presentation/PillParts';
import { t } from '@/shared/i18n/t';
import type { QuestionnaireAnswer } from '@/shared/kernel/questionnaire';

/** `blender__execute_blender_code tower.py` as people say it. */
const plain = (doing: string) => doing.replace(/_+/g, ' ');

export function JobBubble({ job, onAnswer }: { job: CallJob; onAnswer: (answer: QuestionnaireAnswer) => void }) {
  const s = t().jobs;
  return (
    <div role="group" aria-label={s.cardLabel(job.label)}
      className={`w-fit max-w-full rounded-[18px] px-3.5 py-2 text-[13px] leading-[1.45] motion-safe:animate-[fadeIn_150ms_var(--ease-pop)] ${GLASS}`}>
      <p className="flex min-w-0 items-center gap-2 font-semibold">
        <span aria-hidden className={`size-1.5 shrink-0 rounded-full ${job.question ? 'bg-[#F2B84B]' : 'bg-accent motion-safe:animate-pulse'}`} />
        <span className="truncate">{job.label}</span>
      </p>
      <p role="status" className="truncate text-[12px] text-white/70">
        {job.question ? s.needsYou : job.step === 0 ? s.starting : `${s.step(job.step)}${job.doing ? ` · ${plain(job.doing)}` : ''}`}
      </p>
      {job.question && <AskCard questionnaire={job.question} onAnswer={onAnswer} spoken={false} />}
    </div>
  );
}

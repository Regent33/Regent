'use client';
// The question a background job waits on, on its card in the chat. It went to a
// chat nobody has open, ran out, and the job gave up (owner, 2026-12-29).
import { useState } from 'react';
import type { JobAsk } from '@/features/jobs/domain/jobs';
import { answerJob } from '@/features/jobs/viewmodels/useJobs';
import { t } from '@/shared/i18n/t';
import type { QuestionnaireAnswer } from '@/shared/kernel/questionnaire';
import { Button } from '@/shared/ui/Button';
import { QuestionCard } from '@/shared/ui/question/QuestionCard';

export function JobAsks({ asks }: { asks: JobAsk }) {
  const s = t();
  const [sent, setSent] = useState(false);
  const reply = (answer: QuestionnaireAnswer | boolean) => {
    setSent(true);
    void answerJob(asks, answer).finally(() => setSent(false));
  };
  return (
    <div className="basis-full pt-1 pr-1.5 pb-0.5">
      <p role="status" className="text-xs font-medium text-text-primary">{s.jobs.needsYou}</p>
      {asks.questionnaire ? (
        <QuestionCard questionnaire={asks.questionnaire} onRespond={reply} />
      ) : (
        <>
          <p className="mt-1 max-h-32 overflow-y-auto text-xs wrap-anywhere text-text-secondary">{asks.action}</p>
          {asks.reason !== '' && <p className="mt-1 text-xs text-pretty text-text-tertiary">{asks.reason}</p>}
          <div className="mt-2 flex justify-end gap-2">
            <Button size="sm" variant="secondary" disabled={sent} onClick={() => reply(false)}>{s.chat.transcript.deny}</Button>
            <Button size="sm" disabled={sent} onClick={() => reply(true)}>{s.chat.transcript.approve}</Button>
          </div>
        </>
      )}
    </div>
  );
}

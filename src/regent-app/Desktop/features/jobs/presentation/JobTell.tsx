'use client';
// "Tell it something": one line for a running job, in its card's row. Enter
// sends, Escape closes. The words stay in the field when they could not be
// sent.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import type { JobView } from '@/features/jobs/domain/jobs';
import { tellJob } from '@/features/jobs/viewmodels/useJobs';

export function JobTell({ job, onSent, onClose }: {
  job: JobView;
  /** Whether the job got it. */
  onSent: (told: boolean) => void;
  onClose: () => void;
}) {
  const s = t().jobs;
  const [text, setText] = useState('');
  const [sending, setSending] = useState(false);
  const words = text.trim();

  const send = async () => {
    if (words === '' || sending) return;
    setSending(true);
    const told = await tellJob(job.id, words);
    setSending(false);
    onSent(told);
  };

  return (
    <form
      className="flex min-w-60 flex-[2] items-center gap-2"
      onSubmit={(e) => {
        e.preventDefault();
        void send();
      }}
      onKeyDown={(e) => {
        if (e.key !== 'Escape') return;
        e.stopPropagation();
        onClose();
      }}
    >
      <input
        autoFocus
        value={text}
        onChange={(e) => setText(e.target.value)}
        placeholder={s.tellHint}
        aria-label={s.tellLabel(job.label)}
        autoComplete="off"
        className="min-w-0 flex-1 rounded-md bg-well px-2.5 py-1.5 text-xs text-text-primary outline-none placeholder:text-text-tertiary"
      />
      <Button size="sm" type="submit" disabled={words === '' || sending}>
        {s.send}
      </Button>
      <Button variant="ghost" size="sm" onClick={onClose}>
        {s.close}
      </Button>
    </form>
  );
}

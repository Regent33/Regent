'use client';
// "Should Regent remember this?": what he would keep about you, and your yes or
// no. The same card in the chat and on a call.
import type { MouseEvent } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';

export function KeepCard({ content, refused, onAnswer }: {
  content: string | undefined;
  /** Why the last answer didn't work. */
  refused?: string;
  onAnswer: (yes: boolean) => void;
}) {
  const s = t().chat.keep;
  // The next one takes this one's place, so the second press of a double click
  // would answer something nobody has read.
  const press = (yes: boolean) => (e: MouseEvent) => {
    if (e.detail < 2) onAnswer(yes);
  };
  return (
    <div role="group" aria-label={s.title} className="flex w-full flex-wrap items-center gap-x-3 gap-y-2 py-2 pr-2 pl-3.5">
      <div className="min-w-48 flex-1">
        <p className="text-[13px] font-medium text-text-primary">{s.title}</p>
        <p className="max-h-24 overflow-y-auto text-[13px] break-words whitespace-pre-wrap text-text-primary">{content}</p>
        {refused === undefined
          ? <p className="text-[11px] text-text-secondary">{s.why}</p>
          : <p role="alert" className="text-[11px] text-danger">{refused}</p>}
      </div>
      <div className="ml-auto flex shrink-0 items-center gap-1">
        <Button variant="ghost" size="sm" onClick={press(false)}>{s.no}</Button>
        <Button size="sm" onClick={press(true)}>{s.yes}</Button>
      </div>
    </div>
  );
}

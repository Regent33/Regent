'use client';
// What he would like to remember from this call, over the bar. He asks it aloud
// too; a yes or no you say or press answers it.
import { useEffect } from 'react';
import { type CallKeep as Save, decideKeep, dropKeep } from '@/features/butler/data/callKeep';
import { t } from '@/shared/i18n/t';
import { KeepCard } from '@/shared/ui/KeepCard';

export function CallKeep({ save, rows }: {
  save: Save | null;
  /** What stands over the bar already: the box you type in, files that wait. */
  rows: number;
}) {
  useEffect(() => dropKeep, []); // the call is over: it waits in the chat
  return (
    <div aria-live="polite">
      {save !== null && (
        <div className="call-files call-keep glass-bar" style={{ translate: `-50% ${-66 * rows}px` }}>
          <KeepCard key={save.id} content={save.content} refused={save.lost ? t().butler.companion.answerLost : undefined} onAnswer={(yes) => void decideKeep(yes)} />
        </div>
      )}
    </div>
  );
}

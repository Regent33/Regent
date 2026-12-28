'use client';
// What the model thought before it answered: one quiet row, folded. While it
// thinks the time runs and the text can be opened as it is written; after
// that it says how long it took.
import { useEffect, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { ChevronRightIcon } from '@/shared/ui/iconsShell';
import { Markdown } from '@/shared/ui/Markdown';

/** 12400 → "12s", 65000 → "1m 5s". */
const time = (ms: number): string => t().chat.transcript.time(Math.max(1, Math.round(ms / 1000)));

/** `ms`, and on from there every second while `live`: a model can think for
 * a while without a word. */
function useRunning(ms: number, live: boolean): number {
  const [began] = useState(() => performance.now() - ms);
  const [now, setNow] = useState(ms);
  useEffect(() => {
    if (!live) return;
    const id = setInterval(() => setNow(performance.now() - began), 1000);
    return () => clearInterval(id);
  }, [live, began]);
  return live ? Math.max(now, ms) : ms;
}

export function ThinkingRow({ text, ms, live = false }: { text: string; ms?: number; live?: boolean }) {
  const s = t().chat.transcript;
  const [open, setOpen] = useState(false);
  const shown = useRunning(ms ?? 0, live);
  return (
    <details className="group" onToggle={(event) => setOpen(event.currentTarget.open)}>
      <summary className="flex w-fit cursor-pointer list-none items-center gap-1.25 rounded-sm text-[13px] text-text-tertiary hover:text-text-primary focus-visible:outline-2 focus-visible:outline-accent [&::-webkit-details-marker]:hidden">
        <span>{live || ms === undefined ? s.thinking : s.thoughtFor(time(shown))}</span>
        {live && <span className="tabular-nums">{time(shown)}</span>}
        <ChevronRightIcon className="size-3.5 transition-transform group-open:rotate-90" />
      </summary>
      {/* Only while it is open: a long thought is work to lay out. */}
      {open && (
        <div className="mt-1">
          <Markdown muted text={text} />
        </div>
      )}
    </details>
  );
}

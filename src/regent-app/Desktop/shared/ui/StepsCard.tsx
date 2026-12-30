'use client';
// What Regent did, step after step, on one card that folds. Folded it still
// shows the step he is on and the code he writes; the rest is a click away
// (owner, 2026-12-30).
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import type { TranscriptItem } from '@/shared/kernel/transcript';
import { ChevronRightIcon } from '@/shared/ui/iconsShell';
import { ToolRow } from '@/shared/ui/ToolRow';

type Step = Extract<TranscriptItem, { kind: 'tool' }>;

/** So few need no folding. */
const FEW = 3;
/** The code he wrote last, while he works. */
const EDITS = 3;

/** The rows a folded card shows, by their place. */
export function shownFolded(items: readonly Step[], live: boolean): readonly number[] {
  if (!live) return [];
  const edits = items.flatMap((item, i) => (item.code === undefined ? [] : [i])).slice(-EDITS);
  const last = items.length - 1;
  return edits.includes(last) ? edits : [...edits, last];
}

export function StepsCard({ items, live }: { items: readonly Step[]; live: boolean }) {
  const [open, setOpen] = useState(false);
  const newest = live ? items.findLastIndex((item) => item.code !== undefined) : -1;
  const row = (i: number) => <ToolRow key={i} item={items[i]} show={i === newest} />;
  if (items.length <= FEW) return items.map((_, i) => row(i));
  const sum = (key: 'adds' | 'dels') => items.reduce((all, item) => all + (item[key] ?? 0), 0);
  const [adds, dels, failed] = [sum('adds'), sum('dels'), items.filter((item) => item.isError === true).length];
  const s = t().chat.transcript;
  return (
    <>
      <button
        type="button"
        aria-expanded={open}
        onClick={() => setOpen(!open)}
        className="flex w-full cursor-pointer items-center gap-2.5 rounded-md px-3.25 py-1.25 text-left text-[13px] font-[550] text-text-secondary hover:text-text-primary"
      >
        <ChevronRightIcon className={`size-3.75 shrink-0 text-text-tertiary transition-transform ${open ? 'rotate-90' : ''}`} />
        <span>{s.steps(items.length)}</span>
        {adds > 0 && <span className="font-mono text-xs font-normal text-accent-hover">+{adds}</span>}
        {dels > 0 && <span className="font-mono text-xs font-normal text-danger">−{dels}</span>}
        {failed > 0 && <span className="text-xs font-normal text-text-tertiary">{s.stepsFailed(failed)}</span>}
      </button>
      {(open ? items.map((_, i) => i) : shownFolded(items, live)).map(row)}
    </>
  );
}

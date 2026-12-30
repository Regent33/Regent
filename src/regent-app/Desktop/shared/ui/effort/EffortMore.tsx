'use client';
// The rest of the effort card, folded away: Thinking, Fast mode and the swarm.
// Its one line names what is set differently, so nothing is hidden by folding,
// and it stays the way it was left.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { ChevronDownIcon } from '@/shared/ui/icons';
import { MoreRows } from './MoreRows';
import { useFastWords, useSwarm, useThinkingWords } from './useEffort';

const KEPT = 'regent.effort.more';
function leftOpen(): boolean {
  try {
    return localStorage.getItem(KEPT) === '1';
  } catch {
    return false; // no storage here: it starts folded
  }
}

export function EffortMore() {
  const s = t().effort;
  const thinking = useThinkingWords();
  const fast = useFastWords();
  const swarm = useSwarm();
  const [open, setOpen] = useState(leftOpen);
  const failed = (thinking.error ?? fast.error ?? swarm.error) !== undefined;
  const set = [!thinking.on && s.noThinking, fast.on && s.fast.label, swarm.on && s.swarm.label].filter(Boolean).join(', ');
  const keep = (next: boolean) => {
    setOpen(next);
    try {
      localStorage.setItem(KEPT, next ? '1' : '0');
    } catch {
      // It is folded again next time.
    }
  };
  return (
    <details className="effort-more group mt-3 border-t border-stroke-tertiary" open={open || failed} onToggle={(e) => keep(e.currentTarget.open)}>
      <summary className="flex cursor-pointer list-none items-center gap-2 rounded-md pt-3 text-[13px] font-[580] text-text-primary select-none [&::-webkit-details-marker]:hidden">
        {s.more}
        <span className="min-w-0 flex-1 truncate text-right text-xs font-normal text-text-secondary">{open ? '' : set}</span>
        <ChevronDownIcon className="size-4 shrink-0 text-text-secondary transition-transform duration-200 group-open:rotate-180" />
      </summary>
      <MoreRows />
    </details>
  );
}

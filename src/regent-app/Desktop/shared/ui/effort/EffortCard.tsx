'use client';
// The card over the input bar: the level's name, Default beside it, what sits
// under them (Chat puts its model there), the slider, what the level means, and
// the rest folded away. With Thinking off the level waits: it is kept, and dim.
import { type ReactNode, useCallback, useState } from 'react';
import { t } from '@/shared/i18n/t';
import type { Effort } from './effortStore';
import { EffortMore } from './EffortMore';
import { EffortSlider } from './EffortSlider';
import { levelAt } from './levels';
import { store } from './settings';
import { useEffort, useThinking } from './useEffort';

export function EffortCard({ children }: { children?: ReactNode }) {
  const s = t().effort;
  const { value, saving, error } = useEffort();
  const { value: thinks } = useThinking();
  const [drag, setDrag] = useState<number | null>(null);
  const level = drag === null ? value : levelAt(drag);
  const pick = useCallback((next: Effort) => {
    if (next !== store.get().value) void store.select(next);
  }, []);
  return (
    <div className="p-4" aria-busy={saving}>
      <div className="mb-4 flex items-start justify-between gap-3">
        <div className="min-w-0 flex-1">
          <p className="effort-name" data-level={level}>{level === 'default' ? s.short : s.names[level]}</p>
          {children}
        </div>
        <button
          type="button"
          className="effort-default"
          aria-pressed={level === 'default'}
          title={s.about.default}
          onClick={() => pick('default')}
        >
          {s.names.default}
        </button>
      </div>
      <div className={thinks ? undefined : 'effort-waits'}>
        <EffortSlider value={value} drag={drag} onDrag={setDrag} onPick={pick} />
      </div>
      <p className="mt-3 text-xs text-text-secondary">{thinks ? s.about[level] : s.thinking.waits}</p>
      {error !== undefined && <p role="alert" className="mt-2 text-xs text-danger">{error}</p>}
      <EffortMore />
    </div>
  );
}

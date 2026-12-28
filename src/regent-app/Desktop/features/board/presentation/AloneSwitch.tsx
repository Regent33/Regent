'use client';
// Whether agents take the tasks on the board by themselves. On both pages; a
// task given on the Agents page (`here`) starts at once either way.
import { useId } from 'react';
import { t } from '@/shared/i18n/t';
import { Switch } from '@/shared/ui/Switch';
import type { Alone } from '../viewmodels/useAlone';
import { Problem, SMALL } from './parts';

export function AloneSwitch({ alone, here = false }: { alone: Alone; here?: boolean }) {
  const s = t().board.alone;
  const about = useId();
  return (
    <div className="on-paper w-fit max-w-full">
      <div className="flex items-center gap-4">
        <Switch label={s.label} describedBy={about} checked={alone.on} disabled={!alone.ready} onChange={alone.set} />
        <div>
          <p className="text-[13px] font-[580] text-text-primary">{s.label}</p>
          <p id={about} className={SMALL}>
            {alone.on ? s.on : s.off}
            {here && !alone.on && ` ${s.here}`}
          </p>
        </div>
      </div>
      <Problem text={alone.error} />
    </div>
  );
}

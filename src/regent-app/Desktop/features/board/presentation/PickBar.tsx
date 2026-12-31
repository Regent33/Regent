'use client';
// What can be done with the picked cards. All of them at once can't be brought
// back, so that wants two words typed.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ConfirmDialog } from '@/shared/ui/ConfirmDialog';
import { useEscape } from '@/shared/ui/useEscape';
import type { Board } from '../viewmodels/useBoard';
import type { Picked } from '../viewmodels/usePicked';

export function PickBar({ board, picked }: { board: Board; picked: Picked }) {
  const s = t().board.kanban;
  const [asking, setAsking] = useState<readonly string[]>();
  useEscape(picked.stop, asking === undefined);
  const every = board.cards.map((card) => card.id);
  const chosen = [...(picked.ids ?? [])];
  const whole = asking !== undefined && asking.length === every.length;
  return (
    <div role="toolbar" aria-label={s.pick.selected(chosen.length)} className="on-paper flex flex-wrap items-center gap-2">
      <p role="status" className="mr-2 text-[13.5px] font-medium text-text-primary tabular-nums">
        {s.pick.selected(chosen.length)}
      </p>
      <Button
        disabled={chosen.length === 0}
        onClick={() => {
          picked.stop();
          void board.archive(chosen);
        }}
      >
        {t().shell.chats.archive}
      </Button>
      <Button variant="danger" disabled={chosen.length === 0} onClick={() => setAsking(chosen)}>
        {s.pick.remove}
      </Button>
      <Button variant="secondary" onClick={picked.all}>
        {s.pick.all}
      </Button>
      <Button variant="secondary" onClick={() => setAsking(every)}>
        {s.pick.removeAll}
      </Button>
      <Button variant="ghost" onClick={picked.stop}>
        {s.pick.stop}
      </Button>
      {asking !== undefined && (
        <ConfirmDialog
          title={whole ? s.pick.allTitle(every.length) : s.pick.title(asking.length)}
          description={s.pick.about}
          confirmLabel={s.pick.remove}
          cancelLabel={s.pick.stop}
          phrase={whole ? { label: s.pick.type(s.pick.phrase), words: s.pick.phrase } : undefined}
          onCancel={() => setAsking(undefined)}
          onConfirm={() => {
            setAsking(undefined);
            picked.stop();
            void board.clear(asking);
          }}
        />
      )}
    </div>
  );
}

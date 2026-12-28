'use client';
// A new card: what is wanted, who does it, and whether it starts right away.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { Overlay } from '@/shared/ui/Overlay';
import { useEscape } from '@/shared/ui/useEscape';
import { letGo, useKept } from '@/shared/ui/useKept';
import { CONTROL, Labeled } from '@/features/settings/presentation/primitives';
import type { Board } from '../viewmodels/useBoard';
import { Problem } from './parts';
import { WhoField } from './WhoField';

export function NewTask({ board, names, closing, onClose }: { board: Board; names: readonly string[]; closing: boolean; onClose: () => void }) {
  const s = t().board;
  const [title, setTitle] = useKept('task.title', '');
  const [body, setBody] = useKept('task.body', '');
  const [who, setWho] = useKept('task.who', '');
  const [busy, setBusy] = useState(false);
  useEscape(onClose);
  const add = async (start: boolean) => {
    if (title.trim() === '' || busy) return;
    setBusy(true);
    const added = await board.add({ title: title.trim(), body: body.trim(), agent: who === '' ? undefined : who, start });
    setBusy(false);
    if (!added) return;
    letGo('task');
    onClose();
  };
  return (
    <Overlay small label={s.kanban.add} closeLabel={s.kanban.close} closing={closing} onClose={onClose}>
      <form
        className="min-h-0 space-y-4 overflow-y-auto px-7 pt-5.5 pb-6"
        onSubmit={(e) => {
          e.preventDefault();
          void add(false);
        }}
      >
        <h2 className="pr-10 text-xl font-[640] tracking-[-0.018em]">{s.kanban.add}</h2>
        <Labeled label={s.kanban.what}>
          <input data-autofocus className={CONTROL} maxLength={200} value={title} placeholder={s.tasks.example} onChange={(e) => setTitle(e.target.value)} />
        </Labeled>
        <Labeled label={s.kanban.more} hint={s.kanban.moreHint}>
          <textarea className={`${CONTROL} min-h-24`} value={body} onChange={(e) => setBody(e.target.value)} />
        </Labeled>
        <WhoField value={who} names={names} onChange={setWho} />
        <Problem text={board.error} />
        <div className="flex flex-wrap items-center gap-2 pt-1">
          <Button type="submit" disabled={title.trim() === '' || busy}>
            {s.kanban.addIt}
          </Button>
          {who !== '' && (
            <Button variant="secondary" disabled={title.trim() === '' || busy} onClick={() => void add(true)}>
              {s.kanban.addAndStart}
            </Button>
          )}
        </div>
      </form>
    </Overlay>
  );
}

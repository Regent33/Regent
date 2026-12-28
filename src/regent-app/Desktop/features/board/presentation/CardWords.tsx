'use client';
// What a card asks for: its title and details, and a way to correct them while
// nobody works on it.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { useEscape } from '@/shared/ui/useEscape';
import { CONTROL, Labeled } from '@/features/settings/presentation/primitives';
import type { Card } from '../domain/cards';
import type { Board } from '../viewmodels/useBoard';
import { SMALL } from './parts';

type Draft = { readonly title: string; readonly body: string };

export function CardWords({ card, board, onEditing }: { card: Card; board: Board; onEditing: (on: boolean) => void }) {
  const s = t().board.kanban;
  const [draft, setDraft] = useState<Draft>();
  const put = (next?: Draft) => {
    setDraft(next);
    onEditing(next !== undefined);
  };
  useEscape(() => put(), draft !== undefined);
  if (draft === undefined) {
    return (
      <>
        <h2 className="pr-10 text-xl font-[640] tracking-[-0.018em] text-pretty wrap-anywhere">{card.title}</h2>
        {card.description !== '' && <p className={`${SMALL} mt-2 whitespace-pre-wrap wrap-anywhere`}>{card.description}</p>}
        {!card.running && (
          <Button variant="secondary" size="sm" className="mt-3" onClick={() => put({ title: card.title, body: card.description })}>
            {s.edit}
          </Button>
        )}
      </>
    );
  }
  const save = async () => {
    if (draft.title.trim() !== '' && (await board.edit(card.id, draft.title, draft.body))) put();
  };
  return (
    <form
      className="space-y-4"
      onSubmit={(e) => {
        e.preventDefault();
        void save();
      }}
    >
      <h2 className="pr-10 text-xl font-[640] tracking-[-0.018em]">{s.edit}</h2>
      <Labeled label={s.what}>
        <input autoFocus className={CONTROL} maxLength={200} value={draft.title} onChange={(e) => setDraft({ ...draft, title: e.target.value })} />
      </Labeled>
      <Labeled label={s.more} hint={s.moreHint}>
        <textarea className={`${CONTROL} min-h-24`} value={draft.body} onChange={(e) => setDraft({ ...draft, body: e.target.value })} />
      </Labeled>
      <div className="flex items-center gap-2">
        <Button type="submit" size="sm" disabled={draft.title.trim() === ''}>
          {s.save}
        </Button>
        <Button variant="ghost" size="sm" onClick={() => put()}>
          {t().profiles.cancel}
        </Button>
      </div>
    </form>
  );
}

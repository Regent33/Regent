'use client';
// Picking several cards. Off until a card is held or "Select" is pressed; a card
// that left the board meanwhile is no longer picked.
import { useCallback, useMemo, useState } from 'react';
import type { Card } from '../domain/cards';

export interface Picked {
  /** Undefined: nobody is picking. */
  readonly ids: ReadonlySet<string> | undefined;
  start(id?: string): void;
  toggle(id: string): void;
  all(): void;
  stop(): void;
}

export function usePicked(cards: readonly Card[]): Picked {
  const [chosen, setChosen] = useState<ReadonlySet<string>>();
  const ids = useMemo(() => chosen && new Set(cards.filter((card) => chosen.has(card.id)).map((card) => card.id)), [cards, chosen]);
  return {
    ids,
    start: useCallback((id?: string) => setChosen(new Set(id === undefined ? [] : [id])), []),
    toggle: (id) => {
      const next = new Set(ids);
      if (!next.delete(id)) next.add(id);
      setChosen(next);
    },
    all: () => setChosen(new Set(cards.map((card) => card.id))),
    stop: () => setChosen(undefined),
  };
}

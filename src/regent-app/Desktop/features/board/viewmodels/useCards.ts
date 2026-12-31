'use client';
// Cards as the engine has them (`kanban.list`): those on the board, or those in the
// archive. Read again whenever one moved, and every moment for another Regent window
// or the terminal, whose engines this one doesn't hear.
import { type Dispatch, type SetStateAction, useCallback, useEffect, useRef, useState } from 'react';
import { AGENTS_REFRESH_MS } from '@/app/config/refresh';
import { deaconRequestRetry, isTauri } from '@/shared/infrastructure/rpc/client';
import { recall, remember } from '@/shared/infrastructure/rpc/remembered';
import { watchQuery } from '@/shared/infrastructure/rpc/watchQuery';
import { subscribe } from '@/shared/state/deaconBus';
import { type Card, readCards } from '../domain/cards';

const same = (a: readonly Card[], b: readonly Card[]) => JSON.stringify(a) === JSON.stringify(b);
const BOARD = {};
const ARCHIVE = { archived: true };

export interface Cards {
  readonly cards: readonly Card[];
  readonly setCards: Dispatch<SetStateAction<readonly Card[]>>;
  readonly loading: boolean;
  readonly error?: string;
  refresh(): void;
}

export function useCards(archived = false): Cards {
  const which = archived ? ARCHIVE : BOARD;
  const [before] = useState(() => recall('kanban.list', which)?.value);
  const [cards, setCards] = useState<readonly Card[]>(() => readCards(before));
  const [loading, setLoading] = useState(before === undefined);
  const [error, setError] = useState<string>();
  const feed = useRef<{ refresh: () => void }>(undefined);

  useEffect(() => {
    if (!isTauri()) return setLoading(false);
    const query = watchQuery(
      () => deaconRequestRetry('kanban.list', which),
      (result) => {
        setLoading(false);
        setError(result.ok ? undefined : result.error.message);
        if (!result.ok) return;
        remember('kanban.list', which, result.value);
        const read = readCards(result.value);
        setCards((now) => (same(now, read) ? now : read));
      },
      (refresh) => subscribe({ method: 'kanban.changed' }, refresh),
      AGENTS_REFRESH_MS,
    );
    feed.current = query;
    return query.close;
  }, [which]);

  return { cards, setCards, loading, error, refresh: useCallback(() => feed.current?.refresh(), []) };
}

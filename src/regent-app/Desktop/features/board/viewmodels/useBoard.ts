'use client';
// The board as the engine has it (`kanban.*`), and what can be done with a card.
// Another Regent window or the terminal may move cards too, through an engine of
// its own: the board is read again every moment, and at once after our own steps.
import { useCallback, useEffect, useRef, useState } from 'react';
import { AGENTS_REFRESH_MS } from '@/app/config/refresh';
import { t } from '@/shared/i18n/t';
import { deaconRequest, deaconRequestRetry, isTauri } from '@/shared/infrastructure/rpc/client';
import { recall, remember } from '@/shared/infrastructure/rpc/remembered';
import { watchQuery } from '@/shared/infrastructure/rpc/watchQuery';
import { subscribe } from '@/shared/state/deaconBus';
import { type Card, type Column, type Step, readCards, stepsTo } from '../domain/cards';

export interface NewCard {
  readonly title: string;
  readonly body?: string;
  readonly agent?: string;
  /** Have it done now, not when somebody starts it. */
  readonly start?: boolean;
}

export interface Board {
  readonly cards: readonly Card[];
  readonly loading: boolean;
  /** Why the board couldn't be read, or the last step failed. */
  readonly error?: string;
  /** Something worth knowing about the last step. */
  readonly note?: string;
  add(card: NewCard): Promise<boolean>;
  act(verb: 'start' | 'stop' | 'accept' | 'remove', id: string): Promise<boolean>;
  assign(id: string, worker: string): Promise<boolean>;
  /** Corrects what a card asks for. */
  edit(id: string, title: string, body: string): Promise<boolean>;
  sendBack(id: string, words: string): Promise<boolean>;
  /** Says something to the agent at work on a card, before its next step. */
  tell(id: string, words: string): Promise<boolean>;
  /** Takes these off the board for good. One an agent works on stays. */
  clear(ids: readonly string[]): Promise<boolean>;
  /** Puts a card into a column, on the screen at once. */
  put(card: Card, column: Column): Promise<boolean>;
}

const same = (a: readonly Card[], b: readonly Card[]) => JSON.stringify(a) === JSON.stringify(b);

export function useBoard(): Board {
  const [before] = useState(() => recall('kanban.list', {})?.value);
  const [cards, setCards] = useState<readonly Card[]>(() => readCards(before));
  const [loading, setLoading] = useState(before === undefined);
  const [readError, setReadError] = useState<string>();
  const [stepError, setStepError] = useState<string>();
  const [note, setNote] = useState<string>();
  const feed = useRef<{ refresh: () => void }>(undefined);

  useEffect(() => {
    if (!isTauri()) return setLoading(false);
    const query = watchQuery(
      () => deaconRequestRetry('kanban.list', {}),
      (result) => {
        setLoading(false);
        setReadError(result.ok ? undefined : result.error.message);
        if (!result.ok) return;
        remember('kanban.list', {}, result.value);
        const read = readCards(result.value);
        setCards((now) => (same(now, read) ? now : read));
      },
      (refresh) => subscribe({ method: 'kanban.changed' }, refresh),
      AGENTS_REFRESH_MS,
    );
    feed.current = query;
    return query.close;
  }, []);

  /** Does the steps one after another; stops at the first that can't be done. */
  const take = useCallback(async (steps: readonly Step[]): Promise<Record<string, unknown> | undefined> => {
    setStepError(undefined);
    setNote(undefined);
    let answer: Record<string, unknown> = {};
    for (const [method, params] of steps) {
      const result = await deaconRequest<Record<string, unknown>>(method, params);
      const value = result.ok ? (Object(result.value) as Record<string, unknown>) : {};
      if (!result.ok || value.ok === false || value.claimed === false) {
        setStepError(result.ok ? t().board.cantNow : result.error.message);
        feed.current?.refresh();
        return undefined;
      }
      answer = value;
    }
    feed.current?.refresh();
    return answer;
  }, []);
  const did = useCallback(async (steps: readonly Step[]) => (await take(steps)) !== undefined, [take]);

  const put = useCallback(
    async (card: Card, column: Column) => {
      const steps = stepsTo(card, column);
      if (steps.length === 0) return false;
      setCards((now) => now.map((one) => (one.id === card.id ? { ...one, status: column } : one)));
      return did(steps);
    },
    [did],
  );

  const clear = useCallback(async (ids: readonly string[]) => {
    setStepError(undefined);
    setCards((now) => now.filter((card) => card.running || !ids.includes(card.id)));
    let stayed = 0;
    for (const id of ids) {
      const gone = await deaconRequest<{ ok?: boolean }>('kanban.remove', { id });
      if (!gone.ok || gone.value.ok === false) stayed += 1;
    }
    feed.current?.refresh();
    if (stayed > 0) setStepError(t().board.kanban.pick.stayed(stayed));
    return stayed === 0;
  }, []);

  return {
    clear,
    cards,
    loading,
    error: stepError ?? readError,
    note,
    add: async ({ title, body, agent, start }) => {
      const made = await take([['kanban.create', { title, body, agent }]]);
      if (made === undefined || !start) return made !== undefined;
      return did([['kanban.start', { id: made.id }]]);
    },
    act: (verb, id) => did([[`kanban.${verb}`, { id }]]),
    assign: (id, worker) => did([['kanban.assign', { id, worker }]]),
    edit: (id, title, body) => did([['kanban.edit', { id, title, body }]]),
    sendBack: async (id, words) => {
      const sent = await take([['kanban.send_back', { id, words }]]);
      if (typeof sent?.why === 'string') setNote(t().board.notKept(sent.why));
      return sent !== undefined;
    },
    tell: async (id, text) => {
      const told = await did([['kanban.tell', { id, text }]]);
      if (told) setNote(t().board.tasks.told);
      return told;
    },
    put,
  };
}

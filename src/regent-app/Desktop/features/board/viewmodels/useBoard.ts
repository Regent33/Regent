'use client';
// The board (`useCards`), and what can be done with a card (`kanban.*`).
import { useCallback, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import { type Card, type Column, type Step, stepsTo } from '../domain/cards';
import { useCards } from './useCards';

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
  act(verb: 'start' | 'stop' | 'accept' | 'remove' | 'unarchive', id: string): Promise<boolean>;
  assign(id: string, worker: string): Promise<boolean>;
  /** Corrects what a card asks for. */
  edit(id: string, title: string, body: string): Promise<boolean>;
  sendBack(id: string, words: string): Promise<boolean>;
  /** Says something to the agent at work on a card, before its next step. */
  tell(id: string, words: string): Promise<boolean>;
  /** Takes these off the board for good. One an agent works on stays. */
  clear(ids: readonly string[]): Promise<boolean>;
  /** Puts these away, to be put back whenever somebody likes. */
  archive(ids: readonly string[]): Promise<boolean>;
  /** Those that were just put away, until the next step. */
  readonly lately: readonly string[];
  /** Puts all of those back. */
  undo(): void;
  /** Puts a card into a column, on the screen at once. */
  put(card: Card, column: Column): Promise<boolean>;
}

export function useBoard(): Board {
  const { cards, setCards, loading, error: readError, refresh } = useCards();
  const [stepError, setStepError] = useState<string>();
  const [note, setNote] = useState<string>();
  const [lately, setLately] = useState<readonly string[]>([]);

  /** Does the steps one after another; stops at the first that can't be done. */
  const take = useCallback(async (steps: readonly Step[]): Promise<Record<string, unknown> | undefined> => {
    setStepError(undefined);
    setNote(undefined);
    setLately([]);
    let answer: Record<string, unknown> = {};
    for (const [method, params] of steps) {
      const result = await deaconRequest<Record<string, unknown>>(method, params);
      const value = result.ok ? (Object(result.value) as Record<string, unknown>) : {};
      if (!result.ok || value.ok === false || value.claimed === false) {
        setStepError(result.ok ? t().board.cantNow : result.error.message);
        refresh();
        return undefined;
      }
      answer = value;
    }
    refresh();
    return answer;
  }, [refresh]);
  const did = useCallback(async (steps: readonly Step[]) => (await take(steps)) !== undefined, [take]);

  const put = useCallback(
    async (card: Card, column: Column) => {
      const steps = stepsTo(card, column);
      if (steps.length === 0) return false;
      setCards((now) => now.map((one) => (one.id === card.id ? { ...one, status: column } : one)));
      return did(steps);
    },
    [did, setCards],
  );

  /** The same for each of these; returns those it was done to. One an agent works on stays. */
  const each = useCallback(
    async (method: string, ids: readonly string[]) => {
      setStepError(undefined);
      setLately([]);
      setCards((now) => now.filter((card) => card.running || !ids.includes(card.id)));
      const done: string[] = [];
      for (const id of ids) {
        const gone = await deaconRequest<{ ok?: boolean }>(method, { id });
        if (gone.ok && gone.value.ok !== false) done.push(id);
      }
      refresh();
      const stayed = ids.length - done.length;
      if (stayed > 0) setStepError(t().board.kanban.pick.stayed(stayed));
      return done;
    },
    [refresh, setCards],
  );

  return {
    clear: async (ids) => (await each('kanban.remove', ids)).length === ids.length,
    archive: async (ids) => {
      const done = await each('kanban.archive', ids);
      setLately(done);
      return done.length === ids.length;
    },
    lately,
    undo: () => void each('kanban.unarchive', lately),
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

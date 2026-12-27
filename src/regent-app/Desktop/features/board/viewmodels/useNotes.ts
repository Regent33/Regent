'use client';
// What one agent remembers (`agents.notes`): kept notes, and those that wait for
// your yes because they came from outside.
import { useCallback, useEffect, useRef, useState } from 'react';
import { AGENTS_REFRESH_MS } from '@/app/config/refresh';
import { deaconRequest, isTauri } from '@/shared/infrastructure/rpc/client';
import { recall, remember } from '@/shared/infrastructure/rpc/remembered';
import { watchQuery } from '@/shared/infrastructure/rpc/watchQuery';
import { subscribe } from '@/shared/state/deaconBus';

export interface Note {
  readonly id: number;
  readonly content: string;
  readonly source: 'owner' | 'sent_back' | 'task';
  /** The task it is about, by its title. */
  readonly about: string | null;
  /** What it had read by then, if anything. */
  readonly outside: string | null;
  readonly waits: boolean;
  /** Seconds since 1970. */
  readonly created_at: number;
}
interface Memory {
  readonly notes: readonly Note[];
  readonly used: number;
  readonly limit: number;
}
const EMPTY: Memory = { notes: [], used: 0, limit: 2_000 };

export interface Notes extends Memory {
  readonly loading: boolean;
  readonly error?: string;
  add(note: string): Promise<boolean>;
  keep(id: number): Promise<boolean>;
  /** One note, or all of them. */
  forget(id?: number): Promise<boolean>;
}

export function useNotes(name: string): Notes {
  const [before] = useState(() => recall('agents.notes', { name })?.value as Memory | undefined);
  const [memory, setMemory] = useState<Memory>(before ?? EMPTY);
  const [loading, setLoading] = useState(before === undefined);
  const [readError, setReadError] = useState<string>();
  const [stepError, setStepError] = useState<string>();
  const feed = useRef<{ refresh: () => void }>(undefined);

  useEffect(() => {
    if (!isTauri()) return setLoading(false);
    const query = watchQuery(
      () => deaconRequest<Memory>('agents.notes', { name }),
      (result) => {
        setLoading(false);
        setReadError(result.ok ? undefined : result.error.message);
        if (!result.ok) return;
        remember('agents.notes', { name }, result.value);
        setMemory((now) => (JSON.stringify(now) === JSON.stringify(result.value) ? now : result.value));
      },
      (refresh) => subscribe({ method: 'agents.changed' }, refresh),
      AGENTS_REFRESH_MS,
    );
    feed.current = query;
    return query.close;
  }, [name]);

  const step = useCallback(
    async (method: string, params: Record<string, unknown>): Promise<boolean> => {
      const result = await deaconRequest(method, { name, ...params });
      setStepError(result.ok ? undefined : result.error.message);
      feed.current?.refresh();
      return result.ok;
    },
    [name],
  );
  return {
    ...memory,
    loading,
    error: stepError ?? readError,
    add: (note) => step('agents.remember', { note }),
    keep: (id) => step('agents.keep_note', { id }),
    forget: (id) => step('agents.forget_note', id === undefined ? { all: true } : { id }),
  };
}

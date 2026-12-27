'use client';
// Your profiles and the one in use, over the engine's profile.* methods. The
// list is read again after every change and every second, as the terminal
// changes the same one through an engine of its own.
import { useCallback, useEffect, useRef, useState } from 'react';
import { AGENTS_REFRESH_MS } from '@/app/config/refresh';
import { deaconRequest, deaconRequestRetry, isTauri } from '@/shared/infrastructure/rpc/client';
import { recall, remember } from '@/shared/infrastructure/rpc/remembered';
import { watchQuery } from '@/shared/infrastructure/rpc/watchQuery';

/** Does it, and says what went wrong, if anything did. */
type Change = Promise<string | undefined>;

export interface ProfilesState {
  readonly profiles: readonly string[];
  readonly active: string;
  /** Goes up when somebody else is in use, not when the one in use only got
   * another name: what you are typing about it stays. */
  readonly turn: number;
  /** Why the list couldn't be read, or the switch failed. */
  readonly error?: string;
  create(name: string): Change;
  rename(name: string, to: string): Change;
  remove(name: string): Change;
  switchTo(name: string): Promise<void>;
}

interface List {
  readonly profiles: readonly string[];
  readonly active: string;
  readonly turn: number;
}

export function readList(raw: unknown): Omit<List, 'turn'> | undefined {
  const { profiles, active } = Object(raw) as Record<string, unknown>;
  if (!Array.isArray(profiles) || typeof active !== 'string') return undefined;
  return { profiles: profiles.filter((p): p is string => typeof p === 'string'), active };
}

/** The list after a read; the very same one when nothing changed. `renamed`:
 * the new name just given to the one in use. */
export function nextList(now: List, read: Omit<List, 'turn'>, renamed?: string): List {
  const same = now.active === read.active;
  if (same && now.profiles.join() === read.profiles.join()) return now;
  return { ...read, turn: same || read.active === renamed ? now.turn : now.turn + 1 };
}

export function useProfiles(): ProfilesState {
  const [list, setList] = useState<List>(() => ({
    profiles: ['default'],
    active: 'default',
    ...readList(recall('profile.list', {})?.value),
    turn: 0,
  }));
  const [readError, setReadError] = useState<string>();
  const [switchError, setSwitchError] = useState<string>();
  const feed = useRef<{ refresh: () => void }>(undefined);
  const renamed = useRef<string>(undefined);

  useEffect(() => {
    if (!isTauri()) return undefined;
    const query = watchQuery(
      // Retrying: on first launch the engine is still starting (see usePersona).
      () => deaconRequestRetry('profile.list', {}),
      (result) => {
        const read = result.ok ? readList(result.value) : undefined;
        if (read !== undefined) remember('profile.list', {}, read);
        const to = renamed.current;
        if (read !== undefined) setList((now) => nextList(now, read, to));
        if (read?.active === to) renamed.current = undefined;
        setReadError(result.ok ? undefined : result.error.message);
      },
      () => () => {},
      AGENTS_REFRESH_MS,
    );
    feed.current = query;
    return query.close;
  }, []);

  const change = useCallback(async (method: string, params: Record<string, unknown>): Change => {
    const result = await deaconRequest(method, params);
    feed.current?.refresh();
    return result.ok ? undefined : result.error.message;
  }, []);

  return {
    ...list,
    error: switchError ?? readError,
    create: (name) => change('profile.create', { name }),
    rename: async (name, to) => {
      renamed.current = name === list.active ? to : undefined;
      const problem = await change('profile.rename', { name, to });
      if (problem !== undefined) renamed.current = undefined;
      return problem;
    },
    remove: (name) => change('profile.delete', { name }),
    switchTo: async (name) => setSwitchError(await change('profile.switch', { name })),
  };
}

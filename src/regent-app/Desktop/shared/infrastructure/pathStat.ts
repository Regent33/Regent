'use client';
// Which chat paths exist, asked of the shell (`stat_chat_paths`) — batched,
// debounced and cached, so a streaming reply costs one round-trip per pause
// rather than one per token. Only a confirmed hit ever becomes a link.
import { useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { isTauri } from '@/shared/infrastructure/rpc/client';
import { isRooted } from '@/shared/kernel/pathDetect';
import { createStore, useStore } from '@/shared/state/store';

/** What the shell knows about one existing path (see chat_paths.rs). */
export interface PathHit {
  readonly path: string;
  readonly dir: boolean;
  /** False for programs, scripts, folders and Regent's sealed files: reveal only. */
  readonly opens: boolean;
}

type Stat = (paths: string[], base: string | undefined) => Promise<(PathHit | null)[]>;

/** A path named before it is written gets another look after this long. */
const MISS_TTL_MS = 4000;
const MAX_WAIT_MS = 1000;
// ponytail: wholesale clear past this many; an LRU only if long sessions miss.
const MAX_ENTRIES = 2000;

export function createPathLookup(stat: Stat, now: () => number = Date.now, quietMs = 200) {
  const cache = new Map<string, { readonly hit: PathHit | null; readonly at: number }>();
  const pending = new Map<string, { readonly path: string; readonly base?: string }>();
  const version = createStore({ n: 0 });
  let timer: ReturnType<typeof setTimeout> | undefined;
  let firstAt: number | undefined;

  const keyOf = (path: string, base: string | undefined) =>
    isRooted(path) ? path : `${base ?? ''}\u0000${path}`;

  /** `undefined` = not known yet, `null` = no such file. */
  const peek = (path: string, base: string | undefined): PathHit | null | undefined =>
    cache.get(keyOf(path, base))?.hit;

  async function flush(): Promise<void> {
    clearTimeout(timer);
    timer = undefined;
    firstAt = undefined;
    const batch = [...pending.values()];
    pending.clear();
    const groups = new Map<string | undefined, string[]>();
    for (const { path, base } of batch) {
      const key = isRooted(path) ? undefined : base;
      groups.set(key, [...(groups.get(key) ?? []), path]);
    }
    if (cache.size > MAX_ENTRIES) cache.clear();
    await Promise.all(
      [...groups].map(async ([base, paths]) => {
        const hits = await stat(paths, base).catch(() => paths.map(() => null));
        paths.forEach((path, i) => cache.set(keyOf(path, base), { hit: hits[i] ?? null, at: now() }));
      }),
    );
    if (batch.length > 0) version.setState((s) => ({ n: s.n + 1 }));
  }

  function ensure(path: string, base: string | undefined): void {
    if (!isRooted(path) && base === undefined) return; // nothing to resolve it against
    const key = keyOf(path, base);
    const known = cache.get(key);
    if (known !== undefined && (known.hit !== null || now() - known.at < MISS_TTL_MS)) return;
    if (pending.has(key)) return;
    pending.set(key, base === undefined ? { path } : { path, base });
    firstAt ??= now();
    clearTimeout(timer);
    timer = setTimeout(() => void flush(), Math.max(0, Math.min(quietMs, MAX_WAIT_MS - (now() - firstAt))));
  }

  return { peek, ensure, flush, version };
}

const lookup = createPathLookup(async (paths, base) =>
  isTauri() ? invoke<(PathHit | null)[]>('stat_chat_paths', { paths, base }) : paths.map(() => null),
);

/** The shell's answer for `path`, re-rendering when it lands. */
export function usePathHit(path: string, base: string | undefined): PathHit | null | undefined {
  // Every render, on purpose: cheap on a cache hit, and how a miss expires.
  useEffect(() => lookup.ensure(path, base));
  return useStore(lookup.version, () => lookup.peek(path, base));
}

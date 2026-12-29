'use client';
// The explorer's lazily-expanded tree. Split from useWorkspace.ts (file-size
// rule); still imported from there.
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import {
  type TreeEntry,
  remainingHold,
  toTreeEntries,
} from '@/features/workspace/domain/workspaceModel';

/** Small answers that come again and again: is this one new at all? */
export const same = (a: unknown, b: unknown): boolean => JSON.stringify(a) === JSON.stringify(b);

/** Gives the chat's session, and begins it where there is none yet. */
export type Begin = () => Promise<{ ok: true; id: string } | { ok: false; error: string }>;

/** Per-directory tree cache. Levels are fetched on first expand and kept, so
 * collapsing and re-expanding doesn't refetch.
 *
 * `only` scopes the ROOT level to these folder names (a session's own work in
 * the shared sandbox). Empty = show everything; deeper levels are never
 * filtered, since once you're inside a folder it's all yours. It is a new set
 * with every word Regent writes, so it only chooses what shows: when it chose
 * what to load, the tree emptied and closed itself all through an answer. */
export function useFileTree(sessionId: string | undefined, only?: ReadonlySet<string>, begin?: Begin) {
  const [listed, setListed] = useState<Record<string, readonly TreeEntry[]>>({});
  const chosen = useRef(only);
  chosen.current = only;
  const [expanded, setExpanded] = useState<ReadonlySet<string>>(new Set());
  const [error, setError] = useState<string>();
  // True while the ROOT listing is in flight. A real repo takes a moment to
  // list, and with no flag the panel rendered an empty tree and then popped the
  // whole thing in at once — indistinguishable from an empty folder while it
  // waited. Deeper levels don't need this: their row is already on screen.
  const [loadingRoot, setLoadingRoot] = useState(true);

  /** Lists one level into the cache and hands it back (scoped like the tree
   * shows it), so a chat Ctrl+click can walk the same levels it renders. */
  const load = useCallback(
    async (path: string, chat = sessionId): Promise<readonly TreeEntry[] | undefined> => {
      if (chat === undefined) return undefined;
      const result = await deaconRequest('workspace.tree', { session_id: chat, path });
      if (!result.ok) {
        setError(result.error.message);
        return undefined;
      }
      setError(undefined);
      const entries = toTreeEntries(result.value);
      setListed((prev) => (same(prev[path], entries) ? prev : { ...prev, [path]: entries }));
      return path === '' ? within(entries, chosen.current) : entries;
    },
    [sessionId],
  );

  // Root level whenever the session changes; deeper levels load on expand.
  useEffect(() => {
    setListed({});
    setExpanded(new Set());
    setLoadingRoot(true);
    const startedAt = Date.now();
    void load('')
      .then(() => holdIndicator(startedAt))
      .finally(() => setLoadingRoot(false));
  }, [load]);

  const toggle = useCallback(
    (path: string) => {
      setExpanded((prev) => {
        const next = new Set(prev);
        if (next.has(path)) {
          next.delete(path);
        } else {
          next.add(path);
          void load(path);
        }
        return next;
      });
    },
    [load],
  );

  /** Open these folders (already loaded) without collapsing any. */
  const expand = useCallback((paths: readonly string[]) => {
    setExpanded((prev) => new Set([...prev, ...paths]));
  }, []);

  /** New file/folder, then re-list the directory it landed in so it shows up
   * without a manual refresh. `path` is workspace-relative. */
  const create = useCallback(
    async (path: string, kind: 'file' | 'dir'): Promise<boolean> => {
      // In a chat nobody wrote in yet the file was gone without a word.
      const chat = sessionId === undefined ? await begin?.() : { ok: true as const, id: sessionId };
      if (chat === undefined) return false;
      if (!chat.ok) {
        setError(chat.error);
        return false;
      }
      const result = await deaconRequest('workspace.create', { session_id: chat.id, path, kind });
      if (!result.ok) {
        setError(result.error.message);
        return false;
      }
      setError(undefined);
      const slash = path.lastIndexOf('/');
      await load(slash === -1 ? '' : path.slice(0, slash), chat.id);
      return true;
    },
    [sessionId, load, begin],
  );

  /** Re-fetch every level currently on screen — the explorer's Refresh. */
  const refresh = useCallback(async () => {
    await Promise.all(Object.keys(listed).map((dir) => load(dir)));
  }, [listed, load]);

  // By its names, not by the set, which is new each time.
  const names = only === undefined ? undefined : [...only].sort().join('/');
  const levels = useMemo(
    () => (listed[''] === undefined ? listed : { ...listed, '': within(listed[''], chosen.current) }),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [listed, names],
  );

  return { levels, expanded, error, loadingRoot, toggle, expand, reload: load, create, refresh };
}

const within = (entries: readonly TreeEntry[], only?: ReadonlySet<string>): readonly TreeEntry[] =>
  only === undefined || only.size === 0 ? entries : entries.filter((e) => only.has(e.name));

/** Keeps a loading indicator on screen long enough to register.
 *
 * Fire-and-await after the work finishes: `remainingHold` returns 0 once the work
 * already took longer than the minimum, so a slow load is never delayed further.
 */
export async function holdIndicator(startedAt: number): Promise<void> {
  const wait = remainingHold(Date.now() - startedAt);
  if (wait === 0) return;
  await new Promise((resolve) => setTimeout(resolve, wait));
}

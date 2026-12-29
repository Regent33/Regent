// Methods the running engine answered "method not found" (JSON-RPC -32601)
// for. The engine is then older than this App, and the feature behind each one
// would otherwise just look empty: on 2026-11-29 the local servers in Settings
// did, because REGENT_DEACON_PATH pinned a week-old engine. The status bar
// names them instead. Kept for the App's lifetime.
export const METHOD_NOT_FOUND = -32601;

type GapWatcher = (methods: readonly string[]) => void;

export function createGapTracker() {
  const missing = new Set<string>();
  const watchers = new Set<GapWatcher>();
  return {
    /** Records `method` when `code` says the engine lacks it. */
    note(method: string, code: number | undefined): void {
      if (code !== METHOD_NOT_FOUND || missing.has(method)) return;
      missing.add(method);
      for (const watcher of watchers) watcher([...missing]);
    },
    /** Fires at once with what is known, then on each new gap. Returns an
     *  unsubscribe fn. */
    watch(watcher: GapWatcher): () => void {
      watchers.add(watcher);
      if (missing.size > 0) watcher([...missing]);
      return () => {
        watchers.delete(watcher);
      };
    },
  };
}

export const engineGaps = createGapTracker();

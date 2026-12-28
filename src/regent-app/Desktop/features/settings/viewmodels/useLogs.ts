'use client';
// Settings, Logs: one of Regent's logs, searched and filtered by the engine
// (`logs.tail`), read again every few seconds while the page is open.
import { useCallback, useDeferredValue, useEffect, useMemo, useState } from 'react';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import { logEntries } from '@/features/settings/domain/logLines';

export type LogName = 'engine' | 'voice' | 'gateway' | 'cli';
/** The least to show. */
export type LogFilter = 'all' | 'warn' | 'error' | 'safety';

interface Tail {
  readonly path?: string | null;
  readonly lines: readonly string[];
  readonly more?: boolean;
  readonly logs?: readonly LogName[];
  readonly days?: readonly string[];
}

const EVERY_MS = 4_000;
const MOST = 500;

export function useLogs() {
  const [log, setLog] = useState<LogName>('engine');
  const [day, setDay] = useState('');
  const [filter, setFilter] = useState<LogFilter>('all');
  const [query, setQuery] = useState('');
  const [tail, setTail] = useState<Tail>();
  const [error, setError] = useState<string>();
  const asked = useDeferredValue(query.trim());

  const load = useCallback(async (still: () => boolean = () => true) => {
    const params = { limit: MOST, log, day, query: asked, ...(filter === 'all' ? {} : { level: filter }) };
    const r = await deaconRequest<Tail>('logs.tail', params);
    if (!still()) return;
    setError(r.ok ? undefined : r.error.message);
    if (r.ok) setTail(r.value);
  }, [log, day, asked, filter]);

  useEffect(() => {
    let open = true;
    void load(() => open);
    const timer = setInterval(() => {
      if (!document.hidden) void load(() => open);
    }, EVERY_MS);
    return () => {
      open = false;
      clearInterval(timer);
    };
  }, [load]);

  // The newest first: what just went wrong is what one comes for.
  const entries = useMemo(() => [...logEntries(tail?.lines ?? [])].reverse(), [tail]);
  return {
    log, setLog, day, setDay, filter, setFilter, query, setQuery, entries, error,
    ready: tail !== undefined,
    more: tail?.more === true,
    path: tail?.path ?? undefined,
    logs: tail?.logs ?? (['engine'] as const),
    days: tail?.days ?? [],
    /** As they are in the file, for a report. */
    raw: () => (tail?.lines ?? []).join('\n'),
  };
}

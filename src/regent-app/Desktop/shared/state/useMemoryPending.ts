'use client';
// Pending memory writes awaiting approval — memory.pending lists them,
// memory.approve/memory.reject resolve one (approve promotes it to a memory
// node; reject discards it). Both are one-click (the write was already
// staged by the agent, unlike the destructive Forget in useMemoryList).
// Settings lists them all; a chat only its own.
import { useCallback, useEffect, useRef, useState } from 'react';
import { deaconRead, deaconRequest, isTauri } from '@/shared/infrastructure/rpc/client';
import { subscribe } from '@/shared/state/deaconBus';

export interface PendingMemoryWrite {
  readonly id: string;
  readonly kind?: string;
  readonly name?: string;
  readonly content?: string;
  readonly trust?: string;
  /** The chat it came from. */
  readonly sessionId?: string;
}

export interface MemoryPendingState {
  readonly pending: readonly PendingMemoryWrite[];
  readonly loading: boolean;
  readonly error?: string;
  /** Why the last approval or rejection didn't happen. Stays until the next one. */
  readonly refused?: string;
  /** The last approval went to what Regent looks up: his short memory is full. */
  readonly toLookUp: boolean;
  readonly approve: (id: string) => void;
  readonly reject: (id: string) => void;
}

function toPending(value: unknown): PendingMemoryWrite | undefined {
  if (typeof value !== 'object' || value === null) return undefined;
  const v = value as Record<string, unknown>;
  const id = typeof v.id === 'string' ? v.id : undefined;
  if (id === undefined) return undefined;
  return {
    id,
    kind: typeof v.kind === 'string' ? v.kind : undefined,
    name: typeof v.name === 'string' ? v.name : undefined,
    content: typeof v.content === 'string' ? v.content : undefined,
    trust: typeof v.trust === 'string' ? v.trust : undefined,
    sessionId: typeof v.session_id === 'string' ? v.session_id : undefined,
  };
}

export function useMemoryPending(onKept?: () => void): MemoryPendingState {
  const [pending, setPending] = useState<readonly PendingMemoryWrite[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string>();
  const [refused, setRefused] = useState<string>();
  const [toLookUp, setToLookUp] = useState(false);
  const [reload, setReload] = useState(0);
  // Decided here. Clicking into the window also asks for the list again, and that
  // answer, from before the decision, put the row back.
  const decided = useRef(new Set<string>());

  useEffect(() => {
    if (!isTauri()) {
      setLoading(false);
      return;
    }
    return deaconRead('memory.pending', {}, (result) => {
      if (!result.ok) {
        setError(result.error.message);
        setLoading(false);
        return;
      }
      const list = Array.isArray(result.value) ? result.value : [];
      setPending(list.map(toPending).filter((p): p is PendingMemoryWrite => p !== undefined && !decided.current.has(p.id)));
      setError(undefined);
      setLoading(false);
    });
  }, [reload]);

  // Another session (or the CLI, or TTL expiry) can resolve a write while this
  // panel sits open, and a stale row's Approve silently no-ops — the deacon
  // treats an already-gone id as success, so it LOOKS like it committed.
  // Refetching on focus is enough: you have to come back to the window to click.
  // In this window the engine says so itself, also when a new one waits.
  useEffect(() => {
    const refresh = () => setReload((n) => n + 1);
    window.addEventListener('focus', refresh);
    const stop = isTauri() ? subscribe({ method: 'memory.waiting' }, refresh) : undefined;
    return () => {
      window.removeEventListener('focus', refresh);
      stop?.();
    };
  }, []);

  const resolve = useCallback(
    (method: string, id: string) => {
      decided.current.add(id);
      setRefused(undefined);
      setToLookUp(false);
      setPending((prev) => prev.filter((p) => p.id !== id));
      void deaconRequest<{ to_look_up?: boolean }>(method, { id }).then((result) => {
        if (result.ok) {
          setToLookUp(result.value.to_look_up === true);
          if (method === 'memory.approve') onKept?.();
          return;
        }
        decided.current.delete(id);
        setRefused(result.error.message);
        setReload((n) => n + 1);
      });
    },
    [onKept],
  );

  const approve = useCallback((id: string) => resolve('memory.approve', id), [resolve]);
  const reject = useCallback((id: string) => resolve('memory.reject', id), [resolve]);

  return { pending, loading, error, refused, toLookUp, approve, reject };
}

'use client';
// The model chain in plain words, from `model.get`: which models chat will try
// after the main one, and which were skipped (no key) with the key to set.
// `refreshKey` changes whenever something that shapes the chain was saved.
import { useEffect, useState } from 'react';
import { deaconRequest, isTauri } from '@/shared/infrastructure/rpc/client';

export interface ChainNote {
  readonly text: string;
  /** A link was skipped (usually no key): shown as a warning. */
  readonly warn: boolean;
}

/** `model.get`'s answer → the note to show; undefined from an older deacon
 * that returns only `model`. */
export function chainNote(raw: unknown): ChainNote | undefined {
  if (typeof raw !== 'object' || raw === null) return undefined;
  const v = raw as Record<string, unknown>;
  if (typeof v.summary !== 'string' || v.summary === '') return undefined;
  const chain = Array.isArray(v.chain) ? v.chain : [];
  const warn = chain.some(
    (link) => typeof link === 'object' && link !== null && typeof (link as Record<string, unknown>).skipped === 'string',
  );
  return { text: v.summary, warn };
}

export function useFallbackChain(refreshKey: string): ChainNote | undefined {
  const [note, setNote] = useState<ChainNote>();
  useEffect(() => {
    if (!isTauri()) return;
    let alive = true;
    void deaconRequest('model.get', {}).then((r) => {
      if (alive && r.ok) setNote(chainNote(r.value));
    });
    return () => {
      alive = false;
    };
  }, [refreshKey]);
  return note;
}

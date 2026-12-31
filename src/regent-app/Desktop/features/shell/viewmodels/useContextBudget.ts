'use client';
// How full the chat on screen is, and with what: asked when it opens and after each
// answer. Only ever its own numbers, never those of the chat before.
import { useEffect, useState } from 'react';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import { subscribe } from '@/shared/state/deaconBus';
import type { Budget } from '../../../../../shared/contracts/contextShare';

/** Nothing until the engine answered. */
export function useContextBudget(session: string | undefined): Budget | undefined {
  const [got, setGot] = useState<{ readonly of: string; readonly budget: Budget }>();
  useEffect(() => {
    if (session === undefined) return;
    let here = true;
    const load = async () => {
      const answer = await deaconRequest<Budget>('context.budget', { session_id: session });
      if (here) setGot({ of: session, budget: (answer.ok ? answer.value : undefined) ?? {} });
    };
    void load();
    const off = subscribe({ sessionId: session }, ({ method }) => {
      if (method === 'turn.complete' || method === 'turn.interrupted') void load();
    });
    return () => {
      here = false;
      off();
    };
  }, [session]);
  return got !== undefined && got.of === session ? got.budget : undefined;
}

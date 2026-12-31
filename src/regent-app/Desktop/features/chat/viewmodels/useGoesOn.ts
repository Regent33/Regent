'use client';
// A chat that got too long goes on in a new session with a summary on top. For the
// person it is the same chat: the App moves along once no answer runs, and nothing on
// screen changes.
import { type RefObject, useEffect, useState } from 'react';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import { subscribe } from '@/shared/state/deaconBus';
import { goOnAs } from '@/shared/state/tabs';

export function useGoesOn(sessionId: string | undefined, busy: boolean, alive: RefObject<boolean>, attach: (id: string) => void): void {
  const [next, setNext] = useState<string>();
  useEffect(() => {
    if (sessionId === undefined) return;
    return subscribe({ sessionId, method: 'turn.usage' }, ({ params }) => {
      if (typeof params.goes_on_as === 'string') setNext(params.goes_on_as);
    });
  }, [sessionId]);
  useEffect(() => {
    if (next === undefined || busy || sessionId === undefined) return;
    setNext(undefined);
    if (next === sessionId) return;
    const move = (from: string, to: string) => {
      goOnAs(from, to);
      attach(to);
    };
    // Before the engine answers: what is typed now belongs there already.
    move(sessionId, next);
    void deaconRequest<{ session_id?: string }>('session.resume', { session_id: next, capabilities: ['questions'] }).then((got) => {
      const now = got.ok ? got.value?.session_id : sessionId;
      if (alive.current && now !== undefined && now !== next) move(next, now);
    });
  }, [next, busy, sessionId, alive, attach]);
}

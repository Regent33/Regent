'use client';
// The owner's ChatGPT plan: sign in at OpenAI in their browser, and out again.
// The engine waits for the browser, so this page may be closed meanwhile.
import { useCallback, useEffect, useState } from 'react';
import { openExternal } from '@/shared/infrastructure/opener';
import { deaconRead, deaconRequest, isTauri } from '@/shared/infrastructure/rpc/client';
import { startWith } from '@/shared/state/mainModel';
import { type Plan, signInPage, toPlan } from '@/features/settings/domain/plan';

export interface PlanState {
  /** Unset until the engine has said, and with an engine that has no plans. */
  readonly plan?: Plan;
  readonly busy: boolean;
  readonly error?: string;
  readonly signIn: () => void;
  /** With another account than the last one. */
  readonly signInAsAnother: () => void;
  readonly signOut: () => void;
}

const LOOK_AGAIN_MS = 1500;

export function useChatGptPlan(): PlanState {
  const [plan, setPlan] = useState<Plan>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string>();
  const [look, setLook] = useState(0);

  useEffect(() => {
    if (!isTauri()) return;
    return deaconRead('chatgpt.status', {}, (r) => {
      if (r.ok) setPlan(toPlan(r.value));
    });
  }, [look]);

  const waiting = plan?.waiting === true;
  const signedIn = plan?.signedIn === true;
  useEffect(() => {
    if (signedIn && !waiting) void startWith('chatgpt');
  }, [signedIn, waiting]);
  useEffect(() => {
    if (!waiting) return;
    const timer = setInterval(() => setLook((n) => n + 1), LOOK_AGAIN_MS);
    return () => clearInterval(timer);
  }, [waiting]);

  const act = useCallback(async (method: string, then?: (value: unknown) => void, params: Record<string, unknown> = {}) => {
    setBusy(true);
    setError(undefined);
    const r = await deaconRequest(method, params);
    setBusy(false);
    if (r.ok) then?.(r.value);
    else setError(r.error.message);
    setLook((n) => n + 1);
  }, []);

  const signIn = useCallback(() => void act('chatgpt.sign_in', (v) => openExternal(signInPage(v))), [act]);
  const signInAsAnother = useCallback(() => void act('chatgpt.sign_in', (v) => openExternal(signInPage(v)), { another: true }), [act]);
  const signOut = useCallback(() => void act('chatgpt.sign_out'), [act]);
  return { plan, busy, error: error ?? plan?.error, signIn, signInAsAnother, signOut };
}
